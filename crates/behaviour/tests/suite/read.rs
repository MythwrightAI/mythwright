//! What an answer is read as, case by case: each sentence that refuses one.

use behaviour::{Answer, Decision, Done, DoneStatus, Meta, View, read};
use serde_json::{Value, json};

fn meta() -> Meta {
    Meta {
        name: "std/look".into(),
        version: "1".into(),
        does: vec!["agent.task".into(), "board.get".into()],
        ends: vec!["passed".into(), "failed".into()],
        ..Meta::default()
    }
}

fn done(key: &str, does: &str, status: DoneStatus) -> Done {
    Done { key: key.into(), does: does.into(), status, output: Value::Null, why: None }
}

fn view(done: Vec<Done>) -> View {
    View { done, ..View::default() }
}

fn decided(key: &str, does: &str) -> Decision {
    Decision { key: key.into(), does: does.into(), ..Decision::default() }
}

#[test]
fn an_answer_is_read_as_what_to_do_how_it_ends_or_waiting() {
    let in_hand = view(vec![done("card", "board.get", DoneStatus::InHand)]);
    let cases: Vec<(View, Value, Answer)> = vec![
        (
            View::default(),
            json!({ "do": [{ "key": "card", "do": "board.get", "with": { "id": "a-1" } }] }),
            Answer::Do(vec![Decision {
                key: "card".into(),
                does: "board.get".into(),
                with: json!({ "id": "a-1" }).as_object().unwrap().clone(),
                ..Decision::default()
            }]),
        ),
        // What its step's environment holds, and what is watched as it runs.
        (
            View::default(),
            json!({ "do": [{
                "key": "ran", "do": "agent.task", "env": { "KEY": { "secret": "k" } },
                "must": true, "watch": [{ "after": "20m", "emit": { "topic": "card.slow" } }], "timeout": "2m",
            }] }),
            Answer::Do(vec![Decision {
                key: "ran".into(),
                does: "agent.task".into(),
                env: json!({ "KEY": { "secret": "k" } }).as_object().unwrap().clone(),
                watch: vec![json!({ "after": "20m", "emit": { "topic": "card.slow" } })],
                must: true,
                timeout: Some("2m".into()),
                ..Decision::default()
            }]),
        ),
        // `with` left out is nothing; the runner's own are decided as any action is.
        (
            View::default(),
            json!({ "do": [{ "key": "s", "do": "emit" }] }),
            Answer::Do(vec![decided("s", "emit")]),
        ),
        // Waiting, with something in hand, either way it is written.
        (in_hand.clone(), json!({ "do": [] }), Answer::Do(vec![])),
        (in_hand.clone(), json!({ "wait": true }), Answer::Do(vec![])),
        // Everything so far, only some of it new.
        (
            in_hand.clone(),
            json!({ "do": [{ "key": "card", "do": "board.get" }, { "key": "r1", "do": "agent.task" }] }),
            Answer::Do(vec![decided("card", "board.get"), decided("r1", "agent.task")]),
        ),
        // Done on a device, by its name.
        (
            View::default(),
            json!({ "do": [{ "key": "s", "do": "emit", "device": "builder-1" }] }),
            Answer::Do(vec![Decision { device: Some("builder-1".into()), ..decided("s", "emit") }]),
        ),
        (
            View::default(),
            json!({ "end": "passed" }),
            Answer::End { outcome: "passed".into(), said: json!({}) },
        ),
        (
            in_hand,
            json!({ "end": "failed", "said": { "by": ["a"] } }),
            Answer::End { outcome: "failed".into(), said: json!({ "by": ["a"] }) },
        ),
    ];
    for (view, answer, meant) in cases {
        assert_eq!(read(&meta(), &view, &answer), Ok(meant), "{answer}");
    }
}

