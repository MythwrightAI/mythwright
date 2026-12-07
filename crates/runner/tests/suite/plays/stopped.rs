//! What is stopped, and what is done as something stops, fails or is
//! carried over, stopped anywhere and started again: a child stopped by a
//! decision and its parent from outside, each doing what it does as it
//! stops; one that stops itself in a step of its own; one stopped by name
//! that need not be there, and one left be by what it says of itself; a
//! handler's run cut by a stop; what a run does as it fails; what could
//! not be done around a step, heard; a run its instance's next version no
//! longer has; and a child started again at its next version, carried over.

use behaviour::{Hears, Shipped, Stop, View};
use serde_json::{Map, Value, json};

use super::{asked, said, status};
use crate::anywhere::{Does, Scenario, Seen, anywhere, once, then};
use crate::behaved::{add, meta, setting, staged};
use crate::judged::{left_behind, stopped_itself};

fn one(key: &str, does: &str, with: Value) -> Value {
    json!({ "key": key, "do": does, "with": with })
}

fn object(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap_or_default()
}

fn heard(name: &str, on: &str) -> Hears {
    Hears { name: Some(name.into()), on: on.into(), outside: true, ..Hears::default() }
}

fn stop(does: &str, with: Value) -> Stop {
    Stop { does: does.into(), with: object(with), when: None }
}

/// Where it began, `begun`; and what each run of a handler does.
fn standing(view: &View, begun: &[Vec<Value>], each: &[Vec<Value>]) -> Value {
    match view.heard.is_null() {
        true => staged(view, begun, json!({ "end": "done" })),
        false => staged(view, each, json!({ "end": "done" })),
    }
}

/// Starts what stays, sleeps, stops it, and marks; and stays.
fn ender(view: &View) -> Value {
    let begun = [
        vec![one(
            "kid",
            "start",
            json!({ "blueprint": "test/leaves", "as": "the-kid", "with": { "word": "kid" } }),
        )],
        vec![one("nap", "test.sleep", json!({ "for": "1m" }))],
        vec![one("enough", "stop", json!({ "instance": "the-kid" }))],
        vec![one("after", "test.mark", json!({ "key": "after-stop" }))],
    ];
    standing(view, &begun, &[])
}

/// Marks as it begins, and stays.
fn leaves(view: &View) -> Value {
    standing(view, &[vec![one("begin", "test.mark", json!({ "key": "leaves-began" }))]], &[])
}

/// Starts two that stay, and stops them by name, one where it may no
/// longer be there; and stays.
fn stopper(view: &View) -> Value {
    let start = |key: &str| {
        one(key, "start", json!({ "blueprint": "test/leaves", "as": key, "with": { "word": key } }))
    };
    let begun = [
        vec![start("the-kid"), start("the-other")],
        vec![one("nap", "test.sleep", json!({ "for": "1m" }))],
        vec![one("enough", "stop", json!({ "instance": "the-kid" }))],
        vec![one("also", "stop", json!({ "instance": "the-other", "missing_ok": true }))],
        vec![one("gone", "stop", json!({ "instance": "the-never", "missing_ok": true }))],
        vec![one("after", "test.mark", json!({ "key": "after-stop" }))],
    ];
    standing(view, &begun, &[])
}

/// Starts two that stay, and stops each by name unless it says what
/// leaves it be: the first does, the second does not; and stays.
fn spares(view: &View) -> Value {
    let start = |key: &str| {
        one(key, "start", json!({ "blueprint": "test/leaves", "as": key, "with": { "word": key } }))
    };
    let unless = |kid: &str| {
        let with =
            json!({ "instance": kid, "missing_ok": true, "unless": { "param": "word", "is": "the-kid" } });
        one(&format!("stop-{kid}"), "stop", with)
    };
    let begun = [
        vec![start("the-kid"), start("the-other")],
        vec![one("nap", "test.sleep", json!({ "for": "1m" }))],
        vec![unless("the-kid")],
        vec![unless("the-other")],
        vec![one("after", "test.mark", json!({ "key": "after-stop" }))],
    ];
    standing(view, &begun, &[])
}

/// Stays; and for each `ward.go` sleeps long and then marks.
fn ward(view: &View) -> Value {
    let each = [
        vec![one("long", "test.sleep", json!({ "for": "10m" }))],
        vec![one("after", "test.mark", json!({ "key": "ward-went-on" }))],
    ];
    standing(view, &[vec![one("begin", "test.mark", json!({ "key": "ward-began" }))]], &each)
}

