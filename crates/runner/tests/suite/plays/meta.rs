//! What a behaviour's meta says as a text could, and what its decisions
//! fill from the run, stopped anywhere and started again: what is done as
//! it is carried over, a version taken where it is, what its instance
//! keeps as it begins, what is said, set and done as it stops and when,
//! handlers on a timer, after a quiet and under a condition, what two
//! handlers each add to what is kept, a child called for each of a list,
//! and a decision that does nothing.

use behaviour::{Hears, Poll, Shipped, Stop, View};
use serde_json::{Map, Value, json};

use super::{asked, said, status};
use crate::anywhere::{Does, Scenario, Seen, anywhere, once, then};
use crate::behaved::{add, gave, meta, setting, staged};
use crate::judged::{by_the_clock, in_any_order};

fn one(key: &str, does: &str, with: Value) -> Value {
    json!({ "key": key, "do": does, "with": with })
}

fn object(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap_or_default()
}

fn entries(value: Value) -> Vec<Value> {
    value.as_array().cloned().unwrap_or_default()
}

fn heard(name: &str, on: &str) -> Hears {
    Hears { name: Some(name.into()), on: on.into(), outside: true, ..Hears::default() }
}

/// Where it began, `begun`; and what each run of a handler does.
fn standing(view: &View, begun: &[Vec<Value>], each: &[Vec<Value>]) -> Value {
    match view.heard.is_null() {
        true => staged(view, begun, json!({ "end": "done" })),
        false => staged(view, each, json!({ "end": "done" })),
    }
}

/// Stays, as it was first applied; at its next version, says and does
/// several things as it is carried over, and hears the first of them.
fn taken(view: &View, next: bool) -> Value {
    let claim = if next { "taken-claimed-again" } else { "taken-claimed" };
    let each = match view.by.as_str() {
        "first" => vec![
            vec![
                json!({ "key": "note", "do": "set", "with": { "heard": "${state.heard + 1}" }, "holes": true }),
            ],
            vec![one("mark", "test.mark", json!({ "key": "taken-heard" }))],
        ],
        _ => vec![vec![one("poke", "noop", json!({}))]],
    };
    standing(view, &[vec![one("claim", "test.mark", json!({ "key": claim }))]], &each)
}

/// Stays: begun once; at its next version taken where it is, with a
/// handler more, and nothing run again.
fn placed(view: &View, next: bool) -> Value {
    let claim = if next { "placed-claimed-again" } else { "placed-claimed" };
    let each = match view.by.as_str() {
        "moved" => vec![vec![one("heard", "test.mark", json!({ "key": "placed-heard" }))]],
        _ => vec![
            vec![one("slow", "test.sleep", json!({ "for": "1m" }))],
            vec![one("mark", "set", json!({ "rounds": if next { 2 } else { 1 } }))],
        ],
    };
    standing(view, &[vec![one("claim", "test.mark", json!({ "key": claim }))]], &each)
}

/// What it keeps as it begins, added to as it goes, from what it kept.
fn counts(view: &View) -> Value {
    let add =
        |key: &str| json!({ "key": key, "do": "set", "with": { "n": "${state.n + 1}" }, "holes": true });
    let stages = [
        vec![add("one")],
        vec![add("two")],
        vec![one("tell", "emit", json!({ "topic": "counts.said", "n": view.kept.get("n") }))],
    ];
    standing(view, &stages, &[])
}

/// Two handlers of one instance each add one to a number it keeps, each
/// worked out when its turn comes.
fn adds_up(view: &View) -> Value {
    let add = json!({ "key": "add", "do": "set", "with": { "n": "${state.n + 1}" }, "holes": true });
    standing(view, &[], &[vec![add]])
}

/// Stays; says, sets and does several things as it is stopped, one only
/// where a condition holds.
fn leaves(view: &View) -> Value {
    standing(view, &[vec![one("begin", "test.mark", json!({ "key": "leaves-began" }))]], &[])
}

