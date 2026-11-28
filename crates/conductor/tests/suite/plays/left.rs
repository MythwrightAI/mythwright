//! What a decision leaves behind, and what takes in nothing once it was
//! called off, stopped anywhere and started again.
//!
//! An action that is the same done twice has its ending held, and written
//! with the next thing its run writes; its beginning is written as every
//! step's is (`RunCx::hush`). Such an action may leave something behind (a
//! message, a row, an event), and is the same done twice only because,
//! told that it is being done again, it looks for what it left. Stopped
//! while its ending is held, its record says it was under way, so it is
//! told: nothing is left twice.
//!
//! And what is under something stopped is called off first, in one pass,
//! before anything is taken down: so what one beside it says as it stops
//! is taken in by nothing under the tree, a run that waited for it or a
//! handler that hears it, whichever of the two is stopped first and
//! whether whoever stops it gives way or not.

use std::collections::BTreeMap;
use std::sync::Arc;

use behaviour::{Hears, Shipped, Stop, ValueType, View};
use conductor::Registry;
use journal::EventQuery;
use serde_json::{Map, Value, json};

use crate::anywhere::{Does, Found, Place, Scenario, Seen, anywhere, differs, once, then};
use crate::behaved::{add, gave, meta, staged};
use crate::{Shared, action};

/// What `test.leaves` says it left where it is told no topic: an event
/// the plays count as they count every event a behaviour has said, so one
/// left twice is a play that does not come to the same.
pub const LEFT: &str = "thing.left";

/// `test.leaves`: leaves an event that says what it is and which doing of
/// its step left it, once. Told it is being done again, it looks for what
/// it left first, as `channel.post` looks for its message; told nothing,
/// it leaves another. So it is the same done twice only where whoever
/// does it again says so.
pub fn stand_ins(registry: &mut Registry, shared: &Arc<Shared>) {
    action(
        registry,
        behaviour::ActionSpec::new(
            "test.leaves",
            "Leave something behind, once: told it is being done again, look for what was left first.",
        )
        .required("what", ValueType::String, "what is left")
        .arg("topic", ValueType::String, "what it is said as")
        .idempotent(),
        shared,
        |cx, args, _| async move {
            let what = args["what"].clone();
            let topic = args.get("topic").and_then(Value::as_str).unwrap_or(LEFT).to_string();
            let by = json!({ "run": cx.run(), "step": cx.step(), "doing": cx.doing() });
            if cx.again() {
                let query = EventQuery { topics: topic.clone(), limit: 100_000, ..Default::default() };
                let said = cx.engine().journal().read(query).await?;
                if said.iter().any(|event| event.data["by"] == by) {
                    return Ok(json!({ "left": what }));
                }
            }
            // Kept in the factory's journal, which names no project, and
            // looked for there: one place whichever conductor runs it.
            let topic: &'static str = Box::leak(topic.into_boxed_str());
            cx.engine().journal().emit(topic, cx.source(), json!({ "what": what, "by": by })).await?;
            Ok(json!({ "left": what }))
        },
    );
}

fn one(key: &str, does: &str, with: Value) -> Value {
    json!({ "key": key, "do": does, "with": with })
}

fn object(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap_or_default()
}

fn heard(name: &str, on: &str) -> Hears {
    Hears { name: Some(name.into()), on: on.into(), outside: true, ..Hears::default() }
}

/// Things left behind among decisions that only decide.
fn leaves(view: &View) -> Value {
    let said = gave(view, "what").map_or(Value::Null, |what| what["said"].clone());
    let more = gave(view, "more").map_or(Value::Null, |more| more["left"].clone());
    let stages = [
        vec![one("what", "test.decides", json!({ "said": "hello" }))],
        vec![one("says", "test.leaves", json!({ "what": said }))],
        vec![one("more", "test.leaves", json!({ "what": "more" }))],
        vec![one("last", "test.decides", json!({ "left": more }))],
    ];
    let left = gave(view, "last").map_or(Value::Null, |last| last["left"].clone());
    staged(view, &stages, json!({ "end": "done", "said": { "left": left } }))
}

