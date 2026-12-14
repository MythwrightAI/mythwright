//! `project.begin`: a project added and set up, as whoever applied the
//! text asking: what adding a project with `set_up` does (`POST
//! /api/projects`), for a blueprint of no project (`std/starter`, which the
//! factory's conductor offers). `project.set_up` sets up only the project
//! its own instance is of, and a project that is not there yet is nobody's.
//!
//! The project is called what was asked, or, `anew`, that with a number
//! after it where that is taken. Not `anew`, a project of the name that
//! is there is given what it was not yet, as one that is added is.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::{BoxFut, Fields};
use runner::{ActionError, ActionResult, Registry};
use serde_json::{Value, json};
use studio::Studio;

use crate::usual;

/// The most numbers tried after a name that is taken.
const TRIED: usize = 100;

pub fn register(registry: &mut Registry, studio: Studio) {
    let spec = ActionSpec::new(
        "project.begin",
        "Add a project and set it up with what it is asked to start with, as whoever applied this: what adding a \
         project with `set_up` does.",
    )
    .making("a project", "name")
    .required("name", T::String, "what the project is called")
    .arg(
        "set_up",
        T::Any,
        "what it starts with: `true` for the usual's rows that are on, or a list of their names (`board`, \
         `docs`, `fleet`)",
    )
    .arg("anew", T::Bool, "a new project whatever is there: where the name is taken, the first free with a number after it")
    .capability("projects:write")
    .output("id", "the project's id")
    .output("name", "what it is called")
    .output("set_up", "what it was given, and what it was not, with why");
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
        let studio = studio.clone();
        Box::pin(async move { begin(&cx, &studio, &args).await })
    });
}

async fn begin(cx: &runner::ActionCx, studio: &Studio, args: &Fields) -> ActionResult {
    let who = cx.principal();
    let name = args.get("name").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let asked =
        usual::asked(cx.engine(), &json!({ "set_up": args.get("set_up").cloned().unwrap_or(json!(true)) }))
            .await
            .map_err(|err| ActionError::new(err.message))?;
    // Asked for a project of a name, one that is there is given what it was not yet.
    let anew = args.get("anew").and_then(Value::as_bool).unwrap_or(false);
    let found = match anew {
        false => studio.projects.get(&kernel::text::slug(&name)).await.ok(),
        true => None,
    };
    let rows = asked.unwrap_or_default();
    let (project, given) = match found {
        Some(project) => {
            let given = usual::give_later(cx.engine(), &project, who, &rows)
                .await
                .map_err(|err| ActionError::new(err.message))?;
            (project, given)
        }
        None => {
            let called = free(studio, &name).await?;
            let documents = usual::documents(Some(rows.as_slice()));
            let (project, _) = studio
                .projects
                // Nothing is marked owed: an action stopped before its end is asked again, and finds the project made.
                .create_begun(&called, None, who, documents, None, None)
                .await
                .map_err(|err| ActionError::new(err.message))?;
            (project.clone(), usual::give(cx.engine(), &project, who, &rows).await)
        }
    };
    Ok(json!({ "id": project.id, "name": project.name, "set_up": given }))
}

/// `name`, or the first of `name 2`, `name 3`, … that no project is called.
async fn free(studio: &Studio, name: &str) -> Result<String, ActionError> {
    for nth in 1..=TRIED {
        let called = match nth {
            1 => name.to_string(),
            nth => format!("{name} {nth}"),
        };
        if studio.projects.get(&kernel::text::slug(&called)).await.is_err() {
            return Ok(called);
        }
    }
    Err(ActionError::new(format!(
        "every name from `{name}` to `{name} {TRIED}` is a project's already; give another"
    )))
}
