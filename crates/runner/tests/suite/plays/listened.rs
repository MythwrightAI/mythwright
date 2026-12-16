//! A wait decided beside the step whose answer it waits for, stopped anywhere and started again: the order a behaviour
//! listens first in, so that an answer said before the step is over is heard (card 1487, and 1567 for what a stop does
//! to it).
//!
//! Where the wait listens from is taken as it is begun, before the step beside it is. Stopped just after the wait's row
//! is written and before the wait has saved that place, it has to be taken up from there and not from where the journal
//! is by then: what it waits for has been said meanwhile, and is not said again.

use std::sync::Arc;

use behaviour::{ActionSpec, Shipped, View};
use runner::Registry;
use serde_json::{Value, json};

use super::asked;
use crate::anywhere::{Scenario, anywhere};
use crate::behaved::{add, gave, meta, staged};
use crate::{Shared, action};

/// What is asked outside answers twice: with an event, and then to whoever asked. Done again, it finds that it has said
/// so and says nothing more, as a service asked twice under one key does.
pub(crate) fn stand_ins(registry: &mut Registry, shared: &Arc<Shared>) {
    let spec = ActionSpec::new(
        "test.asks-outside",
        "Ask outside: it is said to be settled before this is answered.",
    )
    .idempotent();
    action(registry, spec, shared, |cx, _, _| async move {
        let journal = cx.engine().journal().clone();
        let said = journal::EventQuery { topics: "ask.settled".into(), limit: 1, ..Default::default() };
        if journal.read(said).await?.is_empty() {
            journal
                .emit("ask.settled", kernel::Source::actor("user:ada"), json!({ "word": "settled" }))
                .await?;
        }
        Ok(json!({ "asked": true }))
    });
}

/// Listens for the answer and asks, both in one answer, and ends with what it heard.
fn listens_first(view: &View) -> Value {
    let wait = json!({ "key": "answer", "do": "wait", "with": { "event": "ask.settled" } });
    let ask = json!({ "key": "ask", "do": "test.asks-outside", "with": {} });
    let heard = gave(view, "answer").map_or(Value::Null, |answer| answer["event"]["data"]["word"].clone());
    staged(view, &[vec![wait, ask]], json!({ "end": "done", "said": { "heard": heard } }))
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    add(shipped, meta("test/listens-first", &["test.asks-outside"], &["done"]), listens_first);
}

#[tokio::test]
async fn an_answer_said_by_the_step_beside_its_wait_is_heard_wherever_the_conductor_is_stopped() {
    let found = anywhere(Scenario::of("listens-first", "behaviour:test/listens-first@1")).await;
    let run = &found.usual["runs"]["test/listens-first@1[test/listens-first]"]["main"][0];
    assert_eq!(run["outputs"], json!({ "heard": "settled" }), "{}", found.usual);
    assert_eq!(asked(&found, "ask:test.asks-outside"), 1);
    found.held();
}
