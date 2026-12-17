//! One project's work stopped and started again by a press (decision 0048):
//! the two actions that do it, and the door a press comes in by.
//!
//! The hold is the runner's ([`runner::Engine::hold`]). When it is asked for,
//! and what is done around it, is `std/pause`'s, which a press begins under
//! the factory's own conductor. A factory may have changed that blueprint, and
//! a press is to hold whatever came of it: where the project is not held
//! [`PATIENCE`] after the press, the door holds it itself and says so.

use std::time::Duration;

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::{BoxFut, Error, Principal, Result};
use runner::{ActionCx, ActionError, ActionResult, Apply, Engine, Hold, Registry, Stands};
use serde_json::{Value, json};

/// What stopping and starting one project's work takes.
pub const SCOPE: &str = kernel::principal::PROJECTS_HOLD;

/// The blueprint a press begins.
pub const NAME: &str = "std/pause";

/// How long the blueprint is given to have done what was pressed.
pub const PATIENCE: Duration = Duration::from_secs(10);

/// Who pressed, as an actor and by name, and what the key it was pressed through is called.
struct By {
    actor: String,
    name: String,
    through: Option<String>,
}

impl By {
    /// Whoever asked; or, of a step of what a press began under the factory's conductor, whoever pressed.
    fn of_step(cx: &ActionCx, args: &kernel::Fields) -> By {
        let said = |key: &str| args.get(key).and_then(Value::as_str).filter(|said| !said.is_empty());
        let who = cx.principal();
        match said("by").filter(|_| who.id == Principal::conductor(None).id) {
            Some(actor) => By {
                actor: actor.to_string(),
                name: said("by_name").unwrap_or(actor).to_string(),
                through: said("through").map(str::to_string),
            },
            None => By::of(who, &who.name),
        }
    }

    /// `called` is the person's own name: a key's principal is called as the key is.
    fn of(who: &Principal, called: &str) -> By {
        By {
            actor: who.actor(),
            name: called.to_string(),
            through: who.key.as_ref().map(|_| who.name.clone()),
        }
    }
}

/// Refuses whoever may not stop and start `project`'s work, with nothing said of one they do not open.
fn may(who: &Principal, project: &str) -> Result<()> {
    if !who.opens.project_opened(project) {
        return Err(Error::not_found(format!("there is no project `{project}`")));
    }
    who.require(SCOPE)
}

pub fn register(registry: &mut Registry) {
    registry.add_fn(
        ActionSpec::new(
            "project.hold",
            "Stop the work of one project: nothing new begins for it, and what its agents and its blueprints have in \
             hand is ended and kept, to be taken up once as it is started again. Its board, pages, tables, channels \
             and services go on, and so does what a person asks an agent themself. The same asked twice is one.",
        )
        .required("project", T::String, "the project, by its id")
        .arg("for", T::Any, "how long it is stopped, as `1h`, which is said wherever it is shown; nothing for no end said")
        .arg("by", T::String, "who pressed, of a press the factory's conductor does this for")
        .arg("by_name", T::String, "what they are called")
        .arg("through", T::String, "what the key it was pressed through is called")
        .capability(SCOPE)
        .output("held", "whether it was not stopped already")
        .idempotent(),
        |cx, args| -> BoxFut<'static, ActionResult> {
            Box::pin(async move {
                let project = args["project"].as_str().unwrap_or_default().to_string();
                may(cx.principal(), &project).map_err(failed)?;
                let lasts = lasts(args.get("for").and_then(Value::as_str)).map_err(failed)?;
                let held = hold(cx.engine(), &project, &By::of_step(&cx, &args), lasts).await.map_err(failed)?;
                Ok(json!({ "held": held }))
            })
        },
    );
    registry.add_fn(
        ActionSpec::new(
            "project.release",
            "Start the work of one project again from where it was stopped (`project.hold`): what was in hand is taken \
             up once, and what waited begins.",
        )
        .required("project", T::String, "the project, by its id")
        .arg("by", T::String, "who pressed, of a press the factory's conductor does this for")
        .arg("by_name", T::String, "what they are called")
        .capability(SCOPE)
        .output("started", "whether it was stopped")
        .idempotent(),
        |cx, args| -> BoxFut<'static, ActionResult> {
            Box::pin(async move {
                let project = args["project"].as_str().unwrap_or_default().to_string();
                may(cx.principal(), &project).map_err(failed)?;
                let by = By::of_step(&cx, &args);
                // One that is being stopped still is started once it has been.
                stopped(cx.engine(), &project).await;
                let started = cx.engine().start_again(&project, (&by.actor, &by.name)).await.map_err(failed)?;
                Ok(json!({ "started": started }))
            })
        },
    );
}

