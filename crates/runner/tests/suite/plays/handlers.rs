//! What a behaviour that stands hears, stopped anywhere and started again:
//! anything from outside, what is addressed to it, what its own runs say,
//! what takes turns by a key and in which order, what is attached to it,
//! one that cannot be attached, and what goes by the clock.

use std::collections::BTreeMap;

use behaviour::{Hears, Poll, Shipped, Use, View};
use serde_json::{Map, Value, json};

use super::{asked, said};
use crate::anywhere::{Does, Place, Scenario, anywhere, differs, once, then};
use crate::behaved::{add, meta, setting, staged};

fn one(key: &str, does: &str, with: Value) -> Value {
    json!({ "key": key, "do": does, "with": with })
}

fn object(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap_or_default()
}

fn heard(name: &str, on: &str) -> Hears {
    Hears { name: Some(name.into()), on: on.into(), ..Hears::default() }
}

/// What it keeps under `key`, as text.
fn text(view: &View, key: &str) -> String {
    view.kept.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

/// Where it began, nothing; and what each run of a handler does.
fn standing(view: &View, stages: &[Vec<Value>]) -> Value {
    match view.heard.is_null() {
        true => json!({ "end": "done" }),
        false => staged(view, stages, json!({ "end": "done" })),
    }
}

/// Hears anything from outside; what is addressed to it, where it has
/// something in it, counting it and then saying it noted it; and what its
/// own runs say, calling something for it.
fn hears(view: &View) -> Value {
    let data = &view.heard["data"];
    match view.by.as_str() {
        "plain" => standing(view, &[vec![one("plain", "test.mark", json!({ "key": "plain" }))]]),
        "mine" if data["n"].as_u64().unwrap_or(0) == 0 => json!({ "end": "done" }),
        "mine" => {
            let n = view.kept.get("heard").and_then(Value::as_u64).unwrap_or(0) + 1;
            let stages = [
                vec![one("note", "set", json!({ "heard": n }))],
                vec![one("slow", "test.sleep", json!({ "for": "1m" }))],
                vec![one("tell", "emit", json!({ "topic": "thing.noted", "id": data["id"] }))],
            ];
            standing(view, &stages)
        }
        _ => standing(
            view,
            &[vec![one("own", "call", json!({ "blueprint": "test/quick", "with": { "n": 2 } }))]],
        ),
    }
}

/// For each row changed, by the row: sleeps, then says which.
fn keeper(view: &View) -> Value {
    let data = &view.heard["data"];
    let stages = [
        vec![one("slow", "test.sleep", json!({ "for": "1m" }))],
        vec![one("mark", "test.echo", json!({ "row": data["row"], "n": data["n"] }))],
    ];
    standing(view, &stages)
}

/// Two handlers under one key, each hearing an event of its own and
/// writing what it is after what the other wrote; and one that says those
/// events, another key's first. The first passes over what was said
/// before its event, and so comes to it after the second has come to the
/// one said after it: left to chance, it went second.
fn said_in_order(view: &View) -> Value {
    let row = &view.heard["data"]["row"];
    let order = text(view, "order");
    match view.by.as_str() {
        "say" => standing(
            view,
            &[
                vec![one("other", "emit", json!({ "topic": "asked.other", "row": "b" }))],
                vec![one("again", "emit", json!({ "topic": "asked.other", "row": "b" }))],
                vec![one("asked", "emit", json!({ "topic": "asked.row", "row": row }))],
                vec![one("taken", "emit", json!({ "topic": "taken.row", "row": row }))],
            ],
        ),
        "first" if view.heard["topic"] != "asked.row" => json!({ "end": "done" }),
        "first" => standing(
            view,
            &[
                vec![one("slow", "test.sleep", json!({ "for": "1m" }))],
                vec![one("mark", "set", json!({ "order": format!("{order}1") }))],
            ],
        ),
        _ => standing(view, &[vec![one("mark", "set", json!({ "order": format!("{order}2") }))]]),
    }
}

/// Three handlers that hear one event under one key, each writing what it
/// is after what the one before it wrote. The first hears by a pattern,
/// which is handed what it hears after those that name the topic are:
/// left to chance, it came last.
fn written(view: &View) -> Value {
    let order = text(view, "order");
    let mark = |nth: &str| one("mark", "set", json!({ "order": format!("{order}{nth}") }));
    match view.by.as_str() {
        "first" => {
            standing(view, &[vec![one("slow", "test.sleep", json!({ "for": "1m" }))], vec![mark("1")]])
        }
        "second" => standing(view, &[vec![mark("2")]]),
        _ => standing(view, &[vec![mark("3")]]),
    }
}

/// Two handlers that each keep one for each event they hear.
fn adds(view: &View) -> Value {
    let what = json!({ "by": view.by, "act": view.heard["data"]["act"] });
    standing(view, &[vec![one("add", "keep", json!({ "in": "added", "what": what }))]])
}

/// Says `thing.done` for each `host.go`; and has a watcher attached.
fn host(view: &View) -> Value {
    standing(view, &[vec![one("go", "emit", json!({ "topic": "thing.done" }))]])
}

/// Marks the word it was handed for each `thing.done` its host says.
fn watcher(view: &View) -> Value {
    standing(view, &[vec![one("seen", "test.mark", json!({ "key": view.about["word"] }))]])
}

/// Marks what it hears: what stays beside one that cannot be begun, and
/// what attaches something that cannot be brought up with what it hands.
fn marks_heard(view: &View) -> Value {
    standing(view, &[vec![one("run", "test.mark", json!({ "key": view.by }))]])
}

/// Goes by the clock: at a time of day, and on what an action answers.
fn timed(view: &View) -> Value {
    let key = view.by.clone();
    standing(view, &[vec![one(&key, "test.mark", json!({ "key": key }))]])
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    let mut hearing = meta("test/hearing", &["test.mark", "test.sleep"], &["done"]);
    hearing.one_at_a_time = true;
    hearing.hears = vec![
        Hears { outside: true, ..heard("plain", "thing.happened") },
        Hears { matches: object(json!({ "id": "a" })), ..heard("mine", "thing.happened") },
        Hears { scope: Some("own".into()), ..heard("own", "thing.noted") },
    ];
    add(shipped, hearing, hears);
    let mut keeping = meta("test/keeper", &["test.sleep", "test.echo"], &["done"]);
    keeping.hears = vec![Hears {
        outside: true,
        turn: Some("${event.data.row}".into()),
        ..heard("changed", "row.changed")
    }];
    add(shipped, keeping, keeper);
    let turn = Some("${event.data.row}".to_string());
    let mut saying = meta("test/said", &["test.sleep"], &["done"]);
    saying.hears = vec![
        Hears { outside: true, ..heard("say", "row.went") },
        Hears { turn: turn.clone(), ..heard("first", "asked.*") },
        Hears { turn: turn.clone(), ..heard("second", "taken.row") },
    ];
    add(shipped, saying, said_in_order);
    let mut writing = meta("test/written", &["test.sleep"], &["done"]);
    writing.hears = ["first", "second", "third"]
        .map(|name| {
            let on = if name == "first" { "row.*" } else { "row.moved" };
            Hears { outside: true, turn: turn.clone(), ..heard(name, on) }
        })
        .to_vec();
    add(shipped, writing, written);
    let mut adding = meta("test/adds", &[], &["done"]);
    adding.hears = ["one", "two"].map(|name| Hears { outside: true, ..heard(name, "adds.go") }).to_vec();
    add(shipped, adding, adds);
    let mut hosting = meta("test/host", &[], &["done"]);
    hosting.hears = vec![Hears { outside: true, ..heard("go", "host.go") }];
    hosting.uses = vec![Use {
        key: "w".into(),
        behaviour: "test/watcher".into(),
        with: object(json!({ "word": "seen" })),
    }];
    add(shipped, hosting, host);
    let mut watching = meta("test/watcher", &["test.mark"], &["done"]);
    watching.takes = vec![setting("word", "text", json!("unsaid"))];
    watching.hears = vec![Hears { scope: Some("target".into()), ..heard("seen", "thing.done") }];
    add(shipped, watching, watcher);
    let mut geared = meta("test/geared", &["test.mark"], &["done"]);
    geared.takes = vec![setting("size", "text", json!("many"))];
    geared.uses = vec![Use {
        key: "g".into(),
        behaviour: "test/gear".into(),
        with: object(json!({ "teeth": "${params.size}" })),
    }];
    geared.hears = vec![heard("went", "geared.go")];
    add(shipped, geared, marks_heard);
    let mut gear = meta("test/gear", &["test.mark"], &["done"]);
    gear.takes = vec![setting("teeth", "number", json!(1))];
    gear.hears = vec![heard("turned", "gear.turn")];
    add(shipped, gear, marks_heard);
    let mut beside = meta("test/beside-it", &["test.mark"], &["done"]);
    beside.hears = vec![heard("beside", "beside.go")];
    add(shipped, beside, marks_heard);
    let mut timing = meta("test/timed", &["test.mark", "test.echo"], &["done"]);
    let poll = Poll { every: "1m".into(), does: "test.echo".into(), with: object(json!({ "v": 1 })) };
    timing.hears = vec![
        Hears { at: Some("00:02 UTC".into()), ..heard("struck", "") },
        Hears { poll: Some(poll), ..heard("moved", "") },
    ];
    add(shipped, timing, timed);
}

#[tokio::test]
async fn handlers_hear_what_is_theirs_once_wherever_the_conductor_is_stopped() {
    let happened = |act: u64, id: &str, n: u64| {
        then(Does::Say("thing.happened", json!({ "act": act, "id": id, "n": n })))
    };
    let hearing = Scenario::of("hears", "behaviour:test/hearing@1")
        .and(happened(1, "a", 1))
        .and(happened(2, "b", 1))
        .and(happened(3, "a", 0))
        .over("5m", "1m");
    let found = anywhere(hearing).await;
    assert_eq!(asked(&found, "plain:test.mark"), 3, "{}", found.usual);
    assert_eq!(found.usual["instances"]["test/hearing@1[test/hearing]"]["state"], json!({ "heard": 1 }));
    assert_eq!(said(&found, "thing.noted"), 1);
    let own = &found.usual["runs"]["test/hearing@1[test/hearing]"]["on.own"];
    assert_eq!(own.as_array().map(Vec::len), Some(1), "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn what_takes_turns_by_a_key_is_handled_once_each_wherever_the_conductor_is_stopped() {
    let changed =
        |act: u64, row: &str| then(Does::Say("row.changed", json!({ "act": act, "row": row, "n": act })));
    let keeping = Scenario::of("keeper", "behaviour:test/keeper@1")
        .and(changed(1, "a"))
        .and(changed(2, "a"))
        .and(changed(3, "b"))
        .over("5m", "1m");
    let found = anywhere(keeping).await;
    assert_eq!(asked(&found, "mark:test.echo"), 3, "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn handlers_under_one_key_take_two_events_in_the_order_they_were_said_wherever_the_conductor_is_stopped()
 {
    let went = |act: u64| then(Does::Say("row.went", json!({ "act": act, "row": "a" })));
    let playing = Scenario::of("said", "behaviour:test/said@1").and(went(1)).and(went(2)).over("5m", "1m");
    let found = anywhere(playing).await;
    let state = &found.usual["instances"]["test/said@1[test/said]"]["state"];
    assert_eq!(state, &json!({ "order": "1212" }), "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn handlers_that_hear_one_event_under_one_key_take_it_in_the_order_they_are_written_wherever_the_conductor_is_stopped()
 {
    let moved = |act: u64| then(Does::Say("row.moved", json!({ "act": act, "row": "a" })));
    let playing =
        Scenario::of("written", "behaviour:test/written@1").and(moved(1)).and(moved(2)).over("5m", "1m");
    let found = anywhere(playing).await;
    let state = &found.usual["instances"]["test/written@1[test/written]"]["state"];
    assert_eq!(state, &json!({ "order": "123123" }), "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn two_handlers_that_each_keep_one_keep_once_each_wherever_the_conductor_is_stopped() {
    let adding = Scenario::of("adds", "behaviour:test/adds@1")
        .and(then(Does::Say("adds.go", json!({ "act": 1 }))))
        .and(then(Does::Say("adds.go", json!({ "act": 2 }))));
    let found = anywhere(adding).await;
    let added = found.usual["instances"]["test/adds@1[test/adds]"]["state"]["added"].clone();
    assert_eq!(added.as_array().map(Vec::len), Some(4), "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn what_is_attached_hears_its_host_once_wherever_the_conductor_is_stopped() {
    let hosting =
        Scenario::of("host", "behaviour:test/host@1").and(then(Does::Say("host.go", json!({ "act": 1 }))));
    let found = anywhere(hosting).await;
    assert_eq!(asked(&found, "seen:test.mark"), 1, "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn an_instance_that_cannot_be_begun_fails_once_and_the_conductor_starts_wherever_it_is_stopped() {
    // A conductor that could not start would fail the play where it is
    // started again: `Rig::stopped_there` holds its start to working.
    let unbegun = Scenario::of("unbegun", "behaviour:test/beside-it@1")
        .and(then(Does::Offer("behaviour:test/geared@1", json!({}))))
        .and(once(|seen| seen.said("instance.failed") == 1, Does::Say("beside.go", json!({ "act": 1 }))));
    let found = anywhere(unbegun).await;
    assert_eq!(said(&found, "instance.failed"), 1, "what it attaches cannot be brought up, and it says so");
    assert_eq!(asked(&found, "run:test.mark"), 1, "and what stays beside it goes on");
    found.held();
}

/// What goes by the clock begins counting again when the conductor does:
/// what a handler asks every so often to see whether its answer changed
/// (asked of no step) may be asked once more or once fewer for each start,
/// and nothing else differs.
fn by_the_clock(_: &Place, usual: &Value, came: &Value, again: &BTreeMap<String, usize>) -> Vec<String> {
    let mut found = Vec::new();
    let starts = came["stops"].as_i64().unwrap_or(1).max(1);
    let key = ":test.echo";
    let (was, is) = (usual["asked"][key].as_i64().unwrap_or(0), came["asked"][key].as_i64().unwrap_or(0));
    if (was - is).abs() > starts || is == 0 {
        found.push(format!("`{key}` was asked {is} times, and {was} with nothing in its way"));
    }
    let rest = |of: &Value| {
        let mut of = of.clone();
        if let Some(asked) = of["asked"].as_object_mut() {
            asked.remove(key);
        }
        if let Some(of) = of.as_object_mut() {
            of.remove("stops");
        }
        of
    };
    found.extend(differs(&rest(usual), &rest(came), again));
    found
}

#[tokio::test]
async fn handlers_that_go_by_the_clock_go_on_firing_wherever_the_conductor_is_stopped() {
    let timing = Scenario::of("timed", "behaviour:test/timed@1").over("4m", "30s").judged(by_the_clock);
    let found = anywhere(timing).await;
    assert_eq!(asked(&found, "struck:test.mark"), 1, "a time of day is fired for once: {}", found.usual);
    assert!(asked(&found, ":test.echo") >= 3, "{}", found.usual);
    found.held();
}