/// Starts what leaves, sleeps, stops it and marks; and stays.
fn ender(view: &View) -> Value {
    let begun = [
        vec![one("kid", "start", json!({ "blueprint": "test/leaves-saying", "as": "the-kid" }))],
        vec![one("nap", "test.sleep", json!({ "for": "1m" }))],
        vec![one("enough", "stop", json!({ "instance": "the-kid" }))],
        vec![one("after", "test.mark", json!({ "key": "after-stop" }))],
    ];
    standing(view, &begun, &[])
}

/// Handlers that go by the clock: on a timer, at a time of day, on what an
/// action answers, and on the last of a burst.
fn timed_by(view: &View) -> Value {
    let key = view.by.clone();
    standing(view, &[], &[vec![one(&key, "test.mark", json!({ "key": key }))]])
}

/// Hears what is addressed to it only where it has something in it, by its
/// handler's own condition.
fn heeds(view: &View) -> Value {
    standing(view, &[], &[vec![one("mine", "test.mark", json!({ "key": "mine" }))]])
}

/// Calls something for each of a list, and says what they gave.
fn many(view: &View) -> Value {
    let calls = json!({
        "key": "many", "do": "call", "with": { "blueprint": "test/quick" },
        "each": [{ "with": { "n": 1 } }, { "with": { "n": 2 } }],
    });
    let named = json!({
        "key": "named", "do": "start", "with": { "blueprint": "test/instant" },
        "each": [{ "as": "kid-a" }, { "as": "kid-b" }],
    });
    let gave_all = gave(view, "many").cloned().unwrap_or(Value::Null);
    staged(view, &[vec![calls], vec![named]], json!({ "end": "done", "said": { "many": gave_all } }))
}

/// Has twenty in hand at once, and says what it is shown of each and of
/// itself: which try, how long it took, its instance's name, parent and
/// device, and its run.
fn sees(view: &View) -> Value {
    let twenty: Vec<Value> =
        (0..20).map(|at| one(&format!("m-{at}"), "test.mark", json!({ "key": format!("m-{at}") }))).collect();
    let first = view.done("m-0");
    let said = json!({
        "attempts": first.map(|done| done.attempts),
        "timed": first.is_some_and(|done| done.duration_ms.is_some()),
        "name": view.instance.get("name"),
        "parent": view.instance.get("parent"),
        "device": view.instance.get("device"),
        "run": view.run.get("id"),
        "flow": view.run.get("flow"),
    });
    staged(view, &[twenty], json!({ "end": "done", "said": said }))
}