/// Starts what stays, and as it is told to end stops that, while it is at
/// work, and marks.
fn wards(view: &View) -> Value {
    let each = [
        vec![one("enough", "stop", json!({ "instance": "the-kid" }))],
        vec![one("after", "test.mark", json!({ "key": "wards-ended" }))],
    ];
    standing(view, &[vec![one("kid", "start", json!({ "blueprint": "test/ward", "as": "the-kid" }))]], &each)
}

/// Marks as it begins, and stays; told to quit, stops itself in a step of
/// its own, which cannot wait for that stop (it cuts the step's run), and
/// marks nothing after it.
fn quits(view: &View) -> Value {
    let each = [vec![one("quit", "stop", json!({}))]];
    standing(view, &[vec![one("begin", "test.mark", json!({ "key": "quits-began" }))]], &each)
}

/// Fails, and has what it does as its run fails done.
fn falters(view: &View) -> Value {
    let mut bad = one("bad", "test.fails", json!({ "message": "it could not" }));
    bad["must"] = json!(true);
    staged(
        view,
        &[vec![one("first", "test.mark", json!({ "key": "first" }))], vec![bad]],
        json!({ "end": "done" }),
    )
}

/// Passes over, for one of three, what it does for each; and stays.
fn frets(view: &View) -> Value {
    let item = |at: u64| {
        let mut decisions = vec![one("mark", "test.mark", json!({ "key": format!("fret-{at}") }))];
        if at != 1 {
            decisions.push(one("told", "test.mark", json!({ "key": format!("fret-told-{at}") })));
        }
        Value::Array(decisions)
    };
    let each = json!({ "key": "items", "do": "each", "each": (0..3).map(item).collect::<Vec<_>>() });
    standing(view, &[vec![each]], &[])
}

/// Hears each step passed over, and each thing done around a step that
/// could not be done.
fn listener(view: &View) -> Value {
    let key = format!("heard-{}", view.by);
    standing(view, &[], &[vec![one("heard", "test.mark", json!({ "key": key }))]])
}

/// Stays; and for each `drops.go`, by the row, sleeps and then marks.
fn drops(view: &View) -> Value {
    let each = [
        vec![one("slow", "test.sleep", json!({ "for": "1m" }))],
        vec![one("mark", "test.mark", json!({ "key": "drops-worked" }))],
    ];
    standing(view, &[vec![one("begin", "test.mark", json!({ "key": "drops-began" }))]], &each)
}

/// Stays: its next version, carried over where it is, has no `work`.
fn dropped(view: &View) -> Value {
    standing(view, &[vec![one("begin", "test.mark", json!({ "key": "drops-began-again" }))]], &[])
}

/// Starts what stays; and as it is told it moved, starts it again at its
/// next version, and marks.
fn sender(view: &View) -> Value {
    let named = |version: &str| json!({ "blueprint": format!("test/stays@{version}"), "as": "the-one" });
    let each = [
        vec![one("again", "start", named("2"))],
        vec![one("after", "test.mark", json!({ "key": "sender-went-on" }))],
    ];
    standing(view, &[vec![one("begin", "start", named("1"))]], &each)
}

/// Stays; marks as it begins, and as it is poked sleeps and sets how far
/// it came. Its next version is carried over and hears that its sender
/// moved.
fn stays(view: &View) -> Value {
    let each = [
        vec![one("slow", "test.sleep", json!({ "for": "1m" }))],
        vec![one("mark", "set", json!({ "rounds": 1 }))],
    ];
    standing(view, &[vec![one("claim", "test.mark", json!({ "key": "stays-claimed" }))]], &each)
}

