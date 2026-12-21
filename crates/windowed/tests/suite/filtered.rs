//! A view's filter (`windowed::window::filter`), case for case with the
//! client (`crates/windowed/tests/cases/filtercases.json`): what each condition shows, as a row
//! in hand is checked and as the database checks it, the days a word comes
//! to, and the day it is where the reader is.

use serde_json::{Value, json};
use windowed::window::Column;
use windowed::window::filter::{self, Condition, Reader};

fn cases() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cases/filtercases.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// What a case says, as text.
fn text(case: &Value, key: &str) -> String {
    case[key].as_str().unwrap_or_default().to_string()
}

#[test]
fn the_table_of_what_a_filter_offers_is_read_and_offers_each_kind_its_conditions() {
    assert_eq!(filter::DEFINED.week_starts, "monday");
    let first = |kind: &str| filter::conditions(kind).first().map(|one| one.is.clone());
    assert_eq!(first("text").as_deref(), Some("contains"));
    assert_eq!(first("number").as_deref(), Some("eq"));
    assert_eq!(first("date").as_deref(), Some("is"));
    assert_eq!(first("choice").as_deref(), Some("any"));
    assert_eq!(first("flag").as_deref(), Some("checked"));
    assert!(filter::conditions("nothing").is_empty(), "a kind the table does not name is not filtered by");
    let today = |said: &str| filter::span(said, "2026-12-01".parse().unwrap());
    for days in &filter::DEFINED.days {
        assert!(today(&days.is).is_some(), "{} comes to days", days.is);
    }
}

#[test]
fn the_day_it_is_is_the_readers_own() {
    for case in cases()["today"].as_array().unwrap() {
        let reader = Reader::new(case["now"].as_i64().unwrap(), Some(&text(case, "zone")), "user:ada");
        assert_eq!(reader.today().to_string(), text(case, "today"), "{}", text(case, "of"));
    }
}

#[test]
fn a_day_said_by_a_word_comes_to_the_days_the_table_says() {
    for case in cases()["span"].as_array().unwrap() {
        let found = filter::span(&text(case, "said"), text(case, "today").parse().unwrap())
            .map(|(first, last)| json!([first.to_string(), last.to_string()]));
        assert_eq!(found.unwrap_or(Value::Null), case["is"], "{}", text(case, "of"));
    }
}

#[test]
fn each_condition_shows_what_its_case_says_in_hand_and_in_the_database() {
    let all = cases();
    let usual = &all["reader"];
    let connection = rusqlite::Connection::open_in_memory().unwrap();
    for case in all["shows"].as_array().unwrap() {
        let of = text(case, "of");
        let kind = text(case, "kind");
        let stamp = case["stamp"].as_bool().unwrap_or(false);
        let name = if stamp { if kind == "time" { "edited" } else { "edited_by" } } else { "cell" };
        let column = if stamp {
            Column::stamp(kernel::stamped::of(name).unwrap())
        } else {
            Column::new(name, &kind, &["ready", "done"])
        };
        let now = case["now"].as_i64().or(usual["now"].as_i64()).unwrap();
        let zone = case["zone"].as_str().or(usual["zone"].as_str());
        let reader = Reader::new(now, zone, usual["me"].as_str().unwrap());
        let condition =
            Condition { field: name.into(), is: text(case, "is"), value: case.get("value").cloned() };
        let test = filter::test(&column, &condition, &reader);
        let cell = case["cell"].clone();
        let shown = test
            .as_ref()
            .is_none_or(|test| filter::passes(&column, test, Some(&cell).filter(|cell| !cell.is_null())));
        assert_eq!(shown, case["shows"].as_bool().unwrap(), "{of}, in hand ({test:?})");
        let Some(test) = test else { continue };
        let sql = filter::sql(&column, &test);
        let data = if stamp { json!({}) } else { json!({ name: cell }) };
        let stamped = if stamp { cell.clone() } else { Value::Null };
        let held = |stamped: &Value| -> rusqlite::types::Value {
            match stamped {
                Value::Number(number) => rusqlite::types::Value::Integer(number.as_i64().unwrap()),
                Value::String(text) => rusqlite::types::Value::Text(text.clone()),
                _ => rusqlite::types::Value::Null,
            }
        };
        let statement =
            format!("SELECT coalesce(({sql}), 0) FROM (SELECT ?1 AS data, ?2 AS edited, ?2 AS edited_by)");
        let said: bool = connection
            .query_row(&statement, rusqlite::params![data.to_string(), held(&stamped)], |row| row.get(0))
            .unwrap_or_else(|err| panic!("{of}: {statement}: {err}"));
        assert_eq!(said, case["shows"].as_bool().unwrap(), "{of}, in the database: {sql}");
    }
}

#[test]
fn a_condition_that_is_none_of_its_columns_is_refused_with_what_it_could_be() {
    let condition =
        |is: &str, value: Value| Condition { field: "due".into(), is: is.into(), value: Some(value) };
    assert!(filter::check(&condition("before", json!("today")), "date").is_ok());
    assert!(filter::check(&condition("before", json!("2026-12-01")), "date").is_ok());
    let wrong = filter::check(&condition("contains", json!("x")), "date").unwrap_err();
    assert!(wrong.contains("on_or_before"), "{wrong}");
    let day = filter::check(&condition("before", json!("someday")), "date").unwrap_err();
    assert!(day.contains("past_week"), "{day}");
    assert!(filter::check(&condition("gt", json!("many")), "number").is_err());
    assert!(filter::check(&condition("checked", Value::Null), "flag").is_ok());
    assert!(filter::check(&condition("any", json!(["x"])), "flag").is_err());
}

#[test]
fn what_a_view_was_held_to_before_reads_as_the_same_conditions() {
    let only = [
        ("labels".to_string(), vec!["ui".to_string(), "ops".to_string()]),
        ("edited".to_string(), vec!["hour".to_string(), "week".to_string()]),
        ("kind".to_string(), Vec::new()),
    ]
    .into();
    let kind = |name: &str| Some(if name == "edited" { "time" } else { "list" }.to_string());
    let read = filter::from_only(&only, kind);
    assert_eq!(
        serde_json::to_value(&read).unwrap(),
        json!([
            { "field": "edited", "is": "since", "value": "week" },
            { "field": "labels", "is": "any", "value": ["ui", "ops"] },
        ])
    );
}

#[test]
fn a_condition_worked_out_at_the_moment_it_is_read_is_told_apart_from_one_that_holds_still() {
    let condition = |field: &str, is: &str, value: Value| Condition {
        field: field.into(),
        is: is.into(),
        value: Some(value),
    };
    // A day said by a word, of a column of days or moments, and how far back from now: each moves as time does.
    for (kind, condition) in [
        ("date", condition("due", "is", json!("today"))),
        ("date", condition("due", "on_or_before", json!("next_week"))),
        ("time", condition("at", "since", json!("week"))),
    ] {
        assert!(filter::moves_with_time(&condition, kind), "{condition:?}");
    }
    // A day written out, words of a column of words, and the reader (who stays who they are) hold still.
    for (kind, condition) in [
        ("date", condition("due", "is", json!("2026-12-25"))),
        ("text", condition("title", "is", json!("today"))),
        ("actor", condition("owner", "any", json!(["me"]))),
        ("number", condition("points", "gt", json!(3))),
    ] {
        assert!(!filter::moves_with_time(&condition, kind), "{condition:?}");
    }
}