/// Stays, keeping one; at its next version, carried over and asked as it
/// is, from what it was.
fn asked_carried(view: &View, next: bool) -> Value {
    match (next, view.by.as_str()) {
        (true, "on_update") => {
            let came = format!("from {}", kernel::text::display(&view.was["version"]));
            let stages = [
                vec![one("came", "set", json!({ "came": came }))],
                vec![one("told", "emit", json!({ "topic": "carried.asked", "was": view.was["state"]["n"] }))],
            ];
            staged(view, &stages, json!({ "end": "done" }))
        }
        (_, "") => standing(view, &[vec![one("claim", "set", json!({ "n": 1 }))]], &[]),
        _ => json!({ "end": "done" }),
    }
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    let mut seeing = meta("test/sees", &["test.mark"], &["done"]);
    seeing.most_in_hand = Some(20);
    add(shipped, seeing, sees);
    let mut carrying = meta("test/asked-carried", &[], &["done"]);
    carrying.hears = vec![heard("poke", "asked.poke")];
    add(shipped, carrying.clone(), |view| asked_carried(view, false));
    carrying.version = "2".into();
    (carrying.carried, carrying.asked_as_carried) = (true, true);
    add(shipped, carrying, |view| asked_carried(view, true));
    let mut taking = meta("test/taken", &["test.mark", "test.told"], &["done"]);
    taking.hears = vec![heard("poke", "taken.poke")];
    taking.keeps = object(json!({ "n": 0 }));
    add(shipped, taking.clone(), |view| taken(view, false));
    taking.version = "2".into();
    taking.keeps = object(json!({ "n": 0, "came": "none", "heard": 0 }));
    taking.hears.push(Hears { outside: false, scope: Some("own".into()), ..heard("first", "taken.first") });
    taking.on_update = entries(json!([
        { "do": "emit", "with": { "topic": "taken.first", "n": "${state.n}" } },
        { "do": "set", "with": { "n": "${state.n + 1}" } },
        { "do": "emit", "with": { "topic": "taken.never" }, "when": "state.n > 5" },
        { "do": "test.told", "with": { "key": "taken-told" } },
        { "do": "set", "with": { "came": "from ${was.state.n} to ${state.n}" } },
        { "do": "emit", "with": { "topic": "taken.last", "n": "${state.n}" } },
    ]));
    add(shipped, taking, |view| taken(view, true));
    let mut placing = meta("test/placed", &["test.mark", "test.sleep"], &["done"]);
    placing.hears = vec![heard("poke", "placed.poke")];
    add(shipped, placing.clone(), |view| placed(view, false));
    placing.version = "2".into();
    placing.in_place = true;
    placing.hears.push(heard("moved", "placed.moved"));
    add(shipped, placing, |view| placed(view, true));
    let mut counting = meta("test/counts", &[], &["done"]);
    counting.takes = vec![setting("start", "number", json!(40))];
    counting.keeps = object(json!({ "n": "${params.start}", "word": "none" }));
    counting.hears = vec![heard("poke", "counts.poke")];
    add(shipped, counting, counts);
    let mut adding = meta("test/adds-up", &[], &["done"]);
    adding.keeps = object(json!({ "n": 0 }));
    adding.hears = vec![heard("one", "adds.go"), heard("two", "adds.go")];
    add(shipped, adding, adds_up);
    let mut leaving = meta("test/leaves-saying", &["test.mark", "test.told"], &["done"]);
    leaving.keeps = object(json!({ "n": 0 }));
    leaving.hears = vec![heard("poke", "leaves.poke")];
    let stop = |does: &str, with: Value, when: Option<&str>| Stop {
        does: does.into(),
        with: object(with),
        when: when.map(str::to_string),
    };
    leaving.stops = vec![
        stop("emit", json!({ "topic": "leaves.going", "n": "${state.n}" }), None),
        stop("emit", json!({ "topic": "leaves.never" }), Some("state.n > 5")),
        stop("test.told", json!({ "key": "leaves-first" }), None),
        stop("set", json!({ "n": "${state.n + 1}" }), None),
        stop("emit", json!({ "topic": "leaves.gone", "n": "${state.n}" }), None),
        stop("test.told", json!({ "key": "leaves-last" }), None),
    ];
    add(shipped, leaving, leaves);
    let mut ending = meta("test/ender-saying", &["test.sleep", "test.mark", "test.told"], &["done"]);
    ending.hears = vec![heard("poke", "ender.poke")];
    ending.stops = vec![
        stop("emit", json!({ "topic": "ender.going" }), None),
        stop("test.told", json!({ "key": "ender-first" }), None),
        stop("emit", json!({ "topic": "ender.gone" }), None),
    ];
    add(shipped, ending, ender);
    let mut timing = meta("test/timed-by", &["test.mark", "test.echo"], &["done"]);
    let poll = Poll { every: "1m".into(), does: "test.echo".into(), with: object(json!({ "v": 1 })) };
    timing.hears = vec![
        Hears { at: Some("00:02 UTC".into()), ..heard("struck", "") },
        Hears { every: Some("1m".into()), ..heard("beat", "") },
        Hears { poll: Some(poll), ..heard("moved", "") },
        Hears { debounce: Some("30s".into()), ..heard("settled", "file.changed") },
    ];
    add(shipped, timing, timed_by);
    let mut heeding = meta("test/heeds", &["test.mark"], &["done"]);
    heeding.hears = vec![Hears {
        matches: object(json!({ "id": "a" })),
        when: Some("event.data.n > 0".into()),
        ..heard("mine", "thing.happened")
    }];
    add(shipped, heeding, heeds);
    add(shipped, meta("test/many", &[], &["done"]), many);
}

