//! A project's work stopped and started again by a press, or every project's (decision 0048): the two actions that do
//! it, and the door a press comes in by.
//!
//! The hold is the runner's ([`runner::Engine::hold`]). When it is asked for, and what is done around it, is
//! `std/pause`'s, which a press begins under the factory's own conductor. A factory may have changed that blueprint,
//! and a press is to hold whatever came of it: where the project is not held [`PATIENCE`] after the press, the door
//! holds it itself and says so.
//!
//! **The confirmation.** A stop of a project with something at work says what, and does nothing, until it is told
//! which of the two choices is made: `terminate` cuts what can be cut now, and `safe` lets it finish. Nothing at work,
//! it stops with no question.

use std::time::Duration;

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::principal::{PROJECTS_START, PROJECTS_STOP};
use kernel::{BoxFut, Error, Principal, Result};
use runner::{ActionCx, ActionError, ActionResult, Apply, AtWork, Engine, Hold, How, Registry, Stands};
use serde_json::{Value, json};

/// What stopping a project's work takes, and what starting it again takes.
pub const STOP: &str = PROJECTS_STOP;
pub const START: &str = PROJECTS_START;

/// The blueprint a press begins.
pub const NAME: &str = "std/pause";

/// How long the blueprint is given to have done what was pressed.
pub const PATIENCE: Duration = Duration::from_secs(10);

/// Who pressed, as an actor and by name, and what the key it was pressed through is called.
pub struct By {
    pub(crate) actor: String,
    pub(crate) name: String,
    pub(crate) through: Option<String>,
}

impl By {
    /// Whoever asked; or, of a step of what a press began under the factory's conductor, whoever pressed.
    pub(crate) fn of_step(cx: &ActionCx, args: &kernel::Fields) -> By {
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
    pub fn of(who: &Principal, called: &str) -> By {
        By {
            actor: who.actor(),
            name: called.to_string(),
            through: who.key.as_ref().map(|_| who.name.clone()),
        }
    }
}

/// Refuses whoever may not do `scope` to `project`'s work, with nothing said of one they do not open.
pub(crate) fn may(who: &Principal, project: &str, scope: &str) -> Result<()> {
    if !who.opens.project_opened(project) {
        return Err(Error::not_found(format!("there is no project `{project}`")));
    }
    who.require(scope)
}

/// The choice of a confirmation, as it is said.
pub fn how(said: Option<&str>) -> Result<Option<How>> {
    match said.map(str::trim).filter(|said| !said.is_empty()) {
        None => Ok(None),
        Some("terminate") => Ok(Some(How::Terminate)),
        Some("safe") => Ok(Some(How::Safe)),
        Some(other) => Err(Error::invalid(format!(
            "`{other}` is no way to stop: say `terminate`, which cuts what is at work now, or `safe`, which lets it \
             finish"
        ))),
    }
}

pub fn register(registry: &mut Registry) {
    registry.add_fn(
        ActionSpec::new(
            "project.hold",
            "Stop the work of one project: nothing new begins for it, and what its agents and its blueprints have in \
             hand is cut and kept to be taken up once (`terminate`), or let finish (`safe`). What may not be cut half \
             way finishes first either way. Its board, pages, tables and channels go on, and so does what a person \
             asks an agent themself. The same asked twice is one; terminate asked over a safe stop cuts now.",
        )
        .required("project", T::String, "the project, by its id")
        .arg("how", T::String, "`terminate` or `safe`; `terminate` if nothing is said")
        .arg("services", T::String, "`stop`, the services its work started stopped with it, or `keep`; `stop` if nothing is said")
        .arg("for", T::Any, "how long it is stopped, as `1h`, which is said wherever it is shown; nothing for no end said")
        .arg("by", T::String, "who pressed, of a press the factory's conductor does this for")
        .arg("by_name", T::String, "what they are called")
        .arg("through", T::String, "what the key it was pressed through is called")
        .capability(STOP)
        .output("held", "whether it changed anything")
        .idempotent(),
        |cx, args| -> BoxFut<'static, ActionResult> {
            Box::pin(async move {
                let project = args["project"].as_str().unwrap_or_default().to_string();
                may(cx.principal(), &project, STOP).map_err(failed)?;
                let lasts = lasts(args.get("for").and_then(Value::as_str)).map_err(failed)?;
                let how = how(args.get("how").and_then(Value::as_str)).map_err(failed)?.unwrap_or_default();
                let by = By::of_step(&cx, &args);
                let keeps = match args.get("services").and_then(Value::as_str).unwrap_or("stop") {
                    "keep" => true,
                    "stop" | "" => false,
                    other => return Err(failed(Error::invalid(format!("`{other}` is not `stop` or `keep`")))),
                };
                let held = hold(cx.engine(), &project, &by, (how, keeps), lasts).await.map_err(failed)?;
                Ok(json!({ "held": held }))
            })
        },
    );
    registry.add_fn(
        ActionSpec::new(
            "project.release",
            "Start the work of one project again from where it was stopped (`project.hold`): what was cut is taken up \
             once, and what waited begins. Pressed while it is being stopped, nothing more is cut.",
        )
        .required("project", T::String, "the project, by its id")
        .arg("by", T::String, "who pressed, of a press the factory's conductor does this for")
        .arg("by_name", T::String, "what they are called")
        .capability(START)
        .output("started", "whether it was stopped")
        .idempotent(),
        |cx, args| -> BoxFut<'static, ActionResult> {
            Box::pin(async move {
                let project = args["project"].as_str().unwrap_or_default().to_string();
                may(cx.principal(), &project, START).map_err(failed)?;
                let by = By::of_step(&cx, &args);
                let started = cx.engine().start_again(&project, (&by.actor, &by.name)).await.map_err(failed)?;
                Ok(json!({ "started": started }))
            })
        },
    );
}

