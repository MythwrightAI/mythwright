//! The steps `std/automations` decides for an automation that is due:
//! what is to be done of it (`automation.due`), one thing of it done
//! (`automation.do`), and what came of it said (`automation.done`). Each
//! goes by the ticket its event named (`act`), is asked of whoever wrote
//! the automation as they are now, and is the same done twice.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use conductor::{ActionError, ActionResult, Registry};
use kernel::{BoxFut, Fields};
use serde_json::Value;
use studio::Studio;

use crate::Automations;

pub(crate) fn text(args: &Fields, name: &str) -> String {
    args.get(name).and_then(Value::as_str).unwrap_or_default().to_string()
}

/// Adds them, over the studio.
pub fn register(registry: &mut Registry, studio: &Studio) {
    let project = "the project whose table it is of (default: this instance's)";
    let keeper = Automations::new(studio.clone());
    let due = keeper.clone();
    registry.add_fn(
        ActionSpec::new(
            "automation.due",
            "What an automation that is due is to do: each thing, as its row says it now, or why nothing.",
        )
        .required("act", T::String, "which acting it is, as `automation.due` named it")
        .arg("project", T::String, project)
        .capability("records:read")
        .output("steps", "what it does, each with `do`; none where it does nothing")
        .output("why", "why it does nothing, where it does not: it is off, its row or the one it acts on is gone, it was done already, or whoever wrote it may not do it")
        .idempotent(),
        move |cx, args| -> BoxFut<'static, ActionResult> {
            let keeper = due.clone();
            Box::pin(async move {
                let project = project_of(cx.project(), &args)?;
                keeper.due(&project, &text(&args, "act")).await
            })
        },
    );

    let doing = keeper.clone();
    registry.add_fn(
        ActionSpec::new(
            "automation.do",
            "Do one thing of an automation that is due, as the factory's bot and within what whoever wrote it may do.",
        )
        .required("act", T::String, "which acting it is, as `automation.due` named it")
        .required("step", T::Int, "which of the things it does, the first being 0")
        .arg("project", T::String, project)
        .capability("records:read")
        .output("ask", "of one that asks an agent: the agent (`slot`), the words (`prompt`) and the channel it answers in, for `agent.task` to ask; nothing of any other")
        .idempotent(),
        move |cx, args| -> BoxFut<'static, ActionResult> {
            let keeper = doing.clone();
            Box::pin(async move {
                let project = project_of(cx.project(), &args)?;
                let step = args.get("step").and_then(Value::as_u64).unwrap_or_default() as usize;
                keeper.step(&cx, &project, &text(&args, "act"), step).await
            })
        },
    );

    registry.add_fn(
        ActionSpec::new(
            "automation.done",
            "Say what came of an automation that was due: shown beside it as when it last acted.",
        )
        .required("act", T::String, "which acting it was, as `automation.due` named it")
        .arg("came", T::String, "what could not be done and why; empty where everything was")
        .arg("project", T::String, project)
        .capability("records:read")
        .idempotent(),
        move |cx, args| -> BoxFut<'static, ActionResult> {
            let keeper = keeper.clone();
            Box::pin(async move {
                let project = project_of(cx.project(), &args)?;
                keeper.done(&project, &text(&args, "act"), &text(&args, "came"), cx.source()).await
            })
        },
    );
}

fn project_of(own: Option<&str>, args: &Fields) -> Result<String, ActionError> {
    let said = text(args, "project");
    match (said.trim(), own) {
        ("", Some(own)) => Ok(own.to_string()),
        ("", None) => Err(ActionError::new("say which `project`: this runs for none")),
        (said, _) => Ok(said.to_string()),
    }
}
