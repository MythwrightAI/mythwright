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
    Done {
        key: key.into(),
        does: does.into(),
        status,
        output: Value::Null,
        why: None,
        attempts: 0,
        duration_ms: None,
    }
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
        // What its step's environment holds, what is watched as it runs, and what is measured under it.
        (
            View::default(),
            json!({ "do": [{
                "key": "ran", "do": "agent.task", "env": { "KEY": { "secret": "k" } },
                "must": true, "watch": [{ "after": "20m", "emit": { "topic": "card.slow" } }], "timeout": "2m",
                "labels": { "variant": "a", "round": 2 },
            }] }),
            Answer::Do(vec![Decision {
                key: "ran".into(),
                does: "agent.task".into(),
                env: json!({ "KEY": { "secret": "k" } }).as_object().unwrap().clone(),
                watch: vec![json!({ "after": "20m", "emit": { "topic": "card.slow" } })],
                must: true,
                timeout: Some("2m".into()),
                labels: json!({ "variant": "a", "round": 2 }).as_object().unwrap().clone(),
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
        (
            &nothing,
            json!({ "do": [{ "key": "r1", "do": "emit", "labels": { "variant": ["a"] } }] }),
            "the `labels` of `r1` is a mapping of names to texts or numbers",
        ),
        (&nothing, json!({ "do": [{ "key": long, "do": "emit" }] }), "a key is 1 to 80 characters"),
        (&nothing, json!({ "do": [{ "key": "a.b", "do": "emit" }] }), "a key has no dot and no space in it"),
        (&nothing, json!({ "do": [{ "key": "a", "do": "emit", "after": 1 }] }), "never `after`"),
        (&nothing, json!({ "do": [{ "key": "a", "do": "emit", "when": 1 }] }), "the `when` of `a` is text"),
        (
            &nothing,
            json!({ "do": [{ "key": "a", "do": "emit", "on_fail": [{ "do": "retry" }], "on_start": [{ "do": "retry" }] }] }),
            "each entry of the `on_start` of `a` is one of what `std/look` may decide",
        ),
        (
            &nothing,
            json!({ "do": [{ "key": "a", "do": "emit", "retry": { "max": 3, "backoff": "soon" } }] }),
            "the `retry` of `a` is",
        ),
        (
            &nothing,
            json!({ "do": [{ "key": "a", "do": "emit", "watch": [{ "after": "1m", "every": "1m", "emit": { "topic": "t" } }] }] }),
            "fires one way",
        ),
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
            "each rule `a` watches fires one way",
        ),
        (
            &nothing,
            json!({ "do": [{ "key": "a", "do": "emit", "watch": [{ "every": "1m" }] }] }),
            "does one thing: `emit` an event with its `topic`, or `do` one of its actions",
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
            attempts: 0,
            duration_ms: None,
        },
        done("round-1", "agent.task", DoneStatus::InHand),
        Done {
            key: "x".into(),
            does: "emit".into(),
            status: DoneStatus::Failed,
            output: Value::Null,
            why: Some("no".into()),
            attempts: 0,
            duration_ms: None,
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

#[test]
fn a_decision_over_a_list_is_read_as_one_decision_whatever_its_length() {
    let thousand: Vec<Value> = (0..1000).map(|at| json!({ "card": format!("a-{at}") })).collect();
    let answer = json!({ "do": [
        { "key": "due", "do": "emit", "with": { "topic": "stage.due" }, "each": thousand },
        { "key": "hear", "do": "each", "must": true, "each": [
            [{ "key": "said", "do": "board.get", "with": { "id": "a-1" }, "must": true }],
            [],
            [{ "key": "said", "do": "board.get", "with": { "id": "a-2" }, "must": true }, { "key": "told", "do": "emit" }],
        ] },
    ] });
    let Ok(Answer::Do(decided)) = read(&meta(), &View::default(), &answer) else { panic!("{answer}") };
    assert_eq!(decided.len(), 2);
    assert_eq!(decided[0].each.as_ref().map(Vec::len), Some(1000));
    let items = behaviour::each::items(&decided[0]).unwrap();
    assert_eq!(items[999], json!({ "topic": "stage.due", "card": "a-999" }));
    let parts: Vec<(String, String, bool)> = behaviour::each::parts(&decided[1])
        .into_iter()
        .map(|part| (part.key, part.does, part.must))
        .collect();
    assert_eq!(parts, [("said".into(), "board.get".into(), true), ("told".into(), "emit".into(), false)]);
    let items = behaviour::each::items(&decided[1]).unwrap();
    assert_eq!(
        items,
        [
            json!({ "said": { "with": { "id": "a-1" } } }),
            json!({}),
            json!({ "said": { "with": { "id": "a-2" } }, "told": { "with": {} } }),
        ]
    );
    // A decision done once has no list, and is read back as it was.
    let once = decided[0].clone();
    let written = serde_json::to_value(&once).unwrap();
    assert_eq!(serde_json::from_value::<Decision>(written).unwrap(), once);
    assert_eq!(behaviour::each::items(&decision_once()), None);
}

fn decision_once() -> Decision {
    decided("card", "board.get")
}

#[test]
fn a_decision_over_a_list_that_cannot_be_read_is_refused_with_a_sentence_that_says_why() {
    let nothing = View::default();
    let over = |each: Value| json!({ "do": [{ "key": "e", "do": "emit", "each": each }] });
    let steps = |each: Value| json!({ "do": [{ "key": "e", "do": "each", "each": each }] });
    let too_many: Vec<Value> = (0..=behaviour::MOST_EACH).map(|_| json!({})).collect();
    let cases: Vec<(Value, &str)> = vec![
        (over(json!({})), "the `each` of `e` is a list"),
        (over(json!([1])), "item 0 of the `each` of `e` is not a mapping"),
        (over(Value::Array(too_many)), "would do 100001 things for each of its list, and at most 100000 are"),
        (json!({ "do": [{ "key": "e", "do": "each" }] }), "`e` is to do `each` of a list, and says no list"),
        (
            steps(json!([[{ "key": "a", "do": "each", "each": [] }]])),
            "`a`, done for each of `e`, is one decision, and not another list",
        ),
        (steps(json!([{}])), "item 0 of the `each` of `e` is not a list of decisions"),
        (
            json!({ "do": [{ "key": "e", "do": "each", "with": { "a": 1 }, "each": [] }] }),
            "it says no `with`, `device`, `env` or `watch` of its own",
        ),
        (steps(json!([[{ "key": "a b", "do": "emit" }]])), "a key has no dot and no space in it"),
        (steps(json!([[{ "key": "a+b", "do": "emit" }]])), "is to be a word of letters, digits"),
        (
            steps(json!([[{ "key": "a", "do": "emit" }, { "key": "a", "do": "emit" }]])),
            "item 0 of `e` decides `a` twice",
        ),
        (
            steps(json!([[{ "key": "a", "do": "emit" }], [{ "key": "a", "do": "board.get" }]])),
            "`a` is done for each of `e` as `emit` in one item and `board.get` in another",
        ),
        (
            steps(json!([[{ "key": "a", "do": "agent.tsk" }]])),
            "`agent.tsk` is no action `std/look` may decide",
        ),
    ];
    for (answer, says) in cases {
        let refused = read(&meta(), &nothing, &answer).expect_err(&answer.to_string());
        assert!(refused.contains(says), "{says}: {refused}");
    }
}

/// What a decision says of the state its step is meant to reach (card 904): read whole where it is said right, and
/// refused in a sentence where it is not.
#[test]
fn a_decision_says_the_state_its_step_is_meant_to_reach_and_one_said_wrong_is_refused() {
    let answer = |desired: Value| json!({ "do": [{ "key": "row", "do": "board.get", "desired": desired }] });
    let read_one = |desired: Value| read(&meta(), &View::default(), &answer(desired));
    let Ok(Answer::Do(decided)) =
        read_one(json!({ "says": "a row of build-times", "check": "id", "by": "2m" }))
    else {
        panic!("a desired state said right is read");
    };
    let desired = decided[0].desired.clone().expect("its desired state");
    assert_eq!(
        (desired.says.as_str(), desired.check.as_str(), desired.by.as_deref(), desired.waits),
        ("a row of build-times", "id", Some("2m"), false)
    );
    for (wrong, why) in [
        (json!({}), "no words of the state"),
        (json!({ "says": "x".repeat(301) }), "more words than a sentence"),
        (json!({ "says": "a row", "check": "rows[0]" }), "a check that is no path"),
        (json!({ "says": "a row", "by": "soon" }), "by when, not as how long"),
        (json!({ "says": "a row", "until": "2m" }), "a word it does not say"),
        (json!("a row"), "words alone"),
    ] {
        let refused = read_one(wrong.clone()).expect_err(why);
        assert!(refused.contains("the `desired` of `row` is a mapping of `says`"), "{why}: {refused}");
    }
}

#[test]
fn what_a_desired_state_checks_is_found_by_its_path_in_a_steps_output() {
    use behaviour::desired::{at, is_path};
    let output = json!({ "id": "shop-builds-4", "rows": [{ "id": "a" }], "none": null });
    assert_eq!(at(&output, "id"), Some(&json!("shop-builds-4")));
    assert_eq!(at(&output, "rows.0.id"), Some(&json!("a")));
    assert_eq!((at(&output, "none"), at(&output, "rows.1.id"), at(&json!(null), "id")), (None, None, None));
    assert!(is_path("rows.0.id") && !is_path("rows..id") && !is_path(""));
}
