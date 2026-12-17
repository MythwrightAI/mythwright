//! A project's work turned down while an application is in use, and back on (decision 0048, *Quiet*): the action
//! that does it, and the door a press comes in by. Like a stop, a press begins `std/pause`, whose parameters say how
//! long it lasts unless asked for again, how low its programs run, and whether a command waits; it is begun under a key
//! of its own, so that an application asking for it again and again never undoes a person's stop.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::principal::PROJECTS_QUIET;
use kernel::{BoxFut, Error, Principal, Result};
use runner::{ActionResult, Engine, Quieted, Registry};
use serde_json::{Value, json};

use crate::stopping::{By, failed, lasts, may, pressed_as, standing};

/// What turning a project's work down, and back on, takes.
pub const QUIET: &str = PROJECTS_QUIET;

/// How long it lasts where nothing says, and how low its programs run: `std/pause`'s own say, which a press passes on.
const LASTS: &str = "10m";
const NICE: i64 = 10;

pub fn register(registry: &mut Registry) {
    registry.add_fn(
        ActionSpec::new(
            "project.quiet",
            "Turn the work of one project down for a while, or back on (`on: false`): its work goes on, but a step \
             whose action runs a command waits, and the programs begun for it run at a low priority. Asked again, \
             its time is moved on.",
        )
        .required("project", T::String, "the project, by its id")
        .arg("on", T::Bool, "true to turn it down, false to have it back on; true if nothing is said")
        .arg("for", T::Any, "how long it lasts unless asked for again, as `10m`")
        .arg("nice", T::Int, "the priority its programs run at, 0 to 19, the higher the lower; 10 if nothing is said")
        .arg("heavy", T::String, "`wait`, a command waits until it is back on, or `go`; `wait` if nothing is said")
        .arg("at_once", T::Int, "how many of its agents' turns that work asked for are begun at once; 0 for no limit")
        .arg("by", T::String, "who pressed, of a press the factory's conductor does this for")
        .arg("by_name", T::String, "what they are called")
        .arg("through", T::String, "what the key it was pressed through is called")
        .capability(QUIET)
        .output("quiet", "whether it is turned down now")
        .idempotent(),
        |cx, args| -> BoxFut<'static, ActionResult> {
            Box::pin(async move {
                let project = args["project"].as_str().unwrap_or_default().to_string();
                may(cx.principal(), &project, QUIET).map_err(failed)?;
                let by = By::of_step(&cx, &args);
                if args.get("on").and_then(Value::as_bool) == Some(false) {
                    cx.engine().turn_up(&project, (&by.actor, &by.name)).await.map_err(failed)?;
                    return Ok(json!({ "quiet": false }));
                }
                let said = args.get("for").and_then(Value::as_str).filter(|said| !said.is_empty());
                let lasts = lasts(Some(said.unwrap_or(LASTS))).map_err(failed)?.unwrap_or_default();
                let nice = args.get("nice").and_then(Value::as_i64).unwrap_or(NICE);
                if !(0..=19).contains(&nice) {
                    return Err(failed(Error::invalid(format!("`nice` is from 0 to 19, not {nice}"))));
                }
                let heavy_waits = match args.get("heavy").and_then(Value::as_str).unwrap_or("wait") {
                    "wait" | "" => true,
                    "go" => false,
                    other => return Err(failed(Error::invalid(format!("`heavy` is `wait` or `go`, not `{other}`")))),
                };
                let at_once = args.get("at_once").and_then(Value::as_u64).filter(|most| *most > 0);
                let at_once = at_once.map(|most| u32::try_from(most).unwrap_or(u32::MAX));
                let now = cx.engine().journal().now_ms();
                let quiet = Quieted {
                    since: cx.engine().quiet_of(&project).map_or(now, |was| was.since),
                    until: now + lasts as i64,
                    by: by.actor,
                    by_name: by.name,
                    through: by.through,
                    nice: nice as i32,
                    heavy_waits,
                    at_once,
                };
                cx.engine().turn_down(&project, quiet).await.map_err(failed)?;
                Ok(json!({ "quiet": true }))
            })
        },
    );
}

/// A press: `project`'s work turned down for `who`, for as long as `said`, or `std/pause`'s own, says; or back on.
pub async fn quiet(
    engine: &Engine,
    project: &str,
    (who, by): (&Principal, &By),
    said: Option<&str>,
    on: bool,
) -> Result<Value> {
    may(who, project, QUIET)?;
    lasts(said)?;
    engine.can_be_held(project).await?;
    let does = if on { "quiet" } else { "on" };
    let mut params = json!({
        "project": project, "does": does, "by": by.actor, "by_name": by.name,
        "through": by.through.clone().unwrap_or_default(),
    });
    if let Some(said) = said {
        params["for"] = json!(said);
    }
    // Reached once it was written again: turned down or its time moved on; or back on, once it is not turned down.
    let before = engine.quiet_written(project);
    let reached = || match on {
        true => engine.quiet_written(project) > before,
        false => engine.quiet_of(project).is_none(),
    };
    if !pressed_as(engine, (project, "quiet"), params, reached).await {
        return Err(Error::unavailable(format!(
            "`{}` did not turn the work of `{project}` {}: it says why in its run (`{} runs`)",
            crate::stopping::NAME,
            if on { "down" } else { "back on" },
            brand::CLI
        )));
    }
    Ok(standing(engine, project).await)
}
