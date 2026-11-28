//! Runs a behaviour decides, stopped anywhere and started again: one
//! decision, several in hand at once, a wait, something called, a
//! behaviour that stands and hears, one whose answer cannot be read, and
//! what is done for each of a list, an action or several decisions an
//! item, and one whose runs take turns carried over to its next version
//! with a run in hand.
//! Each comes to what it comes to with nothing in its way: a behaviour
//! asked again after a stop is shown the view the run's rows make, and
//! answers what it answered, so nothing done is done again. A stop
//! between a decision being begun and its record is among the places.
//! The behaviours are the suite's own, in Rust ([`crate::behaved`]).

use serde_json::json;

use super::{asked, said, status};
use crate::anywhere::{Does, Scenario, Seen, anywhere, once, then};

const ONE: &str = "behaviour:test/one@1";
const SEVERAL: &str = "behaviour:test/several@1";
const WAITS: &str = "behaviour:test/waits@1";
const CALLS: &str = "behaviour:test/calls@1";
const STANDS: &str = "behaviour:test/stands@1";
const NONSENSE: &str = "behaviour:test/nonsense@1";
const MARKS: &str = "behaviour:test/marks@1";
const HEARS: &str = "behaviour:test/hears@1";
const SAYS: &str = "behaviour:test/says@1";
const EITHER: &str = "behaviour:test/either@1";
const CARRIED: &str = "behaviour:test/carried@1";
const CARRIED_ON: &str = "behaviour:test/carried@2";

const INSTANT: &str = r#"blueprint: instant
steps:
  one: { do: test.echo, with: { v: 1 } }
outputs:
  v: ${ steps.one.out.v }
"#;

#[tokio::test]
async fn one_decision_of_a_behaviour_is_done_once_wherever_the_conductor_is_stopped() {
    let found = anywhere(Scenario::of("one", ONE)).await;
    let run = &found.usual["runs"]["test/one@1[test/one]"]["main"][0];
    assert_eq!(run["outputs"], json!({ "marked": "hello" }), "{}", found.usual);
    assert_eq!(asked(&found, "mark:test.mark"), 1);
    found.held();
}

#[tokio::test]
async fn decisions_in_hand_together_are_each_done_once_wherever_the_conductor_is_stopped() {
    let found = anywhere(Scenario::of("several", SEVERAL)).await;
    let run = &found.usual["runs"]["test/several@1[test/several]"]["main"][0];
    assert_eq!(run["outputs"], json!({ "decided": 4 }), "{}", found.usual);
    for key in ["a", "b", "c", "last"] {
        assert_eq!(asked(&found, &format!("{key}:test.mark")), 1, "{key}");
    }
    found.held();
}

