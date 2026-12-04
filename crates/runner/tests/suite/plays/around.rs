//! What a decision says beside its action, as a text's step could,
//! stopped anywhere and started again: what is done as its step starts,
//! goes well, fails, runs out of time and ends; its retries; the rules
//! that watch it; a step done again from its start; one passed over by its
//! own condition; a run ended by a decision, inside a list or not; and
//! what a run does as it goes well, fails and ends.

use behaviour::{Hears, Shipped, View};
use serde_json::{Value, json};

use super::{asked, said, status};
use crate::anywhere::{Does, Scenario, anywhere, then};
use crate::behaved::{add, meta, setting, staged};
use crate::judged::{opened_once, waited_once, watched};

fn one(key: &str, does: &str, with: Value) -> Value {
    json!({ "key": key, "do": does, "with": with })
}

/// `decision` with `more` said beside it.
fn with(mut decision: Value, more: Value) -> Value {
    if let (Value::Object(decision), Value::Object(more)) = (&mut decision, more) {
        decision.extend(more);
    }
    decision
}

fn entry(does: &str, with: Value) -> Value {
    json!({ "do": does, "with": with })
}

fn listed(entries: Value) -> Vec<Value> {
    entries.as_array().cloned().unwrap_or_default()
}

/// What is done as a step starts, goes well, fails and ends, and as the
/// run goes well, fails and ends.
fn hooked(view: &View) -> Value {
    let work = with(
        one("work", "test.mark", json!({ "key": "work" })),
        json!({
            "on_start": [entry("test.mark", json!({ "key": "work-started" }))],
            "on_success": [entry("emit", json!({ "topic": "work.done" }))],
            "on_finish": [entry("test.mark", json!({ "key": "work-ended" }))],
        }),
    );
    let bad = with(
        one("bad", "test.fails", json!({ "message": "no" })),
        json!({ "on_fail": [
            { "do": "test.mark", "with": { "key": "bad-failed" }, "when": "self.error == \"no\"" },
            entry("emit", json!({ "topic": "bad.failed" })),
        ] }),
    );
    staged(view, &[vec![work], vec![bad]], json!({ "end": "done" }))
}

