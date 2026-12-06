//! What the runner fills in itself, as a table of cases: a value with
//! holes, and a condition, worked out against what is handed.

use runs::holes::{Cond, has_holes, holes, parse, render};
use serde_json::{Map, Value, json};

fn scope() -> Map<String, Value> {
    json!({
        "params": { "project": "shop", "n": 3, "none": null, "items": ["a", "b"] },
        "event": { "topic": "card.moved", "data": { "card": "shop-1", "to": "review", "train": "t-1" } },
        "instance": { "id": "in_1", "project": "shop" },
        "item": { "said": { "with": { "title": "Hello" } } },
        "run": { "error": null },
    })
    .as_object()
    .cloned()
    .unwrap()
}

#[test]
fn a_condition_comes_to_what_its_words_say_of_what_is_handed() {
    let cases: &[(&str, bool)] = &[
        ("event.data.card == 'shop-1'", true),
        ("event.data.card == \"shop-2\"", false),
        ("event.data.to != 'done'", true),
        ("event.data.card == 'shop-1' && event.data.to == 'review'", true),
        ("event.data.card == 'shop-1' && (event.topic == 'card.routed' || event.data.train == 't-1')", true),
        ("event.data.card == 'shop-1' && event.topic != 'card.moved'", false),
        ("event.data.to == instance.id", false),
        ("instance.project == params.project", true),
        ("!params.none", true),
        ("!(params.n == 3)", false),
        ("params.n > 2 && params.n < 4 && params.n >= 3 && params.n <= 3", true),
        ("params.n == 3.0", true),
        ("'a' in params.items", true),
        ("'c' in params.items", false),
        ("item[\"said\"]", true),
        ("item[\"gone\"]", false),
        ("params.items[1] == 'b'", true),
        ("params.items[-1] == 'b'", true),
        ("params.missing.deeper == null", true),
        ("true", true),
        ("false", false),
        ("${ event.data.card == 'shop-1' }", true),
    ];
    for (written, holds) in cases {
        let cond = Cond::parse(written).unwrap_or_else(|why| panic!("{written}: {why}"));
        assert_eq!(cond.test(&scope()).unwrap(), *holds, "{written}");
    }
}

#[test]
fn what_cannot_be_read_is_refused_with_a_sentence() {
    for written in ["event.data.card ==", "(event.data.card", "'open", "params.", "a b", "params.items[0"] {
        let refused = Cond::parse(written).unwrap_err();
        assert!(refused.message.contains(written.trim()), "{written}: {refused}");
    }
    let ordered = Cond::parse("params.project > 2").unwrap();
    assert!(ordered.test(&scope()).unwrap_err().contains("cannot apply this operator"));
}

#[test]
fn a_text_that_is_one_hole_is_what_the_hole_comes_to_and_words_around_holes_are_text() {
    let cases: &[(Value, Value)] = &[
        (json!("${params.n}"), json!(3)),
        (json!("${ params.items }"), json!(["a", "b"])),
        (json!("${event.data.card}"), json!("shop-1")),
        (json!("card ${event.data.card} to ${event.data.to}"), json!("card shop-1 to review")),
        (json!("${ run.error ?? 'its round failed' }"), json!("its round failed")),
        (json!("${ instance.project ?? '' }"), json!("shop")),
        (json!("${params.none}"), Value::Null),
        (json!("[${params.none}]"), json!("[]")),
        (json!("$${params.n} is written so"), json!("${params.n} is written so")),
        (json!("${item[\"said\"].with}"), json!({ "title": "Hello" })),
        (json!("no holes"), json!("no holes")),
        (
            json!({ "a": ["${params.n}", { "b": "${instance.id}" }], "c": 1 }),
            json!({ "a": [3, { "b": "in_1" }], "c": 1 }),
        ),
    ];
    for (written, comes) in cases {
        assert_eq!(&render(written, &scope()).unwrap(), comes, "{written}");
    }
    assert!(render(&json!("${params.n"), &scope()).unwrap_err().contains("never closed"));
}

#[test]
fn the_holes_of_a_text_are_listed_as_written_in_order() {
    let found = holes("Card ${item}: ${ title }. $${not} ${changed}").unwrap();
    let written: Vec<&str> = found.iter().map(|(written, _)| written.as_str()).collect();
    assert_eq!(written, ["item", " title ", "changed"]);
    assert!(has_holes("a ${b}") && has_holes("$${b}") && !has_holes("a {b}"));
    assert_eq!(parse("a.b").unwrap(), parse(" a.b ").unwrap());
}

#[test]
fn what_a_process_hears_is_filled_from_its_params_as_the_runner_fills_it() {
    let hears = json!([
        { "name": "heard", "on": "${params.topic}", "outside": true },
        { "name": "daily", "at": "${params.at}", "where": { "table": "${params.table}" } },
        { "name": "plain", "on": "card.moved", "where": { "to": "review" } },
        { "name": "unsaid", "on": "${params.missing}" },
        { "name": "broken", "on": "${params.topic" },
    ]);
    let params = json!({ "topic": "build.ran", "at": "06:30", "table": "build-times" });
    let filled = runs::holes::hears_filled(&hears, &params);
    assert_eq!(filled[0], json!({ "name": "heard", "on": "build.ran", "outside": true }));
    assert_eq!(filled[1], json!({ "name": "daily", "at": "06:30", "where": { "table": "build-times" } }));
    assert_eq!(filled[2], hears[2], "what names no setting is as it is written");
    assert_eq!(filled[3]["on"], "${params.missing}", "what cannot be filled keeps what is written");
    assert_eq!(filled[3]["unfilled"], "its `on` names a setting this process is not given");
    assert_eq!(filled[4]["on"], "${params.topic");
    assert!(filled[4]["unfilled"].as_str().is_some_and(|said| !said.is_empty()), "{}", filled[4]);
    assert_eq!(
        runs::holes::hears_filled(&json!(null), &params),
        json!(null),
        "a behaviour that hears nothing"
    );
}
