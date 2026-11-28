//! Runs of a behaviour that take turns, stopped anywhere and started
//! again: what one of its handlers makes of an event is worked out when
//! its turn comes, not when the event comes, so that it reads what the
//! run before it left.

use behaviour::{Hears, Shipped, View};
use serde_json::{Value, json};

use super::said;
use crate::anywhere::{Does, Scenario, Seen, anywhere, once, then};
use crate::behaved::{add, gave, meta};

const RIDES: &str = "behaviour:test/rides@1";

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

pub(super) fn behaviours(shipped: &mut Shipped) {
    let mut riding = meta("test/rides", &["test.sleep"], &["done"]);
    let heard = |name: &str, on: &str| Hears { name: Some(name.into()), on: on.into(), ..Hears::default() };
    riding.hears = vec![heard("over", "ride.over"), heard("moved", "card.moved")];
    riding.one_at_a_time = true;
    add(shipped, riding, rides);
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
