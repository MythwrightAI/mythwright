//! What a run's own decisions do, stopped anywhere and started again: one
//! that fails and is shown so, one that may not fail, one out of time, one
//! watched, one that cannot be done twice, one taken up where its action
//! kept its place, those that only decide, and what an instance keeps,
//! says, measures and prints, and what is done on another device.

use std::collections::BTreeMap;
use std::sync::Arc;

use behaviour::{Hears, Shipped, View};
use serde_json::{Value, json};

use super::{asked, said, status};
use crate::anywhere::{Place, Scenario, anywhere, differs, then};
use crate::behaved::{add, gave, meta, staged};
use crate::judged::{not_twice, taken_up};

/// `key` doing `does` with `with`.
fn one(key: &str, does: &str, with: Value) -> Value {
    json!({ "key": key, "do": does, "with": with })
}

/// Fails, is shown so, and goes on with what it was shown.
fn lenient(view: &View) -> Value {
    let lint = view.done("lint");
    let why = lint.and_then(|done| done.why.clone());
    let next = one("next", "test.echo", json!({ "failed": why.is_some(), "why": why }));
    let mut lint = one("lint", "test.fails", json!({ "message": "three warnings" }));
    lint["code"] = json!("lint-warned");
    lint["description"] = json!("What the lint says, which may fail and is let.");
    let stages = [vec![lint], vec![next]];
    staged(view, &stages, json!({ "end": "done", "said": { "next": gave(view, "next") } }))
}

