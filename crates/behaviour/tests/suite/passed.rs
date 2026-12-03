//! What a decision passes on from what a step gave, named and not carried
//! (`behaviour::passed`): put in place as the answer is read, or refused.

use behaviour::{Answer, Done, DoneStatus, Meta, View, read};
use serde_json::{Value, json};

fn meta() -> Meta {
    Meta {
        name: "std/look".into(),
        version: "1".into(),
        does: vec!["agent.task".into(), "design.check".into(), "record.get".into()],
        ends: vec!["passed".into()],
        ..Meta::default()
    }
}

fn step(key: &str, status: DoneStatus, output: Value) -> Done {
    Done {
        key: key.into(),
        does: "agent.task".into(),
        status,
        output,
        why: None,
        attempts: 0,
        duration_ms: None,
    }
}

fn view() -> View {
    View {
        done: vec![
            step(
                "turn-1",
                DoneStatus::Ended,
                json!({ "reply": "a long answer", "files": [{ "after": "{}" }] }),
            ),
            step("card", DoneStatus::Ended, json!({ "data": { "files": "[]" } })),
            step("turn-2", DoneStatus::InHand, Value::Null),
        ],
        ..View::default()
    }
}

/// What `with` came to as the answer deciding `check` with it was read.
fn passed(with: Value) -> Result<Value, String> {
    let answer = json!({ "do": [{ "key": "check", "do": "design.check", "with": with }] });
    match read(&meta(), &view(), &answer)? {
        Answer::Do(decided) => Ok(Value::Object(decided[0].with.clone())),
        other => panic!("{other:?}"),
    }
}

#[test]
fn what_a_step_gave_is_put_where_a_decision_names_it() {
    let cases = [
        (json!({ "reply": { "$output": "turn-1", "at": "reply" } }), json!({ "reply": "a long answer" })),
        (json!({ "held": { "$output": "card", "at": "data.files" } }), json!({ "held": "[]" })),
        (json!({ "after": { "$output": "turn-1", "at": "files.0.after" } }), json!({ "after": "{}" })),
        // Whole, without `at`; and anywhere in what it is handed, a list or a mapping within it.
        (json!({ "all": { "$output": "card" } }), json!({ "all": { "data": { "files": "[]" } } })),
        (
            json!({ "parts": [{ "with": { "said": { "$output": "turn-1", "at": "reply" }, "n": 1 } }] }),
            json!({ "parts": [{ "with": { "said": "a long answer", "n": 1 } }] }),
        ),
        // A mapping that says more than which step and where is the behaviour's own, and passed as it is.
        (
            json!({ "own": { "$output": "turn-1", "at": "reply", "and": 1 } }),
            json!({ "own": { "$output": "turn-1", "at": "reply", "and": 1 } }),
        ),
    ];
    for (with, came) in cases {
        assert_eq!(passed(with.clone()), Ok(came), "{with}");
    }
}

#[test]
fn naming_what_is_not_there_refuses_the_answer_with_a_sentence() {
    let cases = [
        (
            json!({ "reply": { "$output": "turn-9", "at": "reply" } }),
            "it passes on `reply` of what `turn-9` gave, and it decided nothing called `turn-9`",
        ),
        (
            json!({ "reply": { "$output": "turn-2", "at": "reply" } }),
            "it passes on `reply` of what `turn-2` gave, and `turn-2` has not ended",
        ),
        (
            json!({ "reply": { "$output": "card", "at": "data.words" } }),
            "it passes on `data.words` of what `card` gave, and it gave nothing at `words`",
        ),
        (
            json!({ "reply": { "$output": "turn-1", "at": "files.3.after" } }),
            "it passes on `files.3.after` of what `turn-1` gave, and it gave nothing at `3`",
        ),
    ];
    for (with, why) in cases {
        let refused = passed(with.clone()).unwrap_err();
        assert!(refused.ends_with(&format!(", and {why}")), "{refused}");
    }
}
