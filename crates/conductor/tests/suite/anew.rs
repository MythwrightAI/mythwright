//! What keeps nothing as it goes, begun again by the kept step that asked
//! for it where the conductor stopped in the middle of it, says once what
//! it says (card mythwright-63): the run begun again is another run of
//! another instance under the same name, and finds what the run before it
//! said by being the same asking (`conductor::anew`), all the way down
//! what it calls or starts that keeps nothing too. And another asking of the same
//! kept text, by the same handler for the same thing, says it again: it
//! is another run of the handler.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::anywhere::{Does, Place, Scenario, anywhere, then};

const ASKS: &str = r#"blueprint: asks
description: Each time a thing is due, something that keeps nothing is asked for it, and what it gives is said.
on:
  due:
    event: thing.due
    outside: true
    turn: "${ event.data.item }"
    steps:
      tells: { call: tells, as: "tells-${ event.data.item }" }
      came: { do: emit, with: { topic: thing.came, item: "${ event.data.item }", v: "${ steps.tells.out.v }" } }
"#;

const TELLS: &str = r#"blueprint: tells
description: It keeps nothing as it goes, says what it did, and asks for one more that does the same.
durable: false
steps:
  said: { do: emit, with: { topic: thing.told, v: 1 } }
  beside: { needs: [said], spawn: tells-beside }
  nap: { needs: [said], do: test.sleep, with: { for: 1m } }
  under: { needs: [nap], call: tells-under }
  after: { needs: [under], do: emit, with: { topic: thing.told_after, v: "${ steps.under.out.v }" } }
outputs:
  v: ${ steps.under.out.v }
"#;

const UNDER: &str = r#"blueprint: tells-under
description: It keeps nothing either, and says what it did.
durable: false
steps:
  said: { do: emit, with: { topic: thing.told_under, v: 2 } }
  nap: { needs: [said], do: test.sleep, with: { for: 1m } }
outputs:
  v: 2
"#;

/// What is held of a play: what the texts said, each thing as often as
/// with nothing in its way; what became of each instance; and what each
/// asking of the kept handler gave. What keeps nothing is begun again by
/// design, the one under the other too where that one had ended already,
/// so how often each of those was started, ended and run is not held
/// (`judged::kept_nothing` holds it of one that keeps nothing alone).
fn said_once(_: &Place, usual: &Value, came: &Value, _: &BTreeMap<String, usize>) -> Vec<String> {
    let mut differs = Vec::new();
    let things = |of: &Value| -> BTreeMap<String, Value> {
        let said = of["said"].as_object().cloned().unwrap_or_default();
        said.into_iter().filter(|(topic, _)| topic.starts_with("thing.")).collect()
    };
    if things(came) != things(usual) {
        differs.push(format!("it said {:?}, and {:?} with nothing in its way", things(came), things(usual)));
    }
    for (part, meant) in [
        (&came["instances"], &usual["instances"]),
        (&came["runs"]["asks[asks]"], &usual["runs"]["asks[asks]"]),
    ] {
        if part != meant {
            differs.push(format!("it came to {part}, and {meant} with nothing in its way"));
        }
    }
    differs
}

const BESIDE: &str = r#"blueprint: tells-beside
description: It keeps nothing either, is started and not waited for, and says what it did.
durable: false
steps:
  nap: { do: test.sleep, with: { for: 1m } }
  said: { needs: [nap], do: emit, with: { topic: thing.told_beside, v: 3 } }
"#;

#[tokio::test]
async fn what_keeps_nothing_and_is_begun_again_where_the_conductor_stopped_says_what_it_says_once() {
    let due = |act: u64| then(Does::Say("thing.due", json!({ "act": act, "item": "a" })));
    let asks = Scenario::of("asks", ASKS)
        .with(&[TELLS, UNDER, BESIDE])
        .and(due(1))
        .and(due(2))
        .over("8m", "1m")
        .judged(said_once);
    let found = anywhere(asks).await;
    // Asked twice for the same thing, it said each thing twice: once for
    // each asking, wherever the conductor was stopped.
    for topic in ["thing.told", "thing.told_under", "thing.told_beside", "thing.told_after", "thing.came"] {
        assert_eq!(found.usual["said"][topic], json!(2), "{topic}: {}", found.usual);
    }
    found.held();
}
