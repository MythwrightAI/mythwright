//! Where a step stands against the state it is meant to reach (`runs::track`,
//! card 904): a table of cases, each a step's row, what it was decided as,
//! its usual time and now, and its track.

use runs::StepStatus::{self, Cancelled, Failed, Ok, Running, Skipped};
use runs::track::{SOONEST_STUCK_MS, Track, tracked, usual};
use serde_json::{Value, json};

use crate::{run, step};

/// A step `key` begun at 1000 that stands `status`, with `output`.
fn row(key: &str, status: StepStatus, output: Value) -> runs::StepInfo {
    runs::StepInfo { step: key.into(), output, started: 1000, ..step("r", 1, status) }
}

/// A case: its name, the step's row, what it was decided as, its usual time, now, and its track and when it is stuck.
type Case = (&'static str, runs::StepInfo, Value, Option<i64>, i64, Track, Option<i64>);

#[test]
fn a_step_is_judged_against_the_state_it_is_meant_to_reach() {
    let row_desired =
        json!({ "key": "row", "do": "record.add", "desired": { "says": "a row of builds", "check": "id" } });
    let timed = json!({ "key": "build", "do": "shell", "desired": { "says": "built", "by": "2m" } });
    let asks = json!({ "key": "approved", "do": "approval.ask", "desired": { "says": "a go-ahead", "waits": true } });
    let plain = json!({ "key": "said", "do": "emit" });
    let cases: Vec<Case> = vec![
        (
            "ended with what it checks: reached",
            row("row", Ok, json!({ "id": "b-1" })),
            row_desired.clone(),
            None,
            5000,
            Track::Reached,
            None,
        ),
        (
            "ended without it: not reached",
            row("row", Ok, json!({})),
            row_desired.clone(),
            None,
            5000,
            Track::NotReached,
            None,
        ),
        (
            "ended, checking nothing: reached",
            row("said", Ok, Value::Null),
            plain.clone(),
            None,
            5000,
            Track::Reached,
            None,
        ),
        (
            "running within what it says: on track",
            row("build", Running, Value::Null),
            timed.clone(),
            None,
            60_000,
            Track::OnTrack,
            Some(121_000),
        ),
        (
            "running past it: stuck",
            row("build", Running, Value::Null),
            timed.clone(),
            None,
            200_000,
            Track::Stuck,
            Some(121_000),
        ),
        (
            "running, waiting for a person: never stuck",
            row("approved", Running, Value::Null),
            asks.clone(),
            Some(10),
            10_000_000,
            Track::Waiting,
            None,
        ),
        (
            "a wait is waiting",
            row("w", Running, Value::Null),
            json!({ "key": "w", "do": "wait" }),
            None,
            5000,
            Track::Waiting,
            None,
        ),
        (
            "running with neither a time nor a usual one: not judged",
            row("said", Running, Value::Null),
            plain.clone(),
            None,
            9_000_000,
            Track::Running,
            None,
        ),
        (
            "running past three times its usual time: stuck",
            row("said", Running, Value::Null),
            plain.clone(),
            Some(20_000),
            70_000,
            Track::Stuck,
            Some(61_000),
        ),
        (
            "a fast usual time is stuck no sooner than ten seconds",
            row("said", Running, Value::Null),
            plain.clone(),
            Some(10),
            5000,
            Track::OnTrack,
            Some(1000 + SOONEST_STUCK_MS),
        ),
        (
            "failed, a timeout included",
            row("build", Failed, Value::Null),
            timed.clone(),
            None,
            5000,
            Track::Failed,
            None,
        ),
        ("skipped", row("said", Skipped, Value::Null), plain.clone(), None, 5000, Track::Skipped, None),
        ("cancelled", row("said", Cancelled, Value::Null), plain.clone(), None, 5000, Track::Cancelled, None),
    ];
    for (name, step, decided, usual, now, track, stuck_at) in cases {
        let got = tracked(&step, Some(&decided), usual, 3, now);
        assert_eq!((got.track, got.stuck_at), (track, stuck_at), "{name}: {got:?}");
    }
}

#[test]
fn a_step_says_what_its_behaviour_meant_it_to_reach_else_the_runners_own_words() {
    let said = tracked(
        &row("row", Ok, json!({ "id": "b" })),
        Some(&json!({ "do": "record.add", "desired": { "says": "a row of builds" } })),
        None,
        3,
        0,
    );
    assert_eq!((said.desired.as_str(), said.said), ("a row of builds", true));
    for (does, words) in [
        ("call", "the called run ended"),
        ("start", "the process running"),
        ("wait", "waiting"),
        ("shell", "ended"),
    ] {
        let own = tracked(&row("s", Ok, Value::Null), Some(&json!({ "do": does })), None, 3, 0);
        assert_eq!((own.desired.as_str(), own.said), (words, false), "{does}");
    }
    let before = tracked(&row("s", Ok, Value::Null), None, None, 3, 0);
    assert_eq!(
        (before.desired.as_str(), before.track),
        ("ended", Track::Reached),
        "a step that says nothing of how it was decided"
    );
}

#[test]
fn a_steps_usual_time_is_the_middle_of_its_ended_runs_once_there_are_five() {
    let ran = |id: &str, took: i64, status: StepStatus| {
        let step =
            runs::StepInfo { step: "build".into(), started: 0, finished: Some(took), ..step(id, 1, status) };
        runs::RunInfo { steps: vec![step], ..run(id, "p") }
    };
    let four: Vec<runs::RunInfo> = [10, 20, 30, 40].iter().map(|took| ran("r", *took, Ok)).collect();
    assert_eq!(usual("build", &four), None, "four are too few");
    let mut five = four.clone();
    five.push(ran("r", 1000, Ok));
    five.push(ran("r", 5, Failed));
    assert_eq!(usual("build", &five), Some(30), "the middle of those that ended well");
    assert_eq!(usual("other", &five), None);
}
