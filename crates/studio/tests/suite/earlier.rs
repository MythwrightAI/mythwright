//! Which of a record's earlier words a change keeps, and what a field said
//! before and after a change, as plain values (`typed::earlier`).

use serde_json::{Map, Value, json};
use typed::earlier::{at, changed, kept, then, words};
use typed::fields::Field;

fn fields() -> Vec<Field> {
    serde_json::from_value(json!([
        { "name": "title", "kind": "text" },
        { "name": "body", "kind": "text" },
        { "name": "doc", "kind": "document" },
        { "name": "asker", "kind": "text", "quiet": true },
        { "name": "status", "kind": "choice", "of": ["open", "shut"] },
        { "name": "size", "kind": "number" },
    ]))
    .unwrap()
}

fn record(value: Value) -> Map<String, Value> {
    value.as_object().unwrap().clone()
}

#[test]
fn a_change_keeps_what_each_changed_field_of_words_held_before_and_nothing_else() {
    let before = record(
        json!({ "title": "Bread", "body": "Rye.", "doc": "# One", "asker": "Ada", "status": "open", "size": 1 }),
    );
    let after = record(
        json!({ "title": "Loaves", "body": "Rye.", "doc": "# Two", "asker": "Nell", "status": "shut", "size": 2 }),
    );
    let all = ["title", "body", "doc", "asker", "status", "size", "gone"];
    assert_eq!(
        kept(&fields(), &all, Some(&before), &after),
        [("title".to_string(), "Bread".to_string()), ("doc".to_string(), "# One".to_string())],
        "a field kept for itself, one that is not words, one unchanged and one the table has not are passed by"
    );
    // A record made had nothing before; a field that had nothing held the empty text.
    assert!(kept(&fields(), &all, None, &after).is_empty());
    assert_eq!(
        kept(&fields(), &["body"], Some(&record(json!({}))), &after),
        [("body".into(), String::new())]
    );
    assert_eq!(
        (words(None), words(Some(&json!(null))), words(Some(&json!(3)))),
        (String::new(), String::new(), "3".into())
    );
}

#[test]
fn what_a_field_said_after_a_change_is_what_the_next_change_kept_or_what_it_says_now() {
    let kept = [(30, "second".to_string()), (10, "first".to_string()), (20, String::new())];
    assert_eq!(then(&kept, 10, "now"), Some(("first".into(), String::new())));
    assert_eq!(then(&kept, 20, "now"), Some((String::new(), "second".into())));
    assert_eq!(then(&kept, 30, "now"), Some(("second".into(), "now".into())));
    assert_eq!(then(&kept, 15, "now"), None, "nothing was kept there");
}

#[test]
fn at_a_line_each_field_kept_there_is_said_before_and_after_by_its_name() {
    let kept = [
        ("title".to_string(), 7, "Bread".to_string()),
        ("body".to_string(), 7, "Rye.".to_string()),
        ("body".to_string(), 9, "Spelt.".to_string()),
    ];
    let now = record(json!({ "title": "Loaves", "body": "Wheat." }));
    assert_eq!(
        at(&kept, 7, &now),
        [
            json!({ "field": "body", "was": "Rye.", "now": "Spelt." }),
            json!({ "field": "title", "was": "Bread", "now": "Loaves" })
        ]
    );
    assert_eq!(at(&kept, 9, &now), [json!({ "field": "body", "was": "Spelt.", "now": "Wheat." })]);
    assert!(at(&kept, 8, &now).is_empty());
    assert_eq!(changed(&json!({ "changed": ["body", 3, "title"] })), ["body", "title"]);
    assert!(changed(&json!({})).is_empty());
}