/// The same at its next version: it sets two where the one before set one.
fn stays_next(view: &View) -> Value {
    let each = match view.by.as_str() {
        "moved" => vec![vec![one("heard", "test.mark", json!({ "key": "stays-heard" }))]],
        _ => vec![
            vec![one("slow", "test.sleep", json!({ "for": "1m" }))],
            vec![one("mark", "set", json!({ "rounds": 2 }))],
        ],
    };
    standing(view, &[vec![one("claim", "test.mark", json!({ "key": "stays-claimed-again" }))]], &each)
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    let mut ending = meta("test/ender", &["test.sleep", "test.mark", "test.told"], &["done"]);
    ending.hears = vec![heard("poke", "ender.poke")];
    ending.stops = vec![
        stop("test.told", json!({ "key": "ender-first" })),
        stop("test.mark", json!({ "key": "ender-last" })),
    ];
    add(shipped, ending, ender);
    let mut leaving = meta("test/leaves", &["test.mark", "test.told"], &["done"]);
    leaving.takes = vec![setting("word", "text", json!("leaves"))];
    leaving.hears = vec![heard("poke", "leaves.poke")];
    leaving.stops = vec![
        stop("test.told", json!({ "key": "${params.word}-first" })),
        stop("test.mark", json!({ "key": "${params.word}-last" })),
    ];
    add(shipped, leaving, leaves);
    let mut stopping = meta("test/stopper", &["test.sleep", "test.mark"], &["done"]);
    stopping.hears = vec![heard("poke", "stopper.poke")];
    add(shipped, stopping, stopper);
    let mut sparing = meta("test/spares", &["test.sleep", "test.mark"], &["done"]);
    sparing.hears = vec![heard("poke", "spares.poke")];
    add(shipped, sparing, spares);
    let mut warded = meta("test/ward", &["test.mark", "test.sleep"], &["done"]);
    warded.hears = vec![heard("go", "ward.go")];
    add(shipped, warded, ward);
    let mut warding = meta("test/wards", &["test.mark"], &["done"]);
    warding.hears = vec![heard("end", "wards.end")];
    add(shipped, warding, wards);
    let mut quitting = meta("test/quits", &["test.mark"], &["done"]);
    quitting.hears = vec![heard("told", "quits.told")];
    add(shipped, quitting, quits);
    let mut faltering = meta("test/falters", &["test.mark", "test.fails"], &["done"]);
    faltering.on_fail = vec![
        json!({ "do": "test.told", "with": { "key": "falters-failed" } }),
        json!({ "do": "test.fails", "with": { "message": "not as it fails" } }),
        json!({ "do": "emit", "with": { "topic": "falters.failed", "why": "${run.error}" } }),
    ];
    faltering.does.push("test.told".into());
    add(shipped, faltering, falters);
    let mut fretting = meta("test/frets", &["test.mark", "test.fails"], &["done"]);
    fretting.hears = vec![heard("poke", "frets.poke")];
    fretting.stops = vec![
        stop("test.fails", json!({ "message": "not as it stops" })),
        stop("test.mark", json!({ "key": "frets-gone" })),
    ];
    add(shipped, fretting, frets);
    let mut listening = meta("test/listener", &["test.mark"], &["done"]);
    listening.hears = vec![
        Hears { outside: false, ..heard("passed", "step.skipped") },
        Hears { outside: false, ..heard("undone", "hook.failed") },
    ];
    add(shipped, listening, listener);
    let mut dropping = meta("test/drops", &["test.mark", "test.sleep"], &["done"]);
    dropping.hears = vec![Hears { turn: Some("${event.data.row}".into()), ..heard("work", "drops.go") }];
    add(shipped, dropping.clone(), drops);
    let mut next = meta("test/drops", &["test.mark", "test.sleep"], &["done"]);
    (next.version, next.carried) = ("2".into(), true);
    next.hears = vec![heard("poke", "drops.poke")];
    add(shipped, next, dropped);
    let mut sending = meta("test/sender", &["test.mark"], &["done"]);
    sending.hears = vec![heard("moved", "sender.moved")];
    add(shipped, sending, sender);
    let mut staying = meta("test/stays", &["test.mark", "test.sleep"], &["done"]);
    staying.hears = vec![heard("poke", "stays.poke")];
    add(shipped, staying.clone(), stays);
    staying.version = "2".into();
    staying.carried = true;
    staying.hears.push(heard("moved", "sender.moved"));
    add(shipped, staying, stays_next);
}

#[tokio::test]
async fn what_is_done_as_something_stops_is_done_once_wherever_the_conductor_is_stopped() {
    let ending = Scenario::of("ender", "behaviour:test/ender@1")
        .over("2m", "1m")
        .and(once(|seen: &Seen| seen.of_step("step.finished", "after") > 0, Does::Stop("test/ender@1")));
    let found = anywhere(ending).await;
    assert_eq!(
        status(&found, "test/ender@1[test/ender] > test/leaves@1[the-kid]"),
        "stopped",
        "{}",
        found.usual
    );
    assert_eq!(status(&found, "test/ender@1[test/ender]"), "stopped");
    let marked: Vec<u64> =
        [":test.told (on_stop 0)", ":test.mark (on_stop 1)"].iter().map(|key| asked(&found, key)).collect();
    assert_eq!(marked, [2, 2], "each did what it does as it stops: {}", found.usual);
    found.held();
}

