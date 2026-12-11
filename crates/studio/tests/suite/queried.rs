//! A view's filter written as a line in the syntax of issue trackers' search, as plain values (`typed::queried`):
//! each qualifier the condition a view keeps, its words what is searched for, what cannot be read said back (card
//! 36).

use serde_json::{Value, json};
use typed::Field;
use typed::queried::{Table, read};

fn fields() -> Vec<Field> {
    let one = |name: &str, kind: &str, of: &[&str]| {
        Field::plain(name.into(), kind.into(), of.iter().map(|one| one.to_string()).collect())
    };
    vec![
        one("title", "text", &[]),
        one("status", "choice", &["backlog", "doing", "done"]),
        one("labels", "list", &[]),
        one("assignee", "actor", &[]),
        one("kind", "record", &["kinds"]),
        one("closed_as", "choice", &["completed", "not-planned", "duplicate"]),
        one("points", "number", &[]),
        one("due", "date", &[]),
    ]
}

/// What `line` is read as, each condition as a view keeps it, with its words and what was not read.
fn said(line: &str) -> (Value, String, Vec<String>) {
    let fields = fields();
    let named = |field: &Field, word: &str| {
        (field.name == "kind" && word.eq_ignore_ascii_case("bug")).then(|| "shop-kinds-3".to_string())
    };
    let read = read(line, &Table { fields: &fields, done: Some("done"), named: &named });
    let unread = read.unread.iter().map(|(said, _)| said.clone()).collect();
    (json!(read.filter), read.find, unread)
}

#[test]
fn each_qualifier_is_the_condition_a_view_keeps_for_it() {
    let cases: [(&str, Value); 13] = [
        ("is:open", json!([{ "field": "status", "is": "none", "value": ["done"] }])),
        ("is:closed", json!([{ "field": "status", "is": "any", "value": ["done"] }])),
        ("-is:open", json!([{ "field": "status", "is": "any", "value": ["done"] }])),
        ("label:bug,ui", json!([{ "field": "labels", "is": "any", "value": ["bug", "ui"] }])),
        ("-label:ops", json!([{ "field": "labels", "is": "none", "value": ["ops"] }])),
        ("label:\"good first\"", json!([{ "field": "labels", "is": "any", "value": ["good first"] }])),
        ("assignee:@me", json!([{ "field": "assignee", "is": "any", "value": ["me"] }])),
        ("no:assignee", json!([{ "field": "assignee", "is": "empty" }])),
        ("has:due", json!([{ "field": "due", "is": "filled" }])),
        ("type:Bug", json!([{ "field": "kind", "is": "any", "value": ["shop-kinds-3"] }])),
        ("reason:\"not planned\"", json!([{ "field": "closed_as", "is": "any", "value": ["not-planned"] }])),
        ("points:>=3", json!([{ "field": "points", "is": "ge", "value": 3.0 }])),
        ("due:<2026-12-31", json!([{ "field": "due", "is": "before", "value": "2026-12-31" }])),
    ];
    for (line, filter) in cases {
        let (read, find, unread) = said(line);
        assert_eq!((&read, find.as_str(), unread.len()), (&filter, "", 0), "{line}");
    }
}

#[test]
fn words_are_searched_for_and_what_cannot_be_read_is_said_back_and_holds_nothing() {
    let (filter, find, unread) = said("a cart is:open \"the bell\"");
    assert_eq!((filter.as_array().map(Vec::len), find.as_str()), (Some(1), "a cart the bell"));
    assert!(unread.is_empty());
    let (filter, find, unread) = said("flavour:mint kind:epic status:shipped is:blocked label: cart");
    assert_eq!((filter, find.as_str()), (json!([]), "cart"));
    assert_eq!(unread, ["flavour:mint", "kind:epic", "status:shipped", "is:blocked", "label:"]);
    // A table that is no board has nothing open or closed.
    let fields = fields();
    let read = read("is:open", &Table { fields: &fields, done: None, named: &|_, _| None });
    assert_eq!(read.unread.len(), 1);
}
