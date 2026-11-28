//! What can happen: each event as it is described, and what is wrong with
//! one emitted otherwise.

use behaviour::events;
use behaviour::{EventList, EventSpec, ValueType};
use serde_json::json;

fn moved() -> EventList {
    EventList::new(vec![
        EventSpec::new("board.item.moved", "A card was moved.")
            .field("id", ValueType::String, "the card")
            .field("to", ValueType::String, "where to")
            .maybe("note", ValueType::String, "what was said"),
        EventSpec::new("instance.state", "State changed.").open(),
    ])
}

#[test]
fn an_event_emitted_as_it_is_described_has_nothing_wrong_with_it() {
    let list = moved();
    assert_eq!(list.fault("board.item.moved", &json!({ "id": "c-1", "to": "done" })), None);
    assert_eq!(list.fault("board.item.moved", &json!({ "id": "c-1", "to": "done", "note": "ok" })), None);
    // A field that is there some of the time may be nothing.
    assert_eq!(list.fault("board.item.moved", &json!({ "id": "c-1", "to": "done", "note": null })), None);
    // One that carries names of its emitter's own is held to nothing more.
    assert_eq!(list.fault("instance.state", &json!({ "rounds": 3 })), None);
    // And what a blueprint says is not this program's to describe.
    assert_eq!(list.fault("shop.restocked", &json!({ "anything": 1 })), None);
}
#[test]
fn what_is_wrong_with_an_event_emitted_otherwise_is_said() {
    let list = moved();
    let fault = |topic: &str, data| list.fault(topic, &data).unwrap();
    assert!(
        fault("board.item.shuffled", json!({}))
            .starts_with("the event `board.item.shuffled` was emitted and is not described")
    );
    assert_eq!(
        fault("board.item.moved", json!({ "id": "c-1", "to": "done", "by": "ada" })),
        "the event `board.item.moved` was emitted with `by`, which its description does not list"
    );
    assert_eq!(
        fault("board.item.moved", json!({ "id": "c-1" })),
        "the event `board.item.moved` was emitted without `to`, which its description says is always there"
    );
    assert_eq!(
        fault("board.item.moved", json!({ "id": "c-1", "to": null })),
        "the event `board.item.moved` was emitted without `to`, which its description says is always there"
    );
    assert_eq!(
        fault("board.item.moved", json!({ "id": 7, "to": "done" })),
        "the event `board.item.moved` was emitted with `id` as 7, and its description says string"
    );
}
#[test]
fn a_group_of_topics_takes_one_word_for_a_star_and_any_number_for_two() {
    assert!(events::matches("board.item.moved", "board.item.moved"));
    assert!(events::matches("board.item.*", "board.item.moved"));
    assert!(!events::matches("board.*", "board.item.moved"));
    assert!(events::matches("board.**", "board.item.moved"));
    assert!(events::matches("**", "board.item.moved"));
    assert!(!events::matches("board.item.*", "board.columns"));
}
