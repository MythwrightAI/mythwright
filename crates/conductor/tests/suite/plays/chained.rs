//! What a behaviour calls by a name it was told, and what keeps nothing
//! and is begun again by a kept decision after a stop, stopped anywhere
//! and started again: a chain gone through once, and what is said by
//! what keeps nothing said once for each asking.

use std::collections::BTreeMap;

use behaviour::{Hears, Shipped, View};
use serde_json::{Value, json};

use crate::anywhere::{Does, Place, Scenario, anywhere, then};
use crate::behaved::{add, gave, meta, setting, staged};
use crate::judged::kept_nothing;

fn one(key: &str, does: &str, with: Value) -> Value {
    json!({ "key": key, "do": does, "with": with })
}

fn heard(name: &str, on: &str) -> Hears {
    Hears { name: Some(name.into()), on: on.into(), ..Hears::default() }
}

fn said(usual: &Value, topic: &str) -> u64 {
    usual["said"][topic].as_u64().unwrap_or(0)
}

/// A list gone through as a chain, each of its things called by a name a
/// decision was told: for each thing due, by the item, works out what to
/// call and with what, calls it and says what it came to; and for each
/// thing that came of the first, says the second is due.
fn chain(view: &View) -> Value {
    let data = &view.heard["data"];
    let item = data["item"].clone();
    match view.by.as_str() {
        "" => json!({ "end": "done" }),
        "due" => {
            let does = kernel::text::display(&data["does"]);
            let which = one(
                "which",
                "test.echo",
                json!({ "name": format!("test/{does}"), "with": { "word": does, "times": 2 } }),
            );
            let told = gave(view, "which").cloned().unwrap_or_default();
            let mut with = told["with"].as_object().cloned().unwrap_or_default();
            with.insert("item".into(), item.clone());
            let named = json!({ "behaviour": told["name"], "as": format!("does-{}", kernel::text::display(&item)), "with": with });
            let came = gave(view, "does").map_or(Value::Null, |does| does["came"].clone());
            let stages = [
                vec![which],
                vec![one("does", "call", named)],
                vec![one(
                    "came",
                    "emit",
                    json!({ "topic": "thing.came", "item": item, "at": does, "came": came }),
                )],
            ];
            staged(view, &stages, json!({ "end": "done" }))
        }
        _ => staged(
            view,
            &[vec![one("next", "emit", json!({ "topic": "thing.due", "item": item, "does": "second" }))]],
            json!({ "end": "done" }),
        ),
    }
}

/// One thing done with an item: sleeps, marks, and says what it came to.
fn link(view: &View, which: &str) -> Value {
    let item = kernel::text::display(&view.about["item"]);
    let stages = [
        vec![one("slow", "test.sleep", json!({ "for": "1m" }))],
        vec![one("mark", "test.mark", json!({ "key": format!("{which}-{item}") }))],
    ];
    let came = format!(
        "{} x{}",
        kernel::text::display(&view.about["word"]),
        kernel::text::display(&view.about["times"])
    );
    staged(view, &stages, json!({ "end": "done", "said": { "came": came } }))
}