/// Marks, ends its run as `how` says, and never comes to what is after.
fn ends(view: &View, how: &str) -> Value {
    let stages = [
        vec![one("check", "test.mark", json!({ "key": "check" }))],
        vec![one("stop", "end", json!({ "status": how, "reason": "nothing to do" }))],
        vec![one("ship", "test.mark", json!({ "key": "never" }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Decisions done as one, and a run ended from inside them.
fn tasked(view: &View) -> Value {
    let build = json!({
        "key": "build", "do": "each", "labels": { "sort": "plain" }, "measure": "tasked.build",
        "each": [[
            one("compile", "test.echo", json!({ "artifact": "app" })),
            one("nap", "wait", json!({ "for": "30s" })),
            one("test", "test.echo", json!({ "tested": "app" })),
        ]],
    });
    let early = json!({
        "key": "early", "do": "each",
        "each": [[
            one("check", "test.mark", json!({ "key": "check" })),
            one("stop", "end", json!({ "status": "ok", "reason": "nothing to ship" })),
            one("never", "test.mark", json!({ "key": "never" })),
        ]],
    });
    let stages = [vec![build], vec![early], vec![one("ship", "test.mark", json!({ "key": "never" }))]];
    staged(view, &stages, json!({ "end": "done" }))
}

/// A step tried again, and one that runs out of time.
fn tries(view: &View) -> Value {
    let work = with(
        one("work", "test.until", json!({ "key": "tries", "times": 3 })),
        json!({ "retry": { "max": 3, "backoff": "10s", "factor": 2, "max_backoff": "1m" } }),
    );
    let slow = with(
        one("slow", "test.sleep", json!({ "for": "10m" })),
        json!({ "timeout": "1m", "on_timeout": [entry("test.mark", json!({ "key": "timed-out" }))] }),
    );
    let failed = view.done("slow").and_then(|done| done.why.clone()).is_some();
    let stages = [vec![work], vec![slow], vec![one("after", "test.echo", json!({ "slow_failed": failed }))]];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Rules looked at while a step runs, which ends between two firings of
/// the one that fires every minute. The step takes two and a half
/// minutes, and not three: a rule that is due in the instant its step
/// ends has no order with that ending, and only a test's clock makes the
/// two fall together.
fn watches(view: &View) -> Value {
    let work = with(
        one("work", "test.speak", json!({ "lines": ["starting", "error: disk"], "for": "150s" })),
        json!({ "watch": [
            { "after": "1m", "emit": { "topic": "watched.slow" } },
            { "every": "1m", "do": "test.mark", "with": { "key": "beats" } },
            { "log": "error:", "emit": { "topic": "watched.error" } },
            { "after": "10m", "fail": true, "do": "test.mark", "with": { "key": "too-long" } },
            { "after": "1m", "when": "params.loud", "do": "test.mark", "with": { "key": "loud" } },
        ] }),
    );
    staged(view, &[vec![work]], json!({ "end": "done" }))
}

/// A wait done as a step fails and as one starts, around actions of
/// their own.
fn waited(view: &View) -> Value {
    let before = with(
        one("before", "test.until", json!({ "key": "waited", "times": 2 })),
        json!({ "on_fail": [entry("wait", json!({ "for": "30s" })), entry("retry", json!({}))] }),
    );
    let door = with(
        one("door", "test.gate", json!({ "name": "door" })),
        json!({ "must": true, "on_start": [entry("wait", json!({ "for": "30s" }))] }),
    );
    let stages = [vec![before], vec![door], vec![one("after", "test.mark", json!({ "key": "after" }))]];
    staged(view, &stages, json!({ "end": "done" }))
}

/// A step whose action is not safe to do twice, said to be done again
/// from its start.
fn done_again(view: &View) -> Value {
    let stages = [
        vec![one("before", "test.mark", json!({ "key": "before" }))],
        vec![with(one("door", "test.gate", json!({ "name": "door" })), json!({ "again": true }))],
        vec![one("after", "test.mark", json!({ "key": "after" }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Steps passed over by their own conditions, before, between and after
/// steps that run.
fn passed(view: &View) -> Value {
    let never = |key: &str, when: &str| {
        with(one(key, "test.mark", json!({ "key": "never" })), json!({ "when": when }))
    };
    let stages = [
        vec![never("before", "false")],
        vec![one("one", "test.mark", json!({ "key": "one" }))],
        vec![never("between", "state.marked == \"two\"")],
        vec![one("two", "test.mark", json!({ "key": "two" }))],
        vec![never("after", "params.never")],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// A step whose action cannot be done twice, with things done as it starts
/// that take a while.
fn opens(view: &View) -> Value {
    let door = with(
        one("door", "test.gate", json!({ "name": "door" })),
        json!({ "must": true, "on_start": [
            entry("emit", json!({ "topic": "opens.starting", "at": "first" })),
            entry("test.sleep", json!({ "for": "1m" })),
            entry("test.mark", json!({ "key": "door-starting" })),
            entry("emit", json!({ "topic": "opens.starting", "at": "last" })),
        ] }),
    );
    let stages = [
        vec![one("before", "test.mark", json!({ "key": "before" }))],
        vec![door],
        vec![one("after", "test.mark", json!({ "key": "after" }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// A step that says an event, with the same event said as it starts and
/// when it has gone well; and one for each of a list with one said as it
/// starts; and what hears them.
fn heralds(view: &View) -> Value {
    match view.by.as_str() {
        "" => json!({ "end": "done" }),
        "heard" => staged(
            view,
            &[vec![one("which", "test.echo", json!({ "by": view.heard["data"]["by"] }))]],
            json!({ "end": "done" }),
        ),
        _ => {
            let tell = with(
                one("tell", "emit", json!({ "topic": "heralds.told", "by": "step" })),
                json!({
                    "on_start": [
                        entry("emit", json!({ "topic": "heralds.told", "by": "start" })),
                        entry("test.mark", json!({ "key": "tell-starting" })),
                    ],
                    "on_success": [entry("emit", json!({ "topic": "heralds.told", "by": "end" }))],
                }),
            );
            let each = with(
                one("each", "emit", json!({ "topic": "heralds.each" })),
                json!({
                    "each": [{ "of": "a" }, { "of": "b" }],
                    "on_start": [entry("emit", json!({ "topic": "heralds.each", "of": "start" }))],
                }),
            );
            let stages = [vec![tell], vec![each], vec![one("after", "test.mark", json!({ "key": "after" }))]];
            staged(view, &stages, json!({ "end": "done" }))
        }
    }
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    let mut hooking = meta("test/hooked", &["test.mark", "test.fails", "test.sleep"], &["done"]);
    hooking.on_success = listed(json!([
        entry("test.sleep", json!({ "for": "1m" })),
        entry("test.mark", json!({ "key": "went-well" })),
        { "do": "test.mark", "with": { "key": "went-well-and-badly" }, "when": "run.status == \"failed\"" },
    ]));
    hooking.on_fail = listed(json!([entry("test.mark", json!({ "key": "went-badly" }))]));
    hooking.on_finish =
        listed(json!([entry("emit", json!({ "topic": "hooked.over", "how": "${run.status}" }))]));
    add(shipped, hooking, hooked);
    for (name, next) in [
        ("test/ended-well", (|view: &View| ends(view, "ok")) as fn(&View) -> Value),
        ("test/ended-badly", |view: &View| ends(view, "failed")),
    ] {
        let mut ending = meta(name, &["test.mark", "test.sleep"], &["done"]);
        ending.on_success = listed(json!([entry("test.mark", json!({ "key": "went-well" }))]));
        ending.on_fail = listed(json!([entry("test.mark", json!({ "key": "went-badly" }))]));
        ending.on_finish = listed(json!([
            entry("test.sleep", json!({ "for": "1m" })),
            entry("emit", json!({ "topic": "ended.over", "how": "${run.status}" })),
        ]));
        add(shipped, ending, next);
    }
    let mut tasking = meta("test/tasked-ends", &["test.echo", "test.mark", "test.sleep"], &["done"]);
    tasking.on_finish = listed(json!([
        entry("test.sleep", json!({ "for": "1m" })),
        entry("test.mark", json!({ "key": "finished" })),
    ]));
    add(shipped, tasking, tasked);
    add(
        shipped,
        meta("test/tries", &["test.until", "test.sleep", "test.mark", "test.echo"], &["done"]),
        tries,
    );
    let mut watching = meta("test/watched-by", &["test.speak", "test.mark"], &["done"]);
    watching.takes = vec![setting("loud", "flag", json!(false))];
    add(shipped, watching, watches);
    add(shipped, meta("test/waited", &["test.until", "test.gate", "test.mark"], &["done"]), waited);
    add(shipped, meta("test/done-again", &["test.mark", "test.gate"], &["done"]), done_again);
    let mut passing = meta("test/passed", &["test.mark"], &["done"]);
    passing.takes = vec![setting("never", "flag", json!(false))];
    add(shipped, passing, passed);
    add(shipped, meta("test/opens", &["test.mark", "test.gate", "test.sleep"], &["done"]), opens);
    let mut heralding = meta("test/heralds", &["test.mark", "test.echo"], &["done"]);
    heralding.hears = vec![
        Hears { name: Some("go".into()), on: "heralds.go".into(), outside: true, ..Hears::default() },
        Hears {
            name: Some("heard".into()),
            on: "heralds.told".into(),
            scope: Some("own".into()),
            ..Hears::default()
        },
    ];
    add(shipped, heralding, heralds);
}

#[tokio::test]
async fn what_is_done_as_steps_start_and_end_and_as_a_run_ends_is_done_once_wherever_the_conductor_is_stopped()
 {
    let found = anywhere(Scenario::of("hooked", "behaviour:test/hooked@1").over("2m", "1m")).await;
    assert_eq!(
        (said(&found, "work.done"), said(&found, "bad.failed"), said(&found, "hooked.over")),
        (1, 1, 1),
        "{}",
        found.usual
    );
    let status = &found.usual["instances"]["test/hooked@1[test/hooked]"]["status"];
    assert_eq!(status, "done", "a step let fail fails no run: {}", found.usual);
    found.held();
}

#[tokio::test]
async fn a_run_a_decision_ended_stays_ended_as_it_was_wherever_the_conductor_is_stopped() {
    for (name, source, came) in [
        ("ended-well", "behaviour:test/ended-well@1", "done"),
        ("ended-badly", "behaviour:test/ended-badly@1", "failed"),
    ] {
        let found = anywhere(Scenario::of(name, source).over("2m", "1m")).await;
        let instance = format!("test/{name}@1[test/{name}]");
        assert_eq!(status(&found, &instance), came, "{name}: {}", found.usual);
        assert_eq!(asked(&found, "ship:test.mark"), 0, "{}", found.usual);
        assert_eq!(said(&found, "ended.over"), 1, "{}", found.usual);
        found.held();
    }
}

#[tokio::test]
async fn decisions_done_as_one_and_a_run_ended_inside_them_hold_wherever_the_conductor_is_stopped() {
    let found = anywhere(Scenario::of("tasked", "behaviour:test/tasked-ends@1").over("2m", "1m")).await;
    assert_eq!(asked(&found, "ship:test.mark"), 0, "{}", found.usual);
    assert_eq!(asked(&found, "early.never:test.mark"), 0, "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn a_step_tried_again_and_one_out_of_time_end_the_same_wherever_the_conductor_is_stopped() {
    let found = anywhere(Scenario::of("tries", "behaviour:test/tries@1").over("5m", "10s")).await;
    let run = &found.usual["runs"]["test/tries@1[test/tries]"]["main"][0];
    assert_eq!(run["steps"]["work"]["status"], "ok", "{}", found.usual);
    assert_eq!(run["steps"]["slow"]["status"], "failed", "{}", found.usual);
    assert_eq!(asked(&found, "slow:test.mark (on_timeout 0)"), 1, "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn a_step_that_is_watched_ends_the_same_wherever_the_conductor_is_stopped() {
    let found =
        anywhere(Scenario::of("watched", "behaviour:test/watched-by@1").over("5m", "30s").judged(watched))
            .await;
    assert_eq!((said(&found, "watched.slow"), said(&found, "watched.error")), (1, 1), "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn a_wait_done_around_a_step_keeps_no_place_for_the_steps_action_wherever_the_conductor_is_stopped() {
    let found =
        anywhere(Scenario::of("waited", "behaviour:test/waited@1").over("3m", "10s").judged(waited_once))
            .await;
    let run = &found.usual["runs"]["test/waited@1[test/waited]"]["main"][0];
    assert_eq!(run["steps"]["door"]["status"], "ok", "{}", found.usual);
    assert_eq!(
        (asked(&found, "door:test.gate"), asked(&found, "after:test.mark")),
        (1, 1),
        "{}",
        found.usual
    );
    found.held();
}

/// Whether the step `door` was taken up after a stop and its action
/// begun again there: it says it reached its gate after it was taken up.
fn asked_again_from_its_start(kept: &[kernel::Event]) -> bool {
    let of_door = |event: &kernel::Event| event.source.step.as_deref() == Some("door");
    let Some(taken_up) = kept
        .iter()
        .position(|event| event.topic == "step.started" && of_door(event) && event.data["resumed"] == true)
    else {
        return false;
    };
    kept[taken_up..].iter().any(|event| event.topic == "test.reached" && of_door(event))
}

#[tokio::test]
async fn a_step_said_to_be_done_again_is_done_from_its_start_wherever_the_conductor_is_stopped() {
    let found =
        anywhere(Scenario::of("done-again", "behaviour:test/done-again@1").there(asked_again_from_its_start))
            .await;
    assert_eq!(status(&found, "test/done-again@1[test/done-again]"), "done", "{}", found.usual);
    assert_eq!(asked(&found, "after:test.mark"), 1);
    found.held();
    assert!(
        found.noted > 0,
        "done-again: in no play was the step taken up and its action asked again from its start"
    );
}

#[tokio::test]
async fn steps_passed_over_by_their_own_conditions_stay_passed_over_wherever_the_conductor_is_stopped() {
    let found = anywhere(Scenario::of("passed", "behaviour:test/passed@1")).await;
    let run = &found.usual["runs"]["test/passed@1[test/passed]"]["main"][0];
    for key in ["before", "between", "after"] {
        assert_eq!(run["steps"][key]["status"], "skipped", "{key}: {}", found.usual);
    }
    assert_eq!(asked(&found, "one:test.mark") + asked(&found, "two:test.mark"), 2);
    found.held();
}

#[tokio::test]
async fn a_step_stopped_in_what_is_done_as_it_starts_is_not_refused_as_done_again() {
    let found =
        anywhere(Scenario::of("opens", "behaviour:test/opens@1").over("3m", "30s").judged(opened_once)).await;
    let counts =
        (asked(&found, "door:test.gate"), asked(&found, "after:test.mark"), said(&found, "opens.starting"));
    assert_eq!(counts, (1, 1, 2), "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn an_event_a_step_says_beside_one_said_as_it_starts_is_said_once_wherever_the_conductor_is_stopped() {
    let heralding = Scenario::of("heralds", "behaviour:test/heralds@1")
        .and(then(Does::Say("heralds.go", json!({ "act": 1 }))));
    let found = anywhere(heralding).await;
    assert_eq!((said(&found, "heralds.told"), said(&found, "heralds.each")), (3, 3), "{}", found.usual);
    assert_eq!(asked(&found, "which:test.echo"), 3, "{}", found.usual);
    found.held();
}
