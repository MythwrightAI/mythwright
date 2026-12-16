//! A wait decided beside the step whose answer it waits for, stopped anywhere and started again: the order a behaviour
//! listens first in, so that an answer said before the step is over is heard (card 1487, and 1567 for what a stop does
//! to it).
//!
//! Where the wait listens from is taken as it is begun, before the step beside it is. Stopped just after the wait's row
//! is written and before the wait has saved that place, it has to be taken up from there and not from where the journal
//! is by then: what it waits for has been said meanwhile, and is not said again.

use std::sync::Arc;
use std::time::Duration;

use behaviour::{ActionSpec, Shipped, View};
use kernel::Clock;
use runner::Registry;
use serde_json::{Value, json};

use super::asked;
use crate::anywhere::{Scenario, anywhere};
use crate::behaved::{add, gave, meta, staged};
use crate::{Rig, Shared, action};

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

/// Listens for the answer and asks, both in one answer and in either order, and ends with what it heard.
fn listens(view: &View, first: bool) -> Value {
    let wait = json!({ "key": "answer", "do": "wait", "with": { "event": "ask.settled" } });
    let ask = json!({ "key": "ask", "do": "test.asks-outside", "with": {} });
    let heard = gave(view, "answer").map_or(Value::Null, |answer| answer["event"]["data"]["word"].clone());
    let both = if first { vec![wait, ask] } else { vec![ask, wait] };
    staged(view, &[both], json!({ "end": "done", "said": { "heard": heard } }))
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    add(shipped, meta("test/listens-first", &["test.asks-outside"], &["done"]), |view| listens(view, true));
    add(shipped, meta("test/asks-first", &["test.asks-outside"], &["done"]), |view| listens(view, false));
}

#[tokio::test]
async fn an_answer_said_by_the_step_beside_its_wait_is_heard_wherever_the_conductor_is_stopped() {
    heard("listens-first", "behaviour:test/listens-first@1").await;
}

#[tokio::test]
async fn an_answer_said_by_the_step_decided_before_its_wait_is_heard_wherever_the_conductor_is_stopped() {
    heard("asks-first", "behaviour:test/asks-first@1").await;
}

async fn heard(name: &'static str, text: &'static str) {
    let found = anywhere(Scenario::of(name, text)).await;
    let run = &found.usual["runs"][format!("test/{name}@1[test/{name}]")]["main"][0];
    assert_eq!(run["outputs"], json!({ "heard": "settled" }), "{}", found.usual);
    assert_eq!(asked(&found, "ask:test.asks-outside"), 1);
    // Whichever is decided first, the wait is written down before the other is begun.
    let begun =
        found.places.iter().filter(|place| place.topic == "step.started").map(|place| place.step.as_str());
    assert_eq!(begun.collect::<Vec<_>>(), ["answer", "ask"]);
    found.held();
}

#[tokio::test]
async fn a_wait_stopped_as_it_began_ends_when_it_was_going_to() {
    let mut rig = Rig::on_a_file().await;
    rig.journal.shut_after(|event| event.topic == "step.started");
    let begun = rig.clock.now_ms();
    let applied = rig.engine.apply(rig.request("behaviour:test/naps@1", json!({})));
    tokio::select! {
        _ = applied => rig.journal.shut().await,
        () = rig.journal.shut() => {}
    }
    rig.clock.advance(Duration::from_secs(90));
    rig.stopped_there().await;
    // Two minutes from when it began, and not from when it was taken up.
    let waits = rig.event("step.waiting", |_| true).await;
    assert_eq!(waits.data["until"], begun + 120_000);
}
