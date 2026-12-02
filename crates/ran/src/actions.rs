//! What a blueprint, and so an agent, runs a page's block with
//! (`code.run`): to check what a page says a block prints, or that a
//! challenge's solution passes its hidden tests and its starter fails them;
//! and what it keeps a block's hidden tests with (`code.tests`). They are
//! there while running blocks is on and gone while it is off, as a
//! package's own actions are, and take what they take
//! (`extensions:<package>`); keeping tests takes changing the page too.

use std::sync::Arc;

use behaviour::{ActionSpec, ValueType as T};
use conductor::{Action, ActionCx, ActionError, ActionResult, Brought};
use kernel::{BoxFut, Fields};
use serde_json::{Value, json};

use crate::{Asked, Ran};

/// What it is asked as.
pub const RUN: &str = "code.run";
/// What a block's hidden tests are kept with.
pub const TESTS: &str = "code.tests";

fn spec(name: &str, package: &str) -> ActionSpec {
    if name == TESTS {
        return ActionSpec::new(
            TESTS,
            "Keep a block's hidden tests beside its page: run after the block whose fence names them \
             (`tests=<name>`), never shown to whoever may not change the page. Empty tests take them away.",
        )
        .required("page", T::String, "the page: `topic:<id>`, or `file:<project>:<path>` for a document")
        .required("name", T::String, "the name the block's fence gives them (`tests=<name>`)")
        .required("tests", T::String, "the tests, in the block's language, written to run after it")
        .capability(&format!("extensions:{package}"))
        .output("kept", "whether there are tests of that name now");
    }
    ActionSpec::new(
        RUN,
        "Run a block of code of a page behind the wall, as the page keeps it, and keep its run with the page: what \
         it printed, its errors, how it ended and how long it took.",
    )
    .required("page", T::String, "the page: `topic:<id>`, or `file:<project>:<path>` for a document")
    .required("block", T::Int, "which of its blocks that name their language, from nought")
    .arg("seconds", T::Int, "a shorter time than its runner's, in seconds")
    .arg("code", T::String, "code to run in place of the block as the page keeps it, with its hidden tests")
    .capability(&format!("extensions:{package}"))
    .output("output", "what it printed")
    .output("errors", "what it printed as errors")
    .output("exit", "the code it ended with, where it ended by itself")
    .output("ms", "how long it ran, in milliseconds")
    .output("stopped", "why it was stopped, where it was")
    .output("tests", "how its hidden tests went, where it has some: `name`, `passed`, `total`, `failed`")
}

/// The action while running blocks is on.
pub(crate) struct Offered {
    pub(crate) ran: Ran,
}

struct Run {
    ran: Ran,
    spec: ActionSpec,
}

impl Brought for Offered {
    fn action(&self, name: &str) -> Option<Arc<dyn Action>> {
        let runs = [RUN, TESTS].contains(&name).then(|| self.ran.on().ok()).flatten()?;
        Some(Arc::new(Run { ran: self.ran.clone(), spec: spec(name, &runs.package) }))
    }

    fn specs(&self) -> Vec<ActionSpec> {
        self.ran
            .on()
            .map(|runs| [RUN, TESTS].map(|name| spec(name, &runs.package)).to_vec())
            .unwrap_or_default()
    }

    fn absent(&self, name: &str, _once_here: bool) -> Option<String> {
        [RUN, TESTS].contains(&name).then(|| self.ran.on().err().map(|err| err.message)).flatten()
    }
}

impl Action for Run {
    fn spec(&self) -> &ActionSpec {
        &self.spec
    }

    fn run(&self, cx: ActionCx, args: Fields) -> BoxFut<'static, ActionResult> {
        let ran = self.ran.clone();
        let tests = self.spec.name == TESTS;
        Box::pin(async move {
            let page = args.get("page").and_then(Value::as_str).unwrap_or_default().to_string();
            if tests {
                let text =
                    |name: &str| args.get(name).and_then(Value::as_str).unwrap_or_default().to_string();
                let kept = ran.set_tests(&page, &text("name"), &text("tests"), cx.principal()).await?;
                return Ok(json!({ "kept": kept["kept"] }));
            }
            let block = args
                .get("block")
                .and_then(Value::as_u64)
                .ok_or_else(|| ActionError::new("`block` is a whole number from nought"))?;
            let asked = Asked {
                page,
                block: block as usize,
                seconds: args.get("seconds").and_then(Value::as_u64),
                code: args.get("code").and_then(Value::as_str).map(str::to_string),
                ..Asked::default()
            };
            let answer = ran.run(asked, cx.principal()).await?;
            if let Some(said) = answer.get("said").and_then(Value::as_str) {
                return Err(ActionError::new(said));
            }
            let outcome = &answer["run"]["outcome"];
            Ok(json!({
                "output": outcome["output"], "errors": outcome["errors"], "exit": outcome["exit"],
                "ms": outcome["ms"], "stopped": outcome["stopped"], "tests": outcome["tests"],
            }))
        })
    }
}
