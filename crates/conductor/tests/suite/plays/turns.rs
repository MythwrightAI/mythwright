//! Runs of a behaviour that take turns, stopped anywhere and started
//! again: what one of its handlers makes of an event is worked out when
//! its turn comes, not when the event comes, so that it reads what the
//! run before it left; and what a run that takes its turn by a key keeps
//! as its instance is carried over to another text is kept.

use behaviour::{Hears, Shipped, View};
use serde_json::{Value, json};

use super::said;
use crate::anywhere::{Does, Scenario, Seen, anywhere, once, then};
use crate::behaved::{add, gave, meta};

const RIDES: &str = "behaviour:test/rides@1";
const KEYED: &str = "behaviour:test/carried-by@1";
const KEYED_ON: &str = "behaviour:test/carried-by@2";

/// Takes turns. Rides from its start; as a ride is over it sleeps a
/// minute and then rides no more; and a card moved while it rides is
/// passed by at once, while one moved when it does not says it left.
fn rides(view: &View) -> Value {
    let riding = view.kept.get("riding") == Some(&json!(true));
    match view.by.as_str() {
        "" => match gave(view, "rides") {
            Some(_) => json!({ "end": "done" }),
            None => json!({ "do": [{ "key": "rides", "do": "set", "with": { "riding": true } }] }),
        },
        "over" => match (gave(view, "held"), gave(view, "off")) {
            (_, Some(_)) => json!({ "end": "done" }),
            _ if !riding && gave(view, "held").is_none() => json!({ "end": "done" }),
            (None, _) => json!({ "do": [{ "key": "held", "do": "test.sleep", "with": { "for": "1m" } }] }),
            (Some(_), None) => json!({ "do": [{ "key": "off", "do": "set", "with": { "riding": false } }] }),
        },
        _ => match (riding, gave(view, "left")) {
            (_, Some(_)) => json!({ "end": "done" }),
            (true, None) => json!({ "end": "done" }),
            (false, None) => json!({ "do": [
                { "key": "left", "do": "emit", "with": { "topic": "card.left", "card": view.heard["data"]["card"] } },
            ] }),
        },
    }
}

/// Stands. For each `slow.said` it sleeps a minute, one run at a time;
/// and for each `ping.said`, in the turn of the word it hears, it sleeps a
/// minute and then keeps the word.
fn keyed(view: &View) -> Value {
    if view.heard.is_null() {
        return json!({ "end": "done" });
    }
    let word = view.heard["data"]["word"].clone();
    match (view.by.as_str(), gave(view, "held"), gave(view, "kept")) {
        (_, None, _) => json!({ "do": [{ "key": "held", "do": "test.sleep", "with": { "for": "1m" } }] }),
        ("heard", Some(_), None) => {
            json!({ "do": [{ "key": "kept", "do": "set", "with": { "last": word } }] })
        }
        _ => json!({ "end": "done" }),
    }
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    let mut riding = meta("test/rides", &["test.sleep"], &["done"]);
    let heard = |name: &str, on: &str| Hears { name: Some(name.into()), on: on.into(), ..Hears::default() };
    riding.hears = vec![heard("over", "ride.over"), heard("moved", "card.moved")];
    riding.one_at_a_time = true;
    add(shipped, riding, rides);
    let mut keying = meta("test/carried-by", &["test.sleep"], &["done"]);
    let by_word = Hears { turn: Some("${event.data.word}".into()), ..heard("heard", "ping.said") };
    keying.hears = vec![heard("slow", "slow.said"), by_word];
    (keying.one_at_a_time, keying.carried) = (true, true);
    keying.keeps = json!({ "last": "none" }).as_object().cloned().unwrap_or_default();
    add(shipped, keying.clone(), keyed);
    keying.version = "2".into();
    add(shipped, keying, keyed);
}

#[tokio::test]
async fn an_event_heard_while_the_run_before_it_has_the_turn_is_judged_when_its_own_turn_comes_wherever_the_conductor_is_stopped()
 {
    let riding = Scenario::of("rides", RIDES)
        .and(then(Does::Say("ride.over", json!({ "act": 1 }))))
        .and(once(
            |seen: &Seen| seen.of_step("step.started", "held") > 0,
            Does::Say("card.moved", json!({ "act": 2, "card": "c-1" })),
        ))
        .over("3m", "1m");
    let found = anywhere(riding).await;
    let state = &found.usual["instances"]["test/rides@1[test/rides]"]["state"];
    assert_eq!(state, &json!({ "riding": false }), "{}", found.usual);
    assert_eq!(said(&found, "card.left"), 1, "the card was moved once the ride was over: {}", found.usual);
    found.held();
}

#[tokio::test]
async fn what_a_run_that_takes_its_turn_by_a_key_keeps_beside_its_instance_being_carried_over_is_kept_wherever_the_conductor_is_stopped()
 {
    // The carrying waits for the slow run, which has the instance's turn,
    // and goes on as it ends; the run of the word goes on beside it, and
    // keeps the word as the carrying takes what the instance keeps.
    let carrying = Scenario::of("carried-by", KEYED)
        .and(then(Does::Say("slow.said", json!({ "act": 1 }))))
        .and(then(Does::Say("ping.said", json!({ "act": 2, "word": "first" }))))
        .and(once(|seen: &Seen| seen.of_step("step.started", "held") > 1, Does::Apply(KEYED_ON, json!({}))))
        .over("3m", "1m");
    let found = anywhere(carrying).await;
    let runs = &found.usual["runs"]["test/carried-by@2[test/carried-by]"];
    let ended = |flow: &str| runs[flow][0]["status"].clone();
    let all = (ended("on.slow"), ended("on.heard"), ended("on_update"));
    assert_eq!(all, (json!("ok"), json!("ok"), json!("ok")), "{}", found.usual);
    let state = &found.usual["instances"]["test/carried-by@2[test/carried-by]"]["state"];
    assert_eq!(state, &json!({ "last": "first" }), "what the run of the word kept is kept: {}", found.usual);
    found.held();
}
