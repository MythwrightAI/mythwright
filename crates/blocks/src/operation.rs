//! `operation.begin`: an operation's id, for a step that hands work to
//! another side some way other than a wait's own `say` (`emit`,
//! `http.request`, a call). The other side names it in its answer
//! (`replies_to`), and a later `wait` with `replies_to` and its `event` is
//! handed that answer, said before or after the wait began. The id is
//! made here, random, never by the behaviour; and it is the step's output,
//! kept as any step's is, so a run taken up after a stop is shown the same.

use behaviour::ActionSpec;
use kernel::BoxFut;
use runner::{ActionResult, Registry};
use serde_json::json;

/// Adds `operation.begin` to what a behaviour can do.
pub fn register(registry: &mut Registry) {
    let spec = ActionSpec::new(
        "operation.begin",
        "Begin an operation handed to another side: an id it names in its answer (`replies_to`), which a later `wait` with `replies_to` is handed, said before the wait or after.",
    )
    .output("operation", "the operation's id, to send with what is handed over and to name in `replies_to`")
    .idempotent();
    registry.add_fn(spec, |_, _| -> BoxFut<'static, ActionResult> {
        Box::pin(async move { Ok(json!({ "operation": kernel::id::operation() })) })
    });
}