/// Each time a thing is due, something that keeps nothing is asked for
/// it, and what it gives is said.
fn asks(view: &View) -> Value {
    if view.heard.is_null() {
        return json!({ "end": "done" });
    }
    let item = kernel::text::display(&view.heard["data"]["item"]);
    let v = gave(view, "tells").map_or(Value::Null, |tells| tells["v"].clone());
    let stages = [
        vec![one("tells", "call", json!({ "behaviour": "test/tells", "as": format!("tells-{item}") }))],
        vec![one("came", "emit", json!({ "topic": "thing.came", "item": item, "v": v }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Keeps nothing as it goes, says what it did, and asks for one more that
/// does the same.
fn tells(view: &View) -> Value {
    let v = gave(view, "under").map_or(Value::Null, |under| under["v"].clone());
    let stages = [
        vec![one("said", "emit", json!({ "topic": "thing.told", "v": 1 }))],
        vec![
            one("beside", "start", json!({ "behaviour": "test/tells-beside" })),
            one("nap", "test.sleep", json!({ "for": "1m" })),
        ],
        vec![one("under", "call", json!({ "behaviour": "test/tells-under" }))],
        vec![one("after", "emit", json!({ "topic": "thing.told_after", "v": v }))],
    ];
    staged(view, &stages, json!({ "end": "done", "said": { "v": v } }))
}

/// Keeps nothing either, and says what it did.
fn tells_under(view: &View) -> Value {
    let stages = [
        vec![one("said", "emit", json!({ "topic": "thing.told_under", "v": 2 }))],
        vec![one("nap", "test.sleep", json!({ "for": "1m" }))],
    ];
    staged(view, &stages, json!({ "end": "done", "said": { "v": 2 } }))
}

/// Keeps nothing either, is started and not waited for, and says what it
/// did.
fn tells_beside(view: &View) -> Value {
    let stages = [
        vec![one("nap", "test.sleep", json!({ "for": "1m" }))],
        vec![one("said", "emit", json!({ "topic": "thing.told_beside", "v": 3 }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    let mut chaining = meta("test/chain", &["test.echo"], &["done"]);
    let turn = Some("${event.data.item}".to_string());
    chaining.hears = vec![
        Hears { turn: turn.clone(), ..heard("due", "thing.due") },
        Hears {
            turn,
            scope: Some("own".into()),
            matches: json!({ "at": "first" }).as_object().cloned().unwrap_or_default(),
            ..heard("next", "thing.came")
        },
    ];
    add(shipped, chaining, chain);
    for (which, next) in [
        ("first", (|view: &View| link(view, "first")) as fn(&View) -> Value),
        ("second", |view: &View| link(view, "second")),
    ] {
        let mut linked = meta(&format!("test/{which}"), &["test.sleep", "test.mark"], &["done"]);
        linked.takes = vec![
            setting("item", "text", json!("")),
            setting("word", "text", json!("")),
            setting("times", "number", json!(1)),
        ];
        // The first keeps nothing as it goes.
        linked.keeps_nothing = which == "first";
        add(shipped, linked, next);
    }
    let mut asking = meta("test/asks-anew", &[], &["done"]);
    asking.hears = vec![Hears { turn: Some("${event.data.item}".into()), ..heard("due", "thing.due") }];
    add(shipped, asking, asks);
    for (name, next) in [
        ("test/tells", tells as fn(&View) -> Value),
        ("test/tells-under", tells_under),
        ("test/tells-beside", tells_beside),
    ] {
        let mut telling = meta(name, &["test.sleep"], &["done"]);
        telling.keeps_nothing = true;
        add(shipped, telling, next);
    }
}

#[tokio::test]
async fn a_chain_of_things_called_by_a_name_a_decision_was_told_is_gone_through_once_wherever_the_conductor_is_stopped()
 {
    let due = |act: u64, item: &str| {
        then(Does::Say("thing.due", json!({ "act": act, "item": item, "does": "first" })))
    };
    // One item: what two of them come to side by side is in which order
    // their runs are counted, which is the machine's to say.
    let chain = Scenario::of("chain", "behaviour:test/chain@1")
        .and(due(1, "a"))
        .over("4m", "1m")
        .plain(&[("test/first@1", &["slow", "mark"])])
        .judged(kept_nothing);
    let found = anywhere(chain).await;
    // It went through both, each was told what a decision worked out, and
    // each ending was said once.
    assert_eq!(said(&found.usual, "thing.came"), 2, "{}", found.usual);
    assert_eq!(said(&found.usual, "thing.due"), 2, "{}", found.usual);
    let came: Vec<String> = found.usual["runs"]["test/chain@1[test/chain]"]["on.due"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|run| run["steps"]["does"]["gave"]["came"].as_str().unwrap_or_default().to_string())
        .collect();
    assert_eq!(came, ["first x2", "second x2"], "{}", found.usual);
    found.held();
}

/// What a play that asks for what keeps nothing comes to, held where it
/// matters: everything it said, as often as it was said, what became of
/// every instance, and what the runs of what asks came to. What keeps
/// nothing is begun again after a stop, under the same name, so its own
/// runs are not held: what they said is.
fn said_once(_: &Place, usual: &Value, came: &Value, _: &BTreeMap<String, usize>) -> Vec<String> {
    let mut differs = Vec::new();
    let things = |of: &Value| -> BTreeMap<String, Value> {
        let said = of["said"].as_object().cloned().unwrap_or_default();
        said.into_iter().filter(|(topic, _)| topic.starts_with("thing.")).collect()
    };
    if things(came) != things(usual) {
        differs.push(format!("it said {:?}, and {:?} with nothing in its way", things(came), things(usual)));
    }
    let asks = "test/asks-anew@1[test/asks-anew]";
    for (part, meant) in
        [(&came["instances"], &usual["instances"]), (&came["runs"][asks], &usual["runs"][asks])]
    {
        if part != meant {
            differs.push(format!("it came to {part}, and {meant} with nothing in its way"));
        }
    }
    differs
}

#[tokio::test]
async fn what_keeps_nothing_and_is_begun_again_where_the_conductor_stopped_says_what_it_says_once() {
    let due = |act: u64| then(Does::Say("thing.due", json!({ "act": act, "item": "a" })));
    let asks = Scenario::of("asks", "behaviour:test/asks-anew@1")
        .and(due(1))
        .and(due(2))
        .over("8m", "1m")
        .judged(said_once);
    let found = anywhere(asks).await;
    // Asked twice for the same thing, it said each thing twice: once for
    // each asking, wherever the conductor was stopped.
    for topic in ["thing.told", "thing.told_under", "thing.told_beside", "thing.told_after", "thing.came"] {
        assert_eq!(found.usual["said"][topic], json!(2), "{topic}: {}", found.usual);
    }
    found.held();
}