#[tokio::test]
async fn what_is_said_and_done_as_a_behaviour_is_carried_over_is_said_and_done_once_wherever_the_conductor_is_stopped()
 {
    let taking = Scenario::of("taken", "behaviour:test/taken@1")
        .and(then(Does::Apply("behaviour:test/taken@2", json!({}))));
    let found = anywhere(taking).await;
    let state = &found.usual["instances"]["test/taken@2[test/taken]"]["state"];
    assert_eq!(state, &json!({ "n": 1, "came": "from 0 to 1", "heard": 1 }), "{}", found.usual);
    let counts = (said(&found, "taken.first"), said(&found, "taken.last"), said(&found, "taken.never"));
    assert_eq!(counts, (1, 1, 0), "{}", found.usual);
    assert_eq!(asked(&found, "mark:test.mark"), 1, "what it said first was heard by the handler it brought");
    found.held();
}

#[tokio::test]
async fn a_version_taken_where_an_instance_is_runs_nothing_again_wherever_the_conductor_is_stopped() {
    let placing = Scenario::of("placed", "behaviour:test/placed@1")
        .and(then(Does::Say("placed.poke", json!({ "act": 1 }))))
        .and(once(
            |seen: &Seen| seen.of_step("step.started", "slow") > 0,
            Does::Apply("behaviour:test/placed@2", json!({})),
        ))
        .and(once(
            |seen: &Seen| seen.said("instance.updated") > 0,
            Does::Say("placed.moved", json!({ "act": 2 })),
        ))
        .over("3m", "1m");
    let found = anywhere(placing).await;
    let instance = &found.usual["instances"]["test/placed@2[test/placed]"];
    assert_eq!(
        instance["state"],
        json!({ "rounds": 1 }),
        "the run under way ended on the version it began with: {}",
        found.usual
    );
    assert_eq!(asked(&found, "claim:test.mark"), 1, "its steps were not run again: {}", found.usual);
    assert_eq!(
        asked(&found, "heard:test.mark"),
        1,
        "the handler the next version brought heard: {}",
        found.usual
    );
    found.held();
}

#[tokio::test]
async fn what_an_instance_keeps_as_it_begins_and_adds_to_is_kept_once_wherever_the_conductor_is_stopped() {
    let found = anywhere(Scenario::of("counts", "behaviour:test/counts@1")).await;
    let state = &found.usual["instances"]["test/counts@1[test/counts]"]["state"];
    assert_eq!(state, &json!({ "n": 42, "word": "none" }), "{}", found.usual);
    assert_eq!(said(&found, "counts.said"), 1);
    found.held();
}

#[tokio::test]
async fn two_handlers_that_each_add_one_add_once_each_wherever_the_conductor_is_stopped() {
    let adding = Scenario::of("adds", "behaviour:test/adds-up@1")
        .and(then(Does::Say("adds.go", json!({ "act": 1 }))))
        .and(then(Does::Say("adds.go", json!({ "act": 2 }))))
        .judged(in_any_order);
    let found = anywhere(adding).await;
    assert_eq!(
        found.usual["instances"]["test/adds-up@1[test/adds-up]"]["state"],
        json!({ "n": 4 }),
        "{}",
        found.usual
    );
    found.held();
}

#[tokio::test]
async fn what_is_said_set_and_done_as_something_stops_is_done_once_wherever_the_conductor_is_stopped() {
    let ending = Scenario::of("ender", "behaviour:test/ender-saying@1").over("2m", "1m").and(once(
        |seen: &Seen| seen.of_step("step.finished", "after") > 0,
        Does::Stop("test/ender-saying@1"),
    ));
    let found = anywhere(ending).await;
    let kid = "test/ender-saying@1[test/ender-saying] > test/leaves-saying@1[the-kid]";
    assert_eq!(status(&found, kid), "stopped", "{}", found.usual);
    assert_eq!(status(&found, "test/ender-saying@1[test/ender-saying]"), "stopped");
    let leaves = (said(&found, "leaves.going"), said(&found, "leaves.gone"), said(&found, "leaves.never"));
    assert_eq!(leaves, (1, 1, 0), "{}", found.usual);
    assert_eq!((said(&found, "ender.going"), said(&found, "ender.gone")), (1, 1));
    found.held();
}