/// Fails at what may not fail, and so never comes to what is after it.
fn strict(view: &View) -> Value {
    let mut bad = one("bad", "test.fails", json!({ "message": "no" }));
    bad["must"] = json!(true);
    let stages = [vec![bad], vec![one("never", "test.mark", json!({ "key": "never" }))]];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Gives up on what takes too long, and says so after.
fn timed_out(view: &View) -> Value {
    let mut slow = one("slow", "test.sleep", json!({ "for": "10m" }));
    slow["timeout"] = json!("1m");
    let failed = view.done("slow").and_then(|done| done.why.clone());
    let stages = [vec![slow], vec![one("after", "test.echo", json!({ "slow_failed": failed }))]];
    staged(view, &stages, json!({ "end": "done", "said": { "after": gave(view, "after") } }))
}

/// Is watched while it takes two and a half minutes: said of once, after
/// one.
fn watched(view: &View) -> Value {
    let mut work = one("work", "test.sleep", json!({ "for": "150s" }));
    work["watch"] = json!([{ "after": "1m", "emit": { "topic": "watched.slow" } }]);
    staged(view, &[vec![work]], json!({ "end": "done" }))
}

/// Marks, waits at a gate that cannot be waited at twice and may not
/// fail, and marks.
fn once_only(view: &View) -> Value {
    let mut door = one("door", "test.gate", json!({ "name": "door" }));
    door["must"] = json!(true);
    let stages = [
        vec![one("before", "test.mark", json!({ "key": "before" }))],
        vec![door],
        vec![one("after", "test.mark", json!({ "key": "after" }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Does what keeps its place, which may not fail, and then something else.
fn picked_up(view: &View) -> Value {
    let mut build = one("build", "test.durable", json!({ "name": "build" }));
    build["must"] = json!(true);
    let stages = [vec![build], vec![one("after", "test.echo", json!({ "v": 1 }))]];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Works something out, acts on it, and works out what the act gave.
fn decided(view: &View) -> Value {
    let said = gave(view, "what").map_or(Value::Null, |what| what["said"].clone());
    let marked = gave(view, "acts").map_or(Value::Null, |acts| acts["marked"].clone());
    let stages = [
        vec![one("what", "test.decides", json!({ "said": "once" }))],
        vec![one("acts", "test.mark", json!({ "key": said }))],
        vec![one("last", "test.decides", json!({ "marked": marked }))],
    ];
    let last = gave(view, "last").map_or(Value::Null, |last| last["marked"].clone());
    staged(view, &stages, json!({ "end": "done", "said": { "marked": last } }))
}

/// Works something out beside something that acts, and acts on both.
fn beside(view: &View) -> Value {
    let said = gave(view, "decides").map_or(Value::Null, |decides| decides["said"].clone());
    let stages = [
        vec![one("first", "test.mark", json!({ "key": "first" }))],
        vec![
            one("decides", "test.decides", json!({ "said": "beside" })),
            one("acts", "test.mark", json!({ "key": "acts" })),
        ],
        vec![one("last", "test.mark", json!({ "key": said }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Keeps, says, measures and prints, one after another, and stays.
fn keeps(view: &View) -> Value {
    if !view.heard.is_null() {
        return json!({ "end": "done" });
    }
    let mut timed = one("timed", "test.shell", json!({}));
    timed["env"] = json!({ "ZONE": "a" });
    timed["device"] = json!("test-device");
    timed["labels"] = json!({ "sort": "test" });
    // Done on another device, which a stand-in here does as this one would.
    let mut away = one("away", "test.mark", json!({ "key": "away" }));
    away["device"] = json!("far-device");
    let mut none = one("none", "test.mark", json!({ "key": "none" }));
    none["each"] = json!([]);
    let stages = [
        vec![one("one", "set", json!({ "n": 1 }))],
        vec![one("two", "set", json!({ "word": "set" }))],
        vec![one("three", "keep", json!({ "in": "seen", "by": "id", "what": { "id": "a", "n": 1 } }))],
        vec![one("four", "keep", json!({ "in": "seen", "what": "b" }))],
        vec![one("five", "keep", json!({ "in": "seen", "by": "id", "what": { "id": "a", "n": 2 } }))],
        vec![one("six", "drop", json!({ "from": "seen", "is": "b" }))],
        vec![one("tell", "emit", json!({ "topic": "keeps.said", "n": view.kept.get("n") }))],
        vec![timed],
        vec![away],
        vec![one(
            "counted",
            "measure",
            json!({ "name": "keeps.counted", "value": 3, "labels": { "sort": "test" } }),
        )],
        vec![one("noted", "log", json!({ "message": "all kept" }))],
        vec![none],
        vec![one("idle", "noop", json!({}))],
    ];
    staged(view, &stages, json!({ "end": "done", "said": { "n": view.kept.get("n") } }))
}

/// For each of three items, marks it; for the first, says so in time;
/// for the second, fails at what may not fail, so that the third is never
/// come to and the run fails.
fn tasked(view: &View) -> Value {
    let mut told = one("told", "test.mark", json!({ "key": "b-0" }));
    told["timeout"] = json!("1m");
    let mut bad = one("bad", "test.fails", json!({ "message": "not this one" }));
    bad["must"] = json!(true);
    let mark = |at: u64| one("mark", "test.mark", json!({ "key": format!("a-{at}") }));
    let items = json!([[mark(0), told], [mark(1), bad], [mark(2)]]);
    let each =
        json!({ "key": "items", "do": "each", "each": items, "must": true, "labels": { "sort": "plain" } });
    let stages = [vec![each], vec![one("never", "test.mark", json!({ "key": "never" }))]];
    staged(view, &stages, json!({ "end": "done" }))
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    add(shipped, meta("test/tasked", &["test.mark", "test.fails"], &["done"]), tasked);
    add(shipped, meta("test/lenient", &["test.fails", "test.echo"], &["done"]), lenient);
    add(shipped, meta("test/strict", &["test.fails", "test.mark"], &["done"]), strict);
    add(shipped, meta("test/timed-out", &["test.sleep", "test.echo"], &["done"]), timed_out);
    add(shipped, meta("test/watched", &["test.sleep"], &["done"]), watched);
    add(shipped, meta("test/once-only", &["test.mark", "test.gate"], &["done"]), once_only);
    add(shipped, meta("test/picked-up", &["test.durable", "test.echo"], &["done"]), picked_up);
    add(shipped, meta("test/decided", &["test.decides", "test.mark"], &["done"]), decided);
    add(shipped, meta("test/beside", &["test.decides", "test.mark"], &["done"]), beside);
    let mut keeping = meta("test/keeps", &["test.shell", "test.mark"], &["done"]);
    keeping.env = json!({ "REGION": "eu" }).as_object().cloned().unwrap_or_default();
    keeping.hears = vec![Hears { on: "keeps.poke".into(), outside: true, ..Hears::default() }];
    add(shipped, keeping, keeps);
}

#[tokio::test]
async fn a_decision_that_fails_is_shown_so_and_one_that_may_not_fails_its_run_once_wherever_the_conductor_is_stopped()
 {
    let failing = Scenario::of("lenient", "behaviour:test/lenient@1")
        .and(then(crate::anywhere::Does::Apply("behaviour:test/strict@1", json!({}))))
        .and(then(crate::anywhere::Does::Apply("behaviour:test/tolerates@1", json!({}))));
    let found = anywhere(failing).await;
    let run = &found.usual["runs"]["test/lenient@1[test/lenient]"]["main"][0];
    let next = json!({ "failed": true, "why": "three warnings" });
    assert_eq!(run["outputs"], json!({ "next": next }), "{}", found.usual);
    assert_eq!(
        run["steps"]["lint"]["gave"]["code"], "lint-warned",
        "it failed under its code: {}",
        found.usual
    );
    assert_eq!(status(&found, "test/strict@1[test/strict]"), "failed");
    assert_eq!(status(&found, "test/tolerates@1[test/tolerates]"), "failed");
    assert_eq!(asked(&found, "never:test.mark"), 0);
    assert_eq!(said(&found, "instance.failed"), 2);
    found.held();
}

#[tokio::test]
async fn a_decision_out_of_time_fails_and_its_run_goes_on_wherever_the_conductor_is_stopped() {
    let found = anywhere(Scenario::of("timed-out", "behaviour:test/timed-out@1").over("5m", "10s")).await;
    let run = &found.usual["runs"]["test/timed-out@1[test/timed-out]"]["main"][0];
    assert_eq!(run["steps"]["slow"]["status"], "failed", "{}", found.usual);
    assert!(run["outputs"]["after"]["slow_failed"].is_string(), "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn a_decision_that_is_watched_is_said_of_once_wherever_the_conductor_is_stopped() {
    let found = anywhere(Scenario::of("watched", "behaviour:test/watched@1").over("5m", "30s")).await;
    assert_eq!(said(&found, "watched.slow"), 1, "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn a_decision_that_cannot_be_done_twice_fails_saying_so_where_the_conductor_is_stopped_in_it() {
    let found = anywhere(Scenario::of("once-only", "behaviour:test/once-only@1").judged(not_twice)).await;
    assert_eq!(asked(&found, "after:test.mark"), 1);
    found.held();
}

#[tokio::test]
async fn a_decision_whose_action_keeps_its_place_is_taken_up_there_wherever_the_conductor_is_stopped() {
    let found = anywhere(Scenario::of("picked-up", "behaviour:test/picked-up@1").judged(taken_up)).await;
    assert_eq!(asked(&found, "after:test.echo"), 1);
    found.held();
}

/// What a play comes to, held as every play is, but for how often an
/// action that only decides was asked, which is by design: stopped while
/// a step of it is held, nothing of the step is written, and it is done
/// again from its start, once for each such stop. That says nothing and
/// does nothing, and is no part of what a run came to; it is never asked
/// less than with nothing in the way.
fn only_decided(_: &Place, usual: &Value, came: &Value, again: &BTreeMap<String, usize>) -> Vec<String> {
    let mut found = Vec::new();
    let only = |of: &Value| {
        let mut of = of.clone();
        if let Some(asked) = of["asked"].as_object_mut() {
            asked.retain(|key, _| !key.ends_with(":test.decides"));
        }
        of
    };
    for (key, was) in usual["asked"].as_object().into_iter().flatten() {
        let is = came["asked"][key].as_u64().unwrap_or(0);
        if key.ends_with(":test.decides") && is < was.as_u64().unwrap_or(0) {
            found.push(format!("`{key}` was asked {is} times, and {was} with nothing in its way"));
        }
    }
    found.extend(differs(&only(usual), &only(came), again));
    found
}

#[tokio::test]
async fn decisions_that_only_decide_come_to_the_same_and_what_acts_on_them_is_done_once_wherever_the_conductor_is_stopped()
 {
    let found = anywhere(Scenario::of("decided", "behaviour:test/decided@1").judged(only_decided)).await;
    let run = &found.usual["runs"]["test/decided@1[test/decided]"]["main"][0];
    assert_eq!(run["outputs"], json!({ "marked": "once" }), "{}", found.usual);
    found.held();
    let found = anywhere(Scenario::of("beside", "behaviour:test/beside@1").judged(only_decided)).await;
    assert_eq!(asked(&found, "last:test.mark"), 1, "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn what_an_instance_keeps_says_measures_and_prints_is_kept_and_said_once_wherever_the_conductor_is_stopped()
 {
    let found = anywhere(Scenario::of("keeps", "behaviour:test/keeps@1")).await;
    assert_eq!(
        found.usual["instances"]["test/keeps@1[test/keeps]"]["state"],
        json!({ "n": 1, "word": "set", "seen": [{ "id": "a", "n": 2 }] }),
        "{}",
        found.usual
    );
    assert_eq!(said(&found, "keeps.said"), 1);
    assert_eq!(asked(&found, "none:test.mark"), 0);
    assert_eq!(asked(&found, "away:test.mark"), 1, "done on the device it names: {}", found.usual);
    assert_eq!(status(&found, "test/keeps@1[test/keeps]"), "active");
    found.held();
}

#[tokio::test]
async fn an_item_that_fails_at_what_may_not_fail_fails_the_run_once_what_came_before_it_done_wherever_the_conductor_is_stopped()
 {
    let found = anywhere(Scenario::of("tasked", "behaviour:test/tasked@1")).await;
    assert_eq!(status(&found, "test/tasked@1[test/tasked]"), "failed", "{}", found.usual);
    let asked_of =
        ["items.mark:test.mark", "items.told:test.mark", "items.bad:test.fails", "never:test.mark"];
    let asked_of: Vec<u64> = asked_of.iter().map(|key| asked(&found, key)).collect();
    assert_eq!(asked_of, [2, 1, 1, 0], "the third item was never come to: {}", found.usual);
    assert_eq!(said(&found, "run.failed"), 1);
    found.held();
}

/// What does what a step sends to another device, in this suite: the
/// action, here, as that device would. The runner hands it on through
/// what the gateway installs (`conductor::Remote`), which this suite may
/// not use.
pub struct Elsewhere;

impl conductor::Remote for Elsewhere {
    fn run_action(
        &self,
        _device: &str,
        action: &str,
        args: kernel::Fields,
        cx: conductor::ActionCx,
    ) -> kernel::BoxFut<'static, conductor::ActionResult> {
        match cx.engine().registry().get(action) {
            Some(handler) => handler.run(cx, args),
            None => {
                let missing = format!("there is no action called `{action}` there");
                Box::pin(async move { Err(conductor::ActionError::new(missing)) })
            }
        }
    }
}

/// Hands `engine` what does what is sent to another device.
pub fn elsewhere(engine: &conductor::Engine) {
    engine.set_remote(Arc::new(Elsewhere));
}