#[test]
fn an_answer_that_cannot_be_read_is_refused_with_a_sentence_that_says_why() {
    let nothing = View::default();
    let in_hand = view(vec![done("r1", "agent.task", DoneStatus::InHand)]);
    let ended = view(vec![done("r1", "agent.task", DoneStatus::Ended)]);
    let many = view((0..16).map(|at| done(&format!("r{at}"), "agent.task", DoneStatus::InHand)).collect());
    let made = view((0..256).map(|at| done(&format!("r{at}"), "agent.task", DoneStatus::Ended)).collect());
    let long = "k".repeat(81);
    let cases: Vec<(&View, Value, &str)> = vec![
        (&nothing, json!("go"), "an answer is a mapping: `do`, `wait` or `end`"),
        (&nothing, json!({ "go": [] }), "an answer says `do`, `wait` or `end`, never `go`"),
        (&nothing, json!({}), "an answer says `do`, `wait` or `end`"),
        (&nothing, json!({ "end": "passed", "do": [] }), "either ends or says what to do, not both"),
        (&nothing, json!({ "do": [], "wait": true }), "says `do` or `wait`, not both"),
        (&nothing, json!({ "said": {} , "do": []}), "only an answer that ends says `said`"),
        (&nothing, json!({ "wait": false }), "`wait` is `true` where it says anything"),
        (&nothing, json!({ "do": {} }), "`do` is a list of decisions"),
        (&nothing, json!({ "end": 3 }), "`end` is the outcome it ends with, as a word"),
        (
            &nothing,
            json!({ "end": "left" }),
            "`left` is no outcome of `std/look`; it may end with: passed, failed",
        ),
        (&nothing, json!({ "end": "passed", "said": [1] }), "`said` is a mapping of what it gives"),
        (&nothing, json!({ "do": [1] }), "each decision is a mapping of `key`, `do` and `with`"),
        (
            &nothing,
            json!({ "do": [{ "do": "emit" }] }),
            "each decision has a `key`, a word unique in its run",
        ),
        (&nothing, json!({ "do": [{ "key": "", "do": "emit" }] }), "a key is 1 to 80 characters"),
        (
            &nothing,
            json!({ "do": [{ "key": "r1", "do": "emit", "timeout": "soon" }] }),
            "the `timeout` of `r1` is how long, as `90s` or `2m`",
        ),
        (&nothing, json!({ "do": [{ "key": long, "do": "emit" }] }), "a key is 1 to 80 characters"),
        (&nothing, json!({ "do": [{ "key": "a.b", "do": "emit" }] }), "a key has no dot and no space in it"),
        (&nothing, json!({ "do": [{ "key": "a", "do": "emit", "when": 1 }] }), "never `when`"),
        (
            &nothing,
            json!({ "do": [{ "key": "a", "do": "emit", "device": 7 }] }),
            "the `device` of `a` is a device's name",
        ),
        (
            &nothing,
            json!({ "do": [{ "key": "a", "do": "emit", "env": [] }] }),
            "the `env` of `a` is a mapping",
        ),
        (
            &nothing,
            json!({ "do": [{ "key": "a", "do": "emit", "must": 1 }] }),
            "the `must` of `a` is `true` or `false`",
        ),
        (
            &nothing,
            json!({ "do": [{ "key": "a", "do": "emit", "watch": {} }] }),
            "the `watch` of `a` is a list",
        ),
        (
            &nothing,
            json!({ "do": [{ "key": "a", "do": "emit", "watch": [{ "after": "", "emit": { "topic": "t" } }] }] }),
            "each rule `a` watches is",
        ),
        (
            &nothing,
            json!({ "do": [{ "key": "a", "do": "emit", "watch": [{ "every": "1m", "emit": { "topic": "t" } }] }] }),
            "each rule `a` watches is",
        ),
        (&nothing, json!({ "do": [{ "key": "a" }] }), "the decision `a` says no action to `do`"),
        (
            &nothing,
            json!({ "do": [{ "key": "r2", "do": "agent.tsk" }] }),
            "`agent.tsk` is no action `std/look` may decide; it may decide: agent.task, board.get, emit",
        ),
        (
            &nothing,
            json!({ "do": [{ "key": "a", "do": "emit", "with": [] }] }),
            "the `with` of `a` is a mapping",
        ),
        (
            &nothing,
            json!({ "do": [{ "key": "a", "do": "emit" }, { "key": "a", "do": "emit" }] }),
            "it decided `a` twice: a key is one decision",
        ),
        (
            &in_hand,
            json!({ "do": [{ "key": "r1", "do": "board.get" }] }),
            "`r1` was decided as `agent.task` before and is `board.get` now",
        ),
        (&nothing, json!({ "do": [] }), "it waits, and nothing it asked is in hand: it would wait for ever"),
        (&ended, json!({ "do": [{ "key": "r1", "do": "agent.task" }] }), "it would wait for ever"),
        (
            &many,
            json!({ "do": [{ "key": "one-more", "do": "emit" }] }),
            "which would have 17 decisions in hand at once, and at most 16 are",
        ),
        (
            &made,
            json!({ "do": [{ "key": "one-more", "do": "emit" }] }),
            "which would make 257 decisions in one run, and at most 256 are made",
        ),
    ];
    for (view, answer, says) in cases {
        let refused = read(&meta(), view, &answer).expect_err(&answer.to_string());
        assert!(refused.contains(says), "{answer}: {refused}");
        assert!(refused.starts_with("it answered `"), "{refused}");
    }
}

#[test]
fn a_long_answer_is_shown_cut_short_in_what_refuses_it() {
    let answer = json!({ "go": "x".repeat(500) });
    let refused = read(&meta(), &View::default(), &answer).unwrap_err();
    assert!(refused.contains("…`"), "{refused}");
    assert!(refused.len() < 400, "{refused}");
}

#[test]
fn a_view_is_handed_on_as_the_json_the_design_shows() {
    let mut view = view(vec![
        Done {
            key: "card".into(),
            does: "board.get".into(),
            status: DoneStatus::Ended,
            output: json!({ "title": "t" }),
            why: None,
        },
        done("round-1", "agent.task", DoneStatus::InHand),
        Done {
            key: "x".into(),
            does: "emit".into(),
            status: DoneStatus::Failed,
            output: Value::Null,
            why: Some("no".into()),
        },
    ]);
    view.about.insert("seats".into(), json!(3));
    assert_eq!(
        view.to_value(),
        json!({
            "about": { "seats": 3 }, "words": {}, "heard": null, "kept": {}, "instance": {},
            "done": [
                { "key": "card", "do": "board.get", "status": "ended", "output": { "title": "t" } },
                { "key": "round-1", "do": "agent.task", "status": "in hand" },
                { "key": "x", "do": "emit", "status": "failed", "why": "no" },
            ],
        })
    );
    let back: View = serde_json::from_value(view.to_value()).unwrap();
    assert_eq!(back, view);
}
