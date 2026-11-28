//! What the runner fills in itself: a handler's address and a time of day
//! worked out from what it is handed.

use runs::address::{self, Address};
use runs::holes;
use serde_json::{Value, json};

#[test]
fn being_addressed_is_the_test_that_equality_in_when_would_be() {
    let values = [
        json!(null),
        json!(true),
        json!(false),
        json!(0),
        json!(-0.0),
        json!(1),
        json!(1.0),
        json!(1.5),
        json!("1"),
        json!("card-12"),
        json!(""),
        json!([1, "a"]),
        json!([1.0, "a"]),
        json!({ "a": 1, "b": [true] }),
        json!({ "b": [true], "a": 1 }),
        json!({ "a": 1.0, "b": [true] }),
    ];
    let equal = holes::parse("wanted == found").unwrap();
    for wanted in &values {
        let scope = json!({ "params": { "item": wanted } }).as_object().cloned().unwrap();
        let asked = json!({ "id": "${params.item}" }).as_object().cloned().unwrap();
        let address = Address::of(&asked, &scope).unwrap();
        for found in &values {
            let in_when =
                equal.eval(json!({ "wanted": wanted, "found": found }).as_object().unwrap()).unwrap();
            assert_eq!(
                json!(address.carried_by(&json!({ "id": found }))),
                in_when,
                "asked for {wanted}, the event has {found}"
            );
            assert_eq!(json!(address::key(wanted) == address::key(found)), in_when, "{wanted} and {found}");
        }
        assert!(!address.carried_by(&json!({ "other": wanted })), "a field the event does not have");
        assert!(!address.carried_by(wanted), "an event whose data is not a mapping");
    }
}

#[test]
fn an_address_is_found_by_one_field_and_holds_only_if_every_field_does() {
    let scope = json!({ "params": { "item": "shop-12" } }).as_object().cloned().unwrap();
    let asked = json!({ "id": "${params.item}", "to": "done" }).as_object().cloned().unwrap();
    let address = Address::of(&asked, &scope).unwrap();

    let (field, value) = address.first().unwrap();
    assert_eq!(value, address::key(&json!({ "id": "shop-12", "to": "done" })[field]));
    assert!(address.carried_by(&json!({ "id": "shop-12", "to": "done", "from": "review" })));
    assert!(!address.carried_by(&json!({ "id": "shop-12", "to": "doing" })));
    assert!(!address.carried_by(&json!({ "to": "done" })));

    let nothing = Address::of(&serde_json::Map::new(), &scope).unwrap();
    assert_eq!(nothing.first(), None);
    assert!(nothing.carried_by(&json!({ "anything": 1 })), "with no `where`, everything on the topic");

    let broken = json!({ "id": "${ params.item == }" }).as_object().cloned().unwrap();
    assert!(Address::of(&broken, &scope).unwrap_err().contains("is to be here"));
}

#[test]
fn what_a_handler_says_with_holes_is_read_once_they_are_filled_and_refused_where_it_is_no_time() {
    use runs::holes::at_filled as filled;
    let scope = serde_json::json!({ "params": { "at": "thu 12:00 UTC", "n": 3 } });
    let scope = scope.as_object().unwrap();
    let (text, at) = filled("${params.at}", scope).unwrap();
    assert_eq!((text.as_str(), at.said().as_str()), ("thu 12:00 UTC", "on Thursday at 12:00 in UTC"));
    assert!(filled("${params.n}", scope).unwrap_err().contains("not text"));
    assert!(filled("${params.gone}", scope).is_err());
}