#[tokio::test]
async fn a_wait_a_behaviour_decided_hears_its_event_once_wherever_the_conductor_is_stopped() {
    let waiting = Scenario::of("waits", WAITS)
        .and(then(Does::Say("go.now", json!({ "act": 1, "word": "now" }))))
        .over("2m", "1m");
    let found = anywhere(waiting).await;
    let run = &found.usual["runs"]["test/waits@1[test/waits]"]["main"][0];
    assert_eq!(run["outputs"], json!({ "heard": "now" }), "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn what_a_behaviour_calls_is_called_once_wherever_the_conductor_is_stopped() {
    let found = anywhere(Scenario::of("calls", CALLS).with(&[INSTANT])).await;
    let run = &found.usual["runs"]["test/calls@1[test/calls]"]["main"][0];
    let child = json!({ "instance": "<test/calls@1[test/calls] > instant[kid]>", "v": 1 });
    assert_eq!(run["outputs"], json!({ "child": child }), "{}", found.usual);
    assert_eq!(asked(&found, "one:test.echo"), 1);
    found.held();
}

#[tokio::test]
async fn a_behaviour_that_stands_answers_each_event_it_hears_once_wherever_the_conductor_is_stopped() {
    let ping = |act: u64, to: &str, word: &str| {
        then(Does::Say("ping.said", json!({ "act": act, "to": to, "word": word })))
    };
    let standing = Scenario::of("stands", STANDS)
        .and(ping(1, "me", "first"))
        .and(ping(2, "another", "never"))
        .and(ping(3, "me", "second"))
        .over("2m", "1m");
    let found = anywhere(standing).await;
    assert_eq!(said(&found, "pong.said"), 2, "{}", found.usual);
    assert_eq!(found.usual["instances"]["test/stands@1[test/stands]"]["state"], json!({ "last": "second" }));
    found.held();
}

#[tokio::test]
async fn a_behaviour_whose_answer_cannot_be_read_fails_its_run_once_wherever_the_conductor_is_stopped() {
    let found = anywhere(Scenario::of("nonsense", NONSENSE)).await;
    assert_eq!(status(&found, "test/nonsense@1[test/nonsense]"), "failed", "{}", found.usual);
    assert_eq!(said(&found, "run.failed"), 1);
    found.held();
}

#[tokio::test]
async fn what_is_done_for_each_of_a_list_is_done_once_an_item_wherever_the_conductor_is_stopped() {
    let found = anywhere(Scenario::of("marks", MARKS)).await;
    let run = &found.usual["runs"]["test/marks@1[test/marks]"]["main"][0];
    let said = json!({ "marked": 4, "last": { "marked": "m-3" }, "decided": 1 });
    assert_eq!(run["outputs"], said, "{}", found.usual);
    assert_eq!(asked(&found, "marks:test.mark"), 4);
    found.held();
}

#[tokio::test]
async fn what_is_said_for_each_of_a_list_is_said_once_an_item_wherever_the_conductor_is_stopped() {
    let found = anywhere(Scenario::of("says", SAYS)).await;
    let run = &found.usual["runs"]["test/says@1[test/says]"]["main"][0];
    assert_eq!(run["outputs"], json!({ "said": 4 }), "{}", found.usual);
    assert_eq!(said(&found, "item.said"), 4);
    found.held();
}

#[tokio::test]
async fn the_decisions_of_each_item_of_a_list_are_each_done_once_wherever_the_conductor_is_stopped() {
    let found = anywhere(Scenario::of("hears", HEARS)).await;
    let run = &found.usual["runs"]["test/hears@1[test/hears]"]["main"][0];
    assert_eq!(
        run["outputs"]["heard"][1],
        json!({ "mark": { "marked": "a-1" }, "told": null }),
        "{}",
        found.usual
    );
    assert_eq!(asked(&found, "hear.mark:test.mark"), 3);
    assert_eq!(asked(&found, "hear.told:test.mark"), 2);
    found.held();
}

#[tokio::test]
async fn a_behaviour_that_ends_with_a_step_in_hand_ends_as_it_decided_wherever_the_conductor_is_stopped() {
    let either = Scenario::of("either", EITHER)
        .and(then(Does::Say("go.now", json!({ "act": 1, "word": "now" }))))
        .over("2m", "1m");
    let found = anywhere(either).await;
    let run = &found.usual["runs"]["test/either@1[test/either]"]["main"][0];
    assert_eq!(run["outputs"], json!({ "heard": "now" }), "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn a_run_in_hand_of_one_that_takes_turns_ends_and_it_is_carried_over_wherever_the_conductor_is_stopped()
{
    let carrying = Scenario::of("carried", CARRIED)
        .and(then(Does::Say("ping.said", json!({ "act": 1, "word": "first" }))))
        .and(once(|seen: &Seen| seen.of_step("step.started", "held") > 0, Does::Apply(CARRIED_ON, json!({}))))
        .over("3m", "1m");
    let found = anywhere(carrying).await;
    let runs = &found.usual["runs"]["test/carried@1[test/carried]"];
    let ended = |flow: &str| runs[flow][0]["status"].clone();
    assert_eq!((ended("on.heard-1"), ended("on_update")), (json!("ok"), json!("ok")), "{}", found.usual);
    assert_eq!(found.usual["instances"]["test/carried@1[test/carried]"]["state"], json!({ "last": "first" }));
    found.held();
}