#[tokio::test]
async fn something_stopped_by_a_decision_and_from_outside_is_stopped_once_wherever_the_conductor_is_stopped()
{
    let stopping = Scenario::of("stopper", "behaviour:test/stopper@1")
        .over("2m", "1m")
        .and(once(|seen: &Seen| seen.of_step("step.finished", "after") > 0, Does::Stop("test/stopper@1")));
    let found = anywhere(stopping).await;
    for kid in ["the-kid", "the-other"] {
        let path = format!("test/stopper@1[test/stopper] > test/leaves@1[{kid}]");
        assert_eq!(status(&found, &path), "stopped", "{kid}: {}", found.usual);
    }
    assert_eq!(status(&found, "test/stopper@1[test/stopper]"), "stopped");
    assert_eq!(said(&found, "instance.stopped"), 3);
    found.held();
}

/// A stop an instance asks of itself is owed from the moment its step
/// asks, before the step is written as ended: stopped once the step had
/// ended and before the stop beside it had written anything, the instance
/// was found alive and its runs went on as if it had never asked (428).
#[tokio::test]
async fn something_that_stops_itself_in_a_step_of_its_own_is_stopped_once_wherever_the_conductor_is_stopped()
{
    let quitting = Scenario::of("quits", "behaviour:test/quits@1")
        .and(then(Does::Say("quits.told", json!({ "act": 1 }))))
        .judged(stopped_itself);
    let found = anywhere(quitting).await;
    assert_eq!(status(&found, "test/quits@1[test/quits]"), "stopped", "{}", found.usual);
    assert_eq!(said(&found, "instance.stopped"), 1);
    found.held();
}

#[tokio::test]
async fn something_a_stop_by_name_leaves_be_is_left_be_and_the_rest_stopped_once_wherever_the_conductor_is_stopped()
 {
    let sparing = Scenario::of("spares", "behaviour:test/spares@1")
        .over("2m", "1m")
        .and(once(|seen: &Seen| seen.of_step("step.finished", "after") > 0, Does::Stop("test/spares@1")));
    let found = anywhere(sparing).await;
    let kid = |kid: &str| format!("test/spares@1[test/spares] > test/leaves@1[{kid}]");
    // Stopped from outside at the end, it stops what it started: what was
    // left be is stopped then, and only then.
    assert_eq!(status(&found, &kid("the-kid")), "stopped", "{}", found.usual);
    assert_eq!(status(&found, &kid("the-other")), "stopped", "{}", found.usual);
    let run = &found.usual["runs"]["test/spares@1[test/spares]"]["main"][0];
    assert_eq!(run["steps"]["stop-the-kid"]["gave"]["left"], true, "{}", found.usual);
    assert_eq!(run["steps"]["stop-the-other"]["gave"]["stopped"], true, "{}", found.usual);
    assert_eq!(said(&found, "instance.stopped"), 3);
    found.held();
}

#[tokio::test]
async fn a_run_under_way_of_something_stopped_by_a_handler_or_from_outside_is_ended_wherever_the_conductor_is_stopped()
 {
    let warding = Scenario::of("wards", "behaviour:test/wards@1")
        .and(then(Does::Say("ward.go", json!({ "act": 1 }))))
        .and(once(
            |seen: &Seen| seen.of_step("step.started", "long") > 0,
            Does::Say("wards.end", json!({ "act": 2 })),
        ))
        .over("1m", "1m");
    let found = anywhere(warding.there(ended_by_what_stopped_it)).await;
    let under_way = &found.usual["runs"]["test/wards@1[test/wards] > test/ward@1[the-kid]"]["on.go"][0];
    assert_eq!(under_way["status"], "cancelled", "{}", found.usual);
    assert_eq!(asked(&found, "after:test.mark"), 1, "the handler that stopped it went on: {}", found.usual);
    found.held();
    assert!(
        found.noted > 0,
        "wards: in no play was what a handler stops stopped again between a start keeping its run and \
         starting its handlers: the order this play is there for was not come to, and it has held nothing \
         of it. Give `ward` more handlers, or what stops it less to ask before it does"
    );
    let halting = Scenario::of("ward", "behaviour:test/ward@1")
        .and(then(Does::Say("ward.go", json!({ "act": 1 }))))
        .and(once(|seen: &Seen| seen.of_step("step.started", "long") > 0, Does::Stop("test/ward@1")))
        .over("1m", "1m");
    let found = anywhere(halting).await;
    let under_way = &found.usual["runs"]["test/ward@1[test/ward]"]["on.go"][0];
    assert_eq!(under_way["status"], "cancelled", "{}", found.usual);
    assert_eq!(asked(&found, "after:test.mark"), 0, "what came after the step it was in was not done");
    found.held();
}