#[tokio::test]
async fn handlers_that_go_by_the_clock_go_on_firing_wherever_the_conductor_is_stopped() {
    let changed = |act: u64| then(Does::Say("file.changed", json!({ "act": act })));
    let timing = Scenario::of("timed", "behaviour:test/timed-by@1")
        .and(changed(1))
        .and(changed(2))
        .over("4m", "30s")
        .judged(by_the_clock);
    let found = anywhere(timing).await;
    assert!(asked(&found, "beat:test.mark") >= 3, "{}", found.usual);
    // Asked every minute over four: the judge holds each stopped play to
    // the one with nothing in its way, and this holds that one.
    assert!(asked(&found, ":test.echo") >= 3, "{}", found.usual);
    assert_eq!(asked(&found, "settled:test.mark"), 1, "a burst is one run: {}", found.usual);
    assert_eq!(asked(&found, "struck:test.mark"), 1, "a time of day is fired for once: {}", found.usual);
    found.held();
}

#[tokio::test]
async fn a_handler_begins_nothing_for_what_its_condition_does_not_hold_of_wherever_the_conductor_is_stopped()
{
    let happened =
        |act: u64, n: u64| then(Does::Say("thing.happened", json!({ "act": act, "id": "a", "n": n })));
    let heeding = Scenario::of("heeds", "behaviour:test/heeds@1")
        .and(happened(1, 1))
        .and(happened(2, 0))
        .and(happened(3, 2));
    let found = anywhere(heeding).await;
    assert_eq!(asked(&found, "mine:test.mark"), 2, "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn something_called_and_started_for_each_of_a_list_is_called_once_each_wherever_the_conductor_is_stopped()
 {
    let found = anywhere(
        Scenario::of("many", "behaviour:test/many@1").over("4m", "1m").judged(crate::judged::rested),
    )
    .await;
    let run = &found.usual["runs"]["test/many@1[test/many]"]["main"][0];
    let doubled: Vec<Value> =
        run["outputs"]["many"].as_array().into_iter().flatten().map(|one| one["doubled"].clone()).collect();
    assert_eq!(doubled, [json!(2), json!(4)], "{}", found.usual);
    for kid in ["kid-a", "kid-b"] {
        let path = format!("test/many@1[test/many] > test/instant@1[{kid}]");
        assert!(found.usual["instances"].get(&path).is_some(), "{kid}: {}", found.usual);
    }
    found.held();
}

#[tokio::test]
async fn more_in_hand_than_the_usual_and_what_a_behaviour_is_shown_of_its_run_hold_wherever_the_conductor_is_stopped()
 {
    let found = anywhere(Scenario::of("sees", "behaviour:test/sees@1")).await;
    let run = &found.usual["runs"]["test/sees@1[test/sees]"]["main"][0];
    let shown = json!({
        "attempts": 1, "timed": true, "name": "test/sees@1", "parent": null, "device": "test-device",
        "run": "<a run>", "flow": "main",
    });
    assert_eq!(run["outputs"], shown, "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn a_behaviour_asked_as_it_is_carried_over_is_shown_what_it_was_once_wherever_the_conductor_is_stopped()
{
    let carrying = Scenario::of("asked-carried", "behaviour:test/asked-carried@1")
        .and(then(Does::Apply("behaviour:test/asked-carried@2", json!({}))));
    let found = anywhere(carrying).await;
    let state = &found.usual["instances"]["test/asked-carried@2[test/asked-carried]"]["state"];
    assert_eq!(state, &json!({ "n": 1, "came": "from 1" }), "{}", found.usual);
    assert_eq!(said(&found, "carried.asked"), 1, "{}", found.usual);
    found.held();
}
