//! What is kept of what a step was handed once it has ended
//! (`runs::received`, card 904): a table of cases, each a decision and
//! how many bytes are kept, and what its row keeps.

use behaviour::Decision;
use runs::received::{cut_text, kept, says_received, was_cut};
use serde_json::{Value, json};

fn size(value: &Value) -> usize {
    serde_json::to_string(&json!({ "with": value["with"], "each": value.get("each") })).unwrap().len()
}

#[test]
fn what_a_step_was_handed_is_kept_whole_where_it_fits() {
    let decided = json!({
        "key": "row", "do": "record.add", "timeout": "2m", "env": { "TOKEN": { "secret": "t" } },
        "with": { "collection": "build-times", "fields": { "title": "build cli", "seconds": 201 } },
        "on_fail": [{ "do": "inbox.tell", "with": { "says": "x" } }], "labels": { "a": 1 },
    });
    let row = kept(&decided, 16 * 1024);
    assert_eq!(
        row,
        json!({
            "key": "row", "do": "record.add", "timeout": "2m",
            "with": { "collection": "build-times", "fields": { "title": "build cli", "seconds": 201 } },
            "acted_in": { "collection": "build-times" },
        }),
        "only its key, action, timeout, what it was handed and where it acted are kept: no env, hook or label"
    );
}

#[test]
fn nought_keeps_of_a_step_that_acted_nowhere_only_its_key_and_action() {
    let decided = json!({ "key": "said", "do": "emit", "with": { "topic": "x" }, "each": [1, 2] });
    assert_eq!(kept(&decided, 0), json!({ "key": "said", "do": "emit" }));
    assert!(!says_received(&kept(&decided, 0)), "a row that keeps nought says nothing was kept");
}

#[test]
fn where_a_step_acted_is_kept_whole_however_little_else_is() {
    let asked = json!({ "key": "seat-1", "do": "agent.task", "with": {
        "slot": "ann", "channel": "ch_1", "thread": "thread:msg_2", "prompt": "p".repeat(4000),
    } });
    let wrote = json!({ "key": "row", "do": "record.add", "with": {
        "project": "shop", "collection": "council-ballots", "fields": { "reason": "r".repeat(4000) },
    } });
    let far =
        json!({ "key": "far", "do": "channel.post", "with": { "channel": "c".repeat(400), "body": "b" } });
    let cases: Vec<(&str, &Value, usize, Value)> = vec![
        (
            "asked in a channel, with nought kept",
            &asked,
            0,
            json!({ "channel": "ch_1", "thread": "thread:msg_2" }),
        ),
        ("asked in a channel, cut", &asked, 64, json!({ "channel": "ch_1", "thread": "thread:msg_2" })),
        (
            "a row written, with nought kept",
            &wrote,
            0,
            json!({ "project": "shop", "collection": "council-ballots" }),
        ),
        ("a name too long to be one is kept as it is cut", &far, 0, Value::Null),
    ];
    for (name, decided, most, acted) in cases {
        assert_eq!(kept(decided, most).get("acted_in").cloned().unwrap_or(Value::Null), acted, "{name}");
    }
}

#[test]
fn the_largest_values_are_cut_first_until_what_is_left_fits() {
    let cases: Vec<(&str, Value, usize, Vec<&str>)> = vec![
        (
            "one value larger than is kept: it alone is cut",
            json!({ "key": "k", "do": "emit", "with": { "small": "a", "big": "x".repeat(40_000) } }),
            1024,
            vec!["big"],
        ),
        (
            "many small values that come to more: the largest go first, the rest stay",
            json!({ "key": "k", "do": "emit", "with": {
                "a": "a".repeat(300), "b": "b".repeat(200), "c": "c".repeat(100), "d": "d".repeat(50),
            } }),
            400,
            vec!["a", "b"],
        ),
        (
            "everything comes to more even cut: all is cut, and the row is still a decision",
            json!({ "key": "k", "do": "emit", "with": { "a": "a".repeat(50), "b": "b".repeat(50) } }),
            10,
            vec!["a", "b"],
        ),
    ];
    for (name, decided, most, cut) in cases {
        let row = kept(&decided, most);
        let with = row["with"].as_object().unwrap();
        for (field, value) in with {
            assert_eq!(was_cut(value), cut.contains(&field.as_str()), "{name}: `{field}` is {value}");
        }
        if cut.len() < with.len() {
            assert!(size(&row) <= most, "{name}: {} bytes kept of {most}", size(&row));
        }
        let read: Decision = serde_json::from_value(row.clone()).expect("a kept row reads as a decision");
        assert_eq!((read.key.as_str(), read.does.as_str()), ("k", "emit"), "{name}");
    }
}

#[test]
fn a_long_list_a_step_was_done_for_is_cut_an_element_at_a_time_and_stays_a_list() {
    let each: Vec<Value> =
        (0..60).map(|n| json!({ "row": format!("shop-orders-{n}"), "note": "n".repeat(n * 5) })).collect();
    let decided = json!({ "key": "fire", "do": "emit", "with": { "topic": "pipeline.fired" }, "each": each });
    let row = kept(&decided, 4096);
    let list = row["each"].as_array().expect("`each` stays a list");
    assert_eq!(list.len(), 60, "no element is taken away, only cut");
    assert!(list.iter().any(was_cut) && list.iter().any(|one| !was_cut(one)));
    assert_eq!(row["with"], json!({ "topic": "pipeline.fired" }), "the small `with` is kept whole");
    assert!(size(&row) <= 4096);
    let read: Decision = serde_json::from_value(row).expect("a kept row reads as a decision");
    assert_eq!(read.each.map(|each| each.len()), Some(60));
}

#[test]
fn a_cut_says_how_many_bytes_went_and_nothing_else_reads_as_one() {
    assert_eq!(cut_text(40_002), "… cut: 40002 bytes");
    assert!(was_cut(&json!(cut_text(12))));
    for not in [json!("cut: 12 bytes"), json!("… cut: 12"), json!(12), json!(null)] {
        assert!(!was_cut(&not), "{not}");
    }
}

#[test]
fn a_row_from_before_says_its_received_was_not_kept() {
    assert!(!says_received(&json!({ "key": "row", "do": "record.add" })));
    assert!(says_received(&json!({ "key": "row", "do": "record.add", "with": {} })));
}