#[tokio::test]
async fn what_a_run_does_as_it_fails_is_done_once_wherever_the_conductor_is_stopped() {
    let found = anywhere(Scenario::of("falters", "behaviour:test/falters@1")).await;
    assert_eq!(status(&found, "test/falters@1[test/falters]"), "failed", "{}", found.usual);
    assert_eq!(asked(&found, ":test.told (on_fail 0)"), 1, "{}", found.usual);
    assert_eq!(said(&found, "falters.failed"), 1, "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn a_step_passed_over_and_something_around_a_step_that_could_not_be_done_are_heard_once_wherever_the_conductor_is_stopped()
 {
    let telling = Scenario::of("tells", "behaviour:test/listener@1")
        .and(then(Does::Apply("behaviour:test/frets@1", json!({}))))
        .and(then(Does::Apply("behaviour:test/falters@1", json!({}))))
        .and(once(|seen: &Seen| seen.said("instance.active") > 1, Does::Stop("test/frets@1")))
        .over("2m", "1m");
    let found = anywhere(telling).await;
    assert_eq!(asked(&found, "heard:test.mark"), 3, "each passed over, and each not done: {}", found.usual);
    found.held();
}

#[tokio::test]
async fn a_run_of_a_handler_the_next_version_has_no_longer_ends_as_a_run_does_wherever_the_conductor_is_stopped()
 {
    let dropping = Scenario::of("drops", "behaviour:test/drops@1")
        .and(then(Does::Say("drops.go", json!({ "act": 1, "row": "a" }))))
        .and(once(
            |seen: &Seen| seen.of_step("step.started", "slow") > 0,
            Does::Apply("behaviour:test/drops@2", json!({})),
        ))
        .over("6m", "1m")
        .judged(left_behind);
    let found = anywhere(dropping).await;
    assert_eq!(asked(&found, "mark:test.mark"), 1, "{}", found.usual);
    assert_eq!(asked(&found, "begin:test.mark"), 1, "its steps were not run again");
    found.held();
}

#[tokio::test]
async fn a_child_started_again_at_its_next_version_is_carried_over_once_wherever_the_conductor_is_stopped() {
    let active = |seen: &Seen| seen.said("instance.active") > 1;
    let sending = Scenario::of("sender", "behaviour:test/sender@1")
        .and(once(active, Does::Say("stays.poke", json!({ "act": 1 }))))
        .and(once(
            |seen: &Seen| seen.of_step("step.started", "slow") > 0,
            Does::Say("sender.moved", json!({ "act": 2 })),
        ))
        .over("3m", "1m");
    let found = anywhere(sending).await;
    let one = "test/sender@1[test/sender] > test/stays@2[the-one]";
    assert_eq!(found.usual["instances"][one]["state"], json!({ "rounds": 1 }), "{}", found.usual);
    assert_eq!(asked(&found, "claim:test.mark"), 1, "its steps were not run again: {}", found.usual);
    assert_eq!(asked(&found, "after:test.mark"), 1, "{}", found.usual);
    found.held();
}

/// Whether, in what a play kept, the run that was under way in what a
/// handler stops was ended by the stopping and by no handler: a
/// conductor was started while it was under way (some other run says it
/// was taken up before this one ended), and it never says so itself.
fn ended_by_what_stopped_it(kept: &[kernel::Event]) -> bool {
    let of_go = |event: &&kernel::Event, topic: &str| event.topic == topic && event.data["flow"] == "on.go";
    let Some(began) = kept.iter().find(|event| of_go(event, "run.started")) else { return false };
    let run = &began.source.run;
    let ended = kept.iter().find(|event| of_go(event, "run.finished") && &event.source.run == run);
    let Some(ended) = ended else { return false };
    let taken_up: Vec<&kernel::Event> = kept
        .iter()
        .filter(|event| event.topic == "run.resumed" && event.seq > began.seq && event.seq < ended.seq)
        .collect();
    !taken_up.is_empty() && taken_up.iter().all(|event| &event.source.run != run)
}
