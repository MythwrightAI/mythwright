//! Handlers that hear one event under one key take it in the order they
//! are written, stopped anywhere and started again: the first of them
//! may have run, or be under way, or be written and waiting behind
//! another, when the conductor stops before the next has written its run.

use serde_json::json;

use crate::anywhere::{Does, Scenario, anywhere, then};

// The first hears by a pattern, which is handed what it hears after those
// that name the topic are: left to chance, it came last.
const WRITTEN: &str = r#"blueprint: written
description: Three handlers that hear one event under one key, each writing what it is after what the one before it wrote.
state: { order: "" }
on:
  first:
    event: row.*
    outside: true
    turn: "${ event.data.row }"
    steps:
      slow: { do: test.sleep, with: { for: 1m } }
      mark: { do: set, with: { order: "${ state.order }1" } }
  second:
    event: row.moved
    outside: true
    turn: "${ event.data.row }"
    do: set
    with: { order: "${ state.order }2" }
  third:
    event: row.moved
    outside: true
    turn: "${ event.data.row }"
    do: set
    with: { order: "${ state.order }3" }
"#;

#[tokio::test]
async fn handlers_that_hear_one_event_under_one_key_take_it_in_the_order_they_are_written_wherever_the_conductor_is_stopped()
 {
    let moved = |act: u64| then(Does::Say("row.moved", json!({ "act": act, "row": "a" })));
    let playing = Scenario::of("written", WRITTEN).and(moved(1)).and(moved(2)).over("5m", "1m");
    let found = anywhere(playing).await;
    assert_eq!(
        found.usual["instances"]["written[written]"]["state"],
        json!({ "order": "123123" }),
        "{}",
        found.usual
    );
    found.held();
}
