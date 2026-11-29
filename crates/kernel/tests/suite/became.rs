//! What a change of a record's fields changed each from and to, as its
//! event carries it and a line of its history says it.

use kernel::became::{Change, Said, carried, clause, day, joined, said, short, singular, word, words};
use kernel::worded::Rule;
use serde_json::{Value, json};

fn one(field: &str, was: &str, now: &str) -> Change {
    Change { field: field.into(), said: Said::One { was: was.into(), now: now.into() } }
}

fn list(field: &str, was: &[&str], now: &[&str]) -> Change {
    let words = |items: &[&str]| items.iter().map(|one| one.to_string()).collect::<Vec<_>>();
    let added = now.iter().filter(|one| !was.contains(one)).map(|one| one.to_string()).collect();
    let taken = was.iter().filter(|one| !now.contains(one)).map(|one| one.to_string()).collect();
    Change {
        field: field.into(),
        said: Said::List { was: words(was), now: words(now), added, taken, names: false },
    }
}

fn named(field: &str, was: &[&str], now: &[&str]) -> Change {
    let mut change = list(field, was, now);
    if let Said::List { names, .. } = &mut change.said {
        *names = true;
    }
    change
}

fn rule(topic: &str, says: &str) -> Rule {
    Rule { topic: topic.into(), says: Some(says.into()) }
}

#[test]
fn a_short_value_is_carried_from_and_to_and_a_long_one_only_said_to_have_changed() {
    let long = "words ".repeat(20);
    let cases: &[(&str, &str, Value, bool)] = &[
        ("priority", "choice", json!("high"), true),
        ("assignee", "actor", Value::Null, true),
        ("count", "number", json!(3), true),
        ("due", "date", json!("2026-11-30"), true),
        ("title", "text", json!("Fix the login"), true),
        ("notes", "text", json!(long), false),
        ("notes", "text", json!("one\ntwo"), false),
        ("body", "text", json!("short"), false),
        ("summary", "document", json!("short"), false),
        ("labels", "list", json!(["ui", "board"]), true),
        ("after", "records", json!(vec!["shop-board-1"; 100]), false),
    ];
    for (name, kind, value, expected) in cases {
        assert_eq!(short(name, kind, value), *expected, "{name} {value}");
    }
    let (high, low, body) = (json!("high"), json!("low"), json!(long));
    let (none, nobody) = (Value::Null, json!("agent:builder"));
    let cells = [
        ("priority", "choice", &low, &high),
        ("notes", "text", &none, &body),
        ("assignee", "actor", &none, &nobody),
    ];
    let (was, now) = carried(cells).expect("something is short");
    assert_eq!(Value::Object(was), json!({ "priority": "low", "assignee": null }));
    assert_eq!(Value::Object(now), json!({ "priority": "high", "assignee": "agent:builder" }));
    assert_eq!(carried([("notes", "text", &none, &body)]), None);
    assert_eq!(carried([("body", "text", &none, &high)]), None);
}

#[test]
fn a_value_is_said_as_the_client_writes_it() {
    let cases: &[(&str, Value, Option<&str>, &str)] = &[
        ("actor", Value::Null, None, "nobody"),
        ("text", json!(""), None, "nothing"),
        ("choice", Value::Null, Some("normal"), "nothing (normal)"),
        ("date", json!("2026-11-30"), None, "30 Nov 2026"),
        ("date", json!("2026-02-03T10:00"), None, "3 Feb 2026"),
        ("date", json!("someday"), None, "someday"),
        ("flag", json!(true), None, "yes"),
        ("number", json!(2.5), None, "2.5"),
    ];
    for (kind, value, unsaid, expected) in cases {
        assert_eq!(word(kind, value, *unsaid), *expected, "{kind} {value}");
    }
    assert_eq!(day("2026-13-01"), "2026-13-01");
    assert_eq!(joined(&["a".into(), "b".into(), "c".into()]), "a, b and c");
    for (plural, expected) in
        [("labels", "label"), ("fixes", "fix"), ("after", "after"), ("status", "status")]
    {
        assert_eq!(singular(plural), expected);
    }
}

#[test]
fn each_change_is_said_from_and_to_and_a_list_by_what_came_and_went() {
    let topic = "record.updated";
    let cases: &[(Change, &str)] = &[
        (one("assignee", "nobody", "builder"), "changed its assignee from nobody to builder"),
        (one("part_of", "nothing", "Checkout"), "changed its part of from nothing to Checkout"),
        (Change { field: "body".into(), said: Said::Long }, "changed its body"),
        (list("labels", &["board"], &["board", "ui"]), "added the label ui"),
        (list("labels", &["board"], &[]), "took away the label board"),
        (list("labels", &["a"], &["b", "c"]), "added the labels b and c and took away the label a"),
        (list("labels", &["a", "b"], &["b", "a"]), "changed the order of its labels"),
        // Records it names, by their titles, which are no words of its own.
        (named("after", &[], &["Write the README"]), "added Write the README to its after"),
        (named("fixes", &["A", "B"], &["B"]), "took A out of its fixes"),
    ];
    for (change, expected) in cases {
        assert_eq!(clause(&[], topic, change), *expected);
    }
    let both = [one("priority", "low", "high"), list("labels", &[], &["ui"])];
    assert_eq!(said(&[], topic, &both), "changed its priority from low to high and added the label ui");
}

#[test]
fn a_table_says_a_fields_change_in_its_own_words_where_it_declares_them() {
    let topic = "board.item.updated";
    let rules = [
        rule("board.item.updated.after.added", "now waits on {added}"),
        rule("board.item.updated.after.taken", "no longer waits on {taken}"),
        rule("board.item.updated.due", "changed its due date from {was} to {now}"),
    ];
    let cases: &[(Change, &str)] = &[
        (list("after", &[], &["Write the README"]), "now waits on Write the README"),
        (list("after", &["A", "B"], &["C"]), "now waits on C and no longer waits on A and B"),
        (one("due", "nothing", "30 Nov 2026"), "changed its due date from nothing to 30 Nov 2026"),
        (one("priority", "low", "high"), "changed its priority from low to high"),
    ];
    for (change, expected) in cases {
        assert_eq!(clause(&rules, topic, change), *expected);
    }
}

#[test]
fn a_sentence_may_say_what_was_and_is_now_of_each_field() {
    let changes = [one("priority", "low", "high"), list("labels", &[], &["ui"])];
    let words = Value::Object(words(&[], "record.updated", &changes));
    assert_eq!(words["was"], json!("low, nothing"));
    assert_eq!(words["now"], json!("high, ui"));
    assert_eq!(words["was.priority"], json!("low"));
    assert_eq!(words["now.labels"], json!("ui"));
    assert_eq!(words["changes"], json!("changed its priority from low to high and added the label ui"));
    let long = [Change { field: "body".into(), said: Said::Long }];
    let words = Value::Object(kernel::became::words(&[], "record.updated", &long));
    assert_eq!(words.get("was"), None);
}