pub(crate) fn failed(err: Error) -> ActionError {
    ActionError::new(err.message)
}

/// How long, as somebody says it.
pub(crate) fn lasts(said: Option<&str>) -> Result<Option<u64>> {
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

async fn hold(
    engine: &Engine,
    project: &str,
    by: &By,
    (how, keeps): (How, bool),
    lasts: Option<u64>,
) -> Result<bool> {
    let now = engine.journal().now_ms();
    let hold = Hold {
        stands: Stands::Holding,
        how,
        since: now,
        by: by.actor.clone(),
        by_name: by.name.clone(),
        through: by.through.clone(),
        until: lasts.map(|ms| now + ms as i64),
        keeps_services: keeps,
    };
    engine.hold(project, hold).await
}

/// Waits while `project` is being stopped.
async fn stopped(engine: &Engine, project: &str) {
    engine.until_held(project, |stands| stands != Some(Stands::Holding)).await;
}

/// How the work of `project` stands, for somebody who opens it: whether it is stopped, and what is at work, as a
/// confirmation says it.
pub async fn standing(engine: &Engine, project: &str) -> Value {
    let hold = engine.hold_of(project);
    let state = match hold.as_ref().map(|hold| hold.stands) {
        None => "on",
        Some(Stands::Holding) => "stopping",
        Some(Stands::Held) => "stopped",
        Some(Stands::GoingOn) => "starting",
    };
    let stopped = hold.filter(|hold| hold.stands != Stands::GoingOn);
    let quiet = engine.quiet_of(project);
    let state = if state == "on" && quiet.is_some() { "quiet" } else { state };
    let at_work = engine.at_work(project).await;
    json!({ "project": project, "state": state, "stopped": stopped, "quiet": quiet, "at_work": at_work })
}

/// What a person is asked before `project` is stopped with something at work; nothing where nothing is.
pub fn asked(project: &str, at_work: &AtWork) -> Option<String> {
    if at_work.cut.is_empty() && at_work.finishes.is_empty() {
        return None;
    }
    let mut said = format!("Stopping `{project}`:");
    if !at_work.cut.is_empty() {
        said.push_str(&format!(" at work now is {}.", at_work.cut.join(", ")));
    }
    if !at_work.finishes.is_empty() {
        said.push_str(&format!(" Not cut half way, and finished first: {}.", at_work.finishes.join(", ")));
    }
    said.push_str(&format!(
        " Say how: `terminate` cuts what is at work now, and it goes on from there at Start; `safe` lets it finish, \
         and nothing new begins (`{} work stop {project} --terminate`, or `--safe`)",
        brand::CLI
    ));
    Some(said)
}

/// A press: `project`'s work stopped for `who`, for as long as `lasts` says. With something at work and no choice
/// said, nothing is done and the person is asked. Answers once nothing new begins for it; with `wait`, once nothing of
/// it is at work. `said` in the answer says that the blueprint did not do it.
pub async fn stop(
    engine: &Engine,
    project: &str,
    by: (&Principal, &By),
    (said, how): (Option<&str>, Option<How>),
    wait: bool,
) -> Result<Value> {
    let (who, by) = by;
    may(who, project, STOP)?;
    let ms = lasts(said)?;
    engine.can_be_held(project).await?;
    // Being started again, what is at work is said once the start has come to its end (`Engine::hold` waits too).
    engine.until_held(project, |stands| stands != Some(Stands::GoingOn)).await;
    let going = engine.hold_of(project).is_none();
    let how = match how {
        Some(how) => how,
        None if going => match asked(project, &engine.at_work(project).await) {
            Some(asked) => return Err(Error::conflict(asked)),
            None => How::Terminate,
        },
        None => How::Terminate,
    };
    let params = json!({
        "project": project, "does": "stop", "how": how, "for": said.unwrap_or_default(),
        "by": by.actor, "by_name": by.name, "through": by.through.clone().unwrap_or_default(),
    });
    let wanted =
        move |hold: Option<&Hold>| hold.is_some_and(|hold| hold.stands != Stands::GoingOn && hold.how == how);
    let begun = pressed(engine, project, params, wanted).await;
    if !begun {
        hold(engine, project, by, (how, false), ms).await?;
    }
    if wait {
        stopped(engine, project).await;
    }
    let mut now = standing(engine, project).await;
    if !begun {
        now["said"] = json!(format!("`{NAME}` did not stop it, so it was stopped without it"));
    }
    Ok(now)
}

/// A press: `project`'s work started again for `who`.
pub async fn start(engine: &Engine, project: &str, (who, by): (&Principal, &By)) -> Result<Value> {
    may(who, project, START)?;
    let Some(answer) = engine.next_start(project).await else {
        let mut now = standing(engine, project).await;
        now["started"] = json!(false);
        return Ok(now);
    };
    let params = json!({ "project": project, "does": "start", "by": by.actor, "by_name": by.name });
    // The blueprint's deadline is for beginning the start. Once it has
    // begun, wait for the conductor's answer even if that takes longer.
    let going =
        |hold: Option<&Hold>| answer().is_some() || hold.is_none_or(|hold| hold.stands == Stands::GoingOn);
    if !pressed(engine, project, params, going).await {
        engine.start_again(project, (&by.actor, &by.name)).await?;
    }
    engine.until_held(project, |_| answer().is_some()).await;
    answer().ok_or_else(|| Error::unavailable("the daemon stopped while starting the project"))??;
    let mut now = standing(engine, project).await;
    now["started"] = json!(true);
    Ok(now)
}

/// The projects a press for everything is for: those `who` opens whose work can be stopped by itself, and those it
/// cannot, each with why.
pub async fn every(
    engine: &Engine,
    who: &Principal,
    projects: Vec<String>,
) -> (Vec<String>, Vec<(String, String)>) {
    let (mut each, mut not) = (Vec::new(), Vec::new());
    for project in projects.into_iter().filter(|project| who.opens.project_opened(project)) {
        match engine.can_be_held(&project).await {
            Ok(()) => each.push(project),
            Err(why) => not.push((project, why.message)),
        }
    }
    (each, not)
}

/// Begins the blueprint for one press, over the one before it, and waits until `done`: whether it came to that in time.
async fn pressed(
    engine: &Engine,
    project: &str,
    params: Value,
    done: impl Fn(Option<&Hold>) -> bool,
) -> bool {
    let reached = || done(engine.hold_of(project).as_ref());
    pressed_as(engine, (project, "pause"), params, reached).await
}

/// Begins the blueprint for one press under `key` and the project, over the one before it, and waits until `reached`:
/// whether it came to that in time.
pub(crate) async fn pressed_as(
    engine: &Engine,
    (project, key): (&str, &str),
    params: Value,
    reached: impl Fn() -> bool,
) -> bool {
    let mut principal = Principal::conductor(None);
    principal.scopes.extend([STOP.to_string(), START.to_string(), crate::quieting::QUIET.to_string()]);
    let mut apply = Apply::new(NAME, principal);
    apply.key = Some(format!("{key}/{project}"));
    apply.params = params.as_object().cloned().unwrap_or_default();
    // Pressed again with the same words it is begun again too.
    apply.force = true;
    let out = engine.journal().clock().sleep(PATIENCE);
    tokio::pin!(out);
    let work = async {
        if engine.apply(apply).await.is_err() {
            return false;
        }
        engine.until_held(project, |_| reached()).await;
        true
    };
    tokio::select! {
        done = work => done,
        () = &mut out => reached(),
    }
}