fn failed(err: Error) -> ActionError {
    ActionError::new(err.message)
}

/// How long, as somebody says it.
fn lasts(said: Option<&str>) -> Result<Option<u64>> {
    match said.map(str::trim).filter(|said| !said.is_empty()) {
        None => Ok(None),
        Some(said) => match kernel::duration::parse(said).map_err(Error::invalid)? {
            0 => Err(Error::invalid(
                "a project's work is stopped for more than no time: say how long, such as `1h`",
            )),
            ms => Ok(Some(ms)),
        },
    }
}

async fn hold(engine: &Engine, project: &str, by: &By, lasts: Option<u64>) -> Result<bool> {
    let now = engine.journal().now_ms();
    let hold = Hold {
        stands: Stands::Holding,
        since: now,
        by: by.actor.clone(),
        by_name: by.name.clone(),
        through: by.through.clone(),
        until: lasts.map(|ms| now + ms as i64),
    };
    engine.hold(project, hold).await
}

/// Waits while `project` is being stopped.
async fn stopped(engine: &Engine, project: &str) {
    engine.until_held(project, |stands| stands != Some(Stands::Holding)).await;
}

/// How the work of `project` stands, for somebody who opens it: nothing held is nothing.
pub fn standing(engine: &Engine, project: &str) -> Value {
    let Some(hold) = engine.hold_of(project).filter(|hold| hold.stands != Stands::GoingOn) else {
        return json!({ "stopped": null });
    };
    let finishing: Vec<String> = engine.finishing_of(project).into_iter().map(|(_, step)| step).collect();
    json!({ "stopped": hold, "waits_for": finishing })
}

/// A press: `project`'s work stopped for `who`, for as long as `lasts` says. Answers once nothing new begins for it;
/// with `wait`, once nothing of it is at work. `said` in the answer says that the blueprint did not do it. `called` is
/// the name of the person who pressed, whatever key they did it through.
pub async fn stop(
    engine: &Engine,
    project: &str,
    (who, called): (&Principal, &str),
    said: Option<&str>,
    wait: bool,
) -> Result<Value> {
    may(who, project)?;
    let ms = lasts(said)?;
    engine.can_be_held(project).await?;
    let by = By::of(who, called);
    let params = json!({
        "project": project, "does": "stop", "for": said.unwrap_or_default(),
        "by": by.actor, "by_name": by.name, "through": by.through.clone().unwrap_or_default(),
    });
    let held = |stands: Option<Stands>| stands.is_some_and(|stands| stands != Stands::GoingOn);
    let begun = pressed(engine, project, params, held).await;
    if !begun {
        hold(engine, project, &by, ms).await?;
    }
    if wait {
        stopped(engine, project).await;
    }
    let mut now = standing(engine, project);
    if !begun {
        now["said"] = json!(format!("`{NAME}` did not stop it, so it was stopped without it"));
    }
    Ok(now)
}

/// A press: `project`'s work started again for `who`.
pub async fn start(engine: &Engine, project: &str, (who, called): (&Principal, &str)) -> Result<Value> {
    may(who, project)?;
    let going = |stands: Option<Stands>| stands.is_none_or(|stands| stands == Stands::GoingOn);
    if going(engine.hold_of(project).map(|hold| hold.stands)) {
        return Ok(json!({ "stopped": null, "started": false }));
    }
    let by = By::of(who, called);
    let params = json!({ "project": project, "does": "start", "by": by.actor, "by_name": by.name });
    if !pressed(engine, project, params, going).await {
        stopped(engine, project).await;
        engine.start_again(project, (&by.actor, &by.name)).await?;
    }
    Ok(json!({ "stopped": null, "started": true }))
}

/// Begins the blueprint for one press, over the one before it, and waits until `done`: whether it came to that in time.
async fn pressed(
    engine: &Engine,
    project: &str,
    params: Value,
    done: impl Fn(Option<Stands>) -> bool,
) -> bool {
    let mut principal = Principal::conductor(None);
    principal.scopes.push(SCOPE.to_string());
    let mut apply = Apply::new(NAME, principal);
    apply.key = Some(format!("pause/{project}"));
    apply.params = params.as_object().cloned().unwrap_or_default();
    // Pressed again with the same words it is begun again too.
    apply.force = true;
    let out = engine.journal().clock().sleep(PATIENCE);
    tokio::pin!(out);
    let work = async {
        if engine.apply(apply).await.is_err() {
            return false;
        }
        engine.until_held(project, &done).await;
        true
    };
    tokio::select! {
        done = work => done,
        () = &mut out => done(engine.hold_of(project).map(|hold| hold.stands)),
    }
}
