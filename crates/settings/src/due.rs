//! `triggers.due`: the factory says that the time of day a row of a project's `triggers` goes by has come
//! (`pipeline.due`), for whatever started what waits for it (`std/pipeline-at`, started by `std/pipeline`,
//! `std/synced` and `std/retain`), which hears its own (`scope: own`).
//!
//! It is the factory's own saying, and not whoever applied the triggers' (card 1573): a time coming is nothing they
//! were let say, and asking them `emit` for it left a timer that everything said was in order never to run. What the
//! pipeline then runs is still held to what they may do, since it runs as them. The topic is this action's alone, so
//! nobody says anything else by it, and only what started the waiting hears it.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::{BoxFut, Fields};
use runner::{ActionError, ActionResult, Registry};
use serde_json::{Value, json};

/// What is said.
pub const DUE: &str = "pipeline.due";

fn text(args: &Fields, key: &str) -> String {
    args.get(key).map(kernel::text::display).unwrap_or_default().trim().to_string()
}

/// Whether this step of this run said it already: a run is one time come, and says it once.
async fn said(cx: &runner::ActionCx, project: &str) -> bool {
    let journal = cx.engine().journal().of(Some(project));
    let asked = journal::EventQuery {
        topics: DUE.into(),
        run: Some(cx.run().to_string()),
        limit: 16,
        newest_first: true,
        ..Default::default()
    };
    journal
        .read(asked)
        .await
        .unwrap_or_default()
        .iter()
        .any(|event| event.source.step.as_deref() == Some(cx.step()))
}

pub fn register(registry: &mut Registry) {
    let spec = ActionSpec::new(
        "triggers.due",
        "Say, as the factory, that the time of day a row of a project's triggers goes by has come (`pipeline.due`), for whatever started this to hear and run its pipeline: no `emit` is asked of whoever applied it.",
    )
    .required("row", T::String, "the row whose time came, by its id")
    .arg("project", T::String, "the project whose triggers it is a row of (default: this instance's)")
    .arg("at", T::Any, "when it came, as the time of day handed it said (`time.came`'s `at`)")
    .output("row", "the row that was said to be due")
    .idempotent();
    registry.add_fn(spec, |cx, args| -> BoxFut<'static, ActionResult> {
        Box::pin(async move {
            let row = text(&args, "row");
            if row.is_empty() {
                return Err(ActionError::new("`row` is the row of the triggers whose time came, by its id"));
            }
            let project = Some(text(&args, "project"))
                .filter(|project| !project.is_empty())
                .or_else(|| cx.project().map(str::to_string))
                .ok_or_else(|| {
                    ActionError::new(
                        "a row's time is said for a project: say `project`, or apply this for one",
                    )
                })?;
            // Done again after a stop, it says nothing it said before: one said twice runs the row's pipeline twice.
            if cx.again() && said(&cx, &project).await {
                return Ok(json!({ "row": row }));
            }
            let at = args.get("at").cloned().unwrap_or(Value::Null);
            cx.emit_as_the_factory(DUE, json!({ "project": project, "row": row, "at": at })).await?;
            Ok(json!({ "row": row }))
        })
    });
}
