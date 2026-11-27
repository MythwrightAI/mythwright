//! Handlers under one key take two events in the order they were said,
//! stopped anywhere and started again: the first may have run, or be
//! under way, or be written and waiting its turn, or not have come to its
//! event yet, when the conductor stops before the second has written its
//! run.

use serde_json::json;

use crate::anywhere::{Does, Scenario, anywhere, then};

// The first passes over what was said before its event, and so comes to it
// after the second has come to the one said after it: left to chance, it
// went second.
const SAID: &str = r#"blueprint: said
description: Two handlers under one key, each hearing an event of its own and writing what it is after what the other wrote.
state: { order: "" }
on:
  say:
    event: row.went
    outside: true
    steps:
      other: { do: emit, with: { topic: asked.other, row: b } }
      again: { needs: [other], do: emit, with: { topic: asked.other, row: b } }
      asked: { needs: [again], do: emit, with: { topic: asked.row, row: "${ event.data.row }" } }
      taken: { needs: [asked], do: emit, with: { topic: taken.row, row: "${ event.data.row }" } }
  first:
    event: asked.*
    when: ${ event.topic == "asked.row" }
    turn: "${ event.data.row }"
    steps:
      slow: { do: test.sleep, with: { for: 1m } }
      mark: { do: set, with: { order: "${ state.order }1" } }
  second:
    event: taken.row
    turn: "${ event.data.row }"
    do: set
    with: { order: "${ state.order }2" }
"#;

#[tokio::test]
async fn handlers_under_one_key_take_two_events_in_the_order_they_were_said_wherever_the_conductor_is_stopped()
 {
    let went = |act: u64| then(Does::Say("row.went", json!({ "act": act, "row": "a" })));
    let playing = Scenario::of("said", SAID).and(went(1)).and(went(2)).over("5m", "1m");
    let found = anywhere(playing).await;
    assert_eq!(
        found.usual["instances"]["said[said]"]["state"],
        json!({ "order": "1212" }),
        "{}",
        found.usual
    );
    found.held();
}