/// What leaves something beside what acts, and one after both.
fn left_beside(view: &View) -> Value {
    let beside = gave(view, "leaves").map_or(Value::Null, |leaves| leaves["left"].clone());
    let stages = [
        vec![one("first", "test.leaves", json!({ "what": "first" }))],
        vec![
            one("leaves", "test.leaves", json!({ "what": "beside" })),
            one("acts", "test.mark", json!({ "key": "acts" })),
        ],
        vec![one("last", "test.leaves", json!({ "what": beside }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// A handler that leaves something for each thing it hears, and decides
/// between.
fn left_heard(view: &View) -> Value {
    if view.heard.is_null() {
        return json!({ "end": "done" });
    }
    let said = gave(view, "what").map_or(Value::Null, |what| what["said"].clone());
    let stages = [
        vec![one("what", "test.decides", json!({ "said": format!("heard {}", view.heard["data"]["n"]) }))],
        vec![one("says", "test.leaves", json!({ "what": said }))],
        vec![one("then", "test.leaves", json!({ "what": "then" }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Stays; says it is going as it is stopped, and takes a while over the
/// rest.
fn says(_: &View) -> Value {
    json!({ "end": "done" })
}

/// Stays; told to, waits for something to say it is going, and writes
/// that it heard; and writes whenever it hears that.
fn hears(view: &View) -> Value {
    let stages = match view.by.as_str() {
        "" => return json!({ "end": "done" }),
        "listen" => vec![
            vec![one("heard", "wait", json!({ "event": "tree.going" }))],
            vec![one("wrote", "test.mark", json!({ "key": "heard-by-a-run" }))],
        ],
        _ => vec![vec![one("wrote", "test.mark", json!({ "key": "heard-by-a-handler" }))]],
    };
    staged(view, &stages, json!({ "end": "done" }))
}

/// Starts, one after the other, what hears and what says it is going,
/// the older first where `older_hears`; and stays.
fn tree(view: &View, older_hears: bool) -> Value {
    if !view.heard.is_null() {
        return json!({ "end": "done" });
    }
    let start =
        |named: &str| one(named, "start", json!({ "behaviour": format!("test/{named}"), "as": named }));
    let (first, second) = if older_hears { ("tree-hears", "tree-says") } else { ("tree-says", "tree-hears") };
    staged(view, &[vec![start(first)], vec![start(second)]], json!({ "end": "done" }))
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    add(shipped, meta("test/leaves-behind", &["test.decides", "test.leaves"], &["done"]), leaves);
    add(shipped, meta("test/left-beside", &["test.leaves", "test.mark"], &["done"]), left_beside);
    let mut hearing = meta("test/left-heard", &["test.decides", "test.leaves"], &["done"]);
    hearing.hears = vec![heard("heard", "thing.happened")];
    add(shipped, hearing, left_heard);
    let mut saying = meta("test/tree-says", &["test.leaves", "test.lingers", "test.mark"], &["done"]);
    saying.hears = vec![heard("poke", "says.poke")];
    saying.stops = vec![
        Stop {
            does: "test.leaves".into(),
            with: object(json!({ "what": "going", "topic": "tree.going" })),
            when: None,
        },
        Stop { does: "test.lingers".into(), with: object(json!({ "name": "going" })), when: None },
        Stop { does: "test.mark".into(), with: object(json!({ "key": "says-gone" })), when: None },
    ];
    add(shipped, saying, says);
    let mut listening = meta("test/tree-hears", &["test.mark"], &["done"]);
    listening.hears =
        vec![heard("listen", "tree.listen"), Hears { outside: false, ..heard("gone", "tree.going") }];
    add(shipped, listening, hears);
    for (version, next) in [
        ("1", (|view: &View| tree(view, true)) as fn(&View) -> Value),
        ("2", |view: &View| tree(view, false)),
    ] {
        let mut treed = meta("test/tree", &[], &["done"]);
        treed.version = version.into();
        treed.hears = vec![heard("poke", "tree.poke")];
        add(shipped, treed, next);
    }
}

/// What a play comes to, held as every play is (what was said, the
/// things left among it, to the one), but for how often an action that
/// only decides was asked: stopped while a step of it is held, nothing of
/// it is written and it is done again from its start, once for each such
/// stop.
fn left(_: &Place, usual: &Value, came: &Value, again: &BTreeMap<String, usize>) -> Vec<String> {
    let only = |of: &Value| {
        let mut of = of.clone();
        if let Some(asked) = of["asked"].as_object_mut() {
            asked.retain(|key, _| !key.ends_with(":test.decides"));
        }
        of
    };
    differs(&only(usual), &only(came), again)
}

#[tokio::test]
async fn what_a_decision_that_is_the_same_done_twice_leaves_behind_is_left_once_wherever_the_conductor_is_stopped()
 {
    let found = anywhere(Scenario::of("leaves", "behaviour:test/leaves-behind@1").judged(left)).await;
    let run = &found.usual["runs"]["test/leaves-behind@1[test/leaves-behind]"]["main"][0];
    assert_eq!(run["outputs"], json!({ "left": "more" }), "{}", found.usual);
    assert_eq!(found.usual["said"][LEFT], 2, "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn a_decision_that_leaves_something_beside_one_that_acts_leaves_it_once_wherever_the_conductor_is_stopped()
 {
    let found = anywhere(Scenario::of("left-beside", "behaviour:test/left-beside@1").judged(left)).await;
    let run = &found.usual["runs"]["test/left-beside@1[test/left-beside]"]["main"][0];
    assert_eq!(run["steps"]["last"]["status"], "ok");
    assert_eq!(found.usual["said"][LEFT], 3, "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn a_handler_that_leaves_something_for_each_thing_it_hears_leaves_it_once_wherever_the_conductor_is_stopped()
 {
    let happened = |act: u64| then(Does::Say("thing.happened", json!({ "act": act, "n": act })));
    let heard = Scenario::of("left-heard", "behaviour:test/left-heard@1")
        .judged(left)
        .and(happened(1))
        .and(happened(2));
    let found = anywhere(heard).await;
    assert_eq!(found.usual["said"][LEFT], 4, "{}", found.usual);
    found.held();
}

/// The tree, with a run of what hears waiting when somebody stops it:
/// `stops` is how.
fn stopped(name: &'static str, tree: &'static str, stops: Does) -> Scenario {
    let waits = |seen: &Seen| seen.of_step("step.started", "heard") >= 1;
    Scenario::of(name, tree)
        .and(once(|seen| seen.said("instance.active") >= 3, Does::Say("tree.listen", json!({ "act": 1 }))))
        .and(once(waits, stops))
}

/// With nothing in its way: everything was stopped, what says something
/// as it is stopped said it and did the rest, and nothing under the tree
/// took that in.
fn nothing_took_it_in(found: &Found, version: &str) {
    let usual = &found.usual;
    let tree = format!("test/tree@{version}[test/tree]");
    let (says, hears) =
        (format!("{tree} > test/tree-says@1[tree-says]"), format!("{tree} > test/tree-hears@1[tree-hears]"));
    for one in [&tree, &says, &hears] {
        assert_eq!(usual["instances"][one]["status"], "stopped", "{one}: {usual}");
    }
    assert_eq!(usual["said"]["tree.going"], 1, "{usual}");
    assert_eq!(
        usual["asked"][":test.mark (on_stop 2)"], 1,
        "what it does as it stops was done whole: {usual}"
    );
    let heard = |by: &str| usual["asked"][by].as_u64().unwrap_or(0);
    assert_eq!(
        (heard("wrote:test.mark"), usual["runs"][&hears]["on.gone"].clone()),
        (0, json!(null)),
        "what was under the tree was called off before any of it was taken down: {usual}"
    );
    let waited = &usual["runs"][&hears]["on.listen"][0];
    assert_eq!(waited["status"], "cancelled", "the run that waited was cut, and did not fail: {waited}");
    assert_eq!(usual["said"]["run.failed"], json!(null), "{usual}");
    assert_eq!(usual["amiss"], json!([]));
}

#[tokio::test]
async fn what_is_stopped_later_under_something_takes_in_nothing_the_stopping_of_what_is_beside_it_did() {
    let found = anywhere(stopped("older-hears", "behaviour:test/tree@1", Does::Stops("test/tree@1"))).await;
    nothing_took_it_in(&found, "1");
    found.held();
}

#[tokio::test]
async fn what_is_stopped_sooner_under_something_takes_in_nothing_either() {
    let found = anywhere(stopped("newer-hears", "behaviour:test/tree@2", Does::Stops("test/tree@2"))).await;
    nothing_took_it_in(&found, "2");
    found.held();
}

#[tokio::test]
async fn what_was_called_off_takes_in_nothing_though_whoever_stops_it_never_gives_way() {
    let found =
        anywhere(stopped("older-hears-at-once", "behaviour:test/tree@1", Does::StopsAtOnce("test/tree@1")))
            .await;
    nothing_took_it_in(&found, "1");
    found.held();
}

#[tokio::test]
async fn nor_does_what_is_stopped_sooner_where_whoever_stops_it_never_gives_way() {
    let found =
        anywhere(stopped("newer-hears-at-once", "behaviour:test/tree@2", Does::StopsAtOnce("test/tree@2")))
            .await;
    nothing_took_it_in(&found, "2");
    found.held();
}
