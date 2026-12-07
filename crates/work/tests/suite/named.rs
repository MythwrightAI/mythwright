//! Who a step's work is named for (`work::named`), and what an agent's
//! program remembered of a conversation as it is kept (`work::remembered`).

use std::path::Path;

use serde_json::{Map, Value, json};
use work::named::{named_by_the_step, named_in};
use work::remembered::{keeping, remembered};

fn args(said: Value) -> Map<String, Value> {
    said.as_object().cloned().unwrap_or_default()
}

#[test]
fn the_work_is_named_for_the_agent_the_step_says_else_whoever_it_is_given_to_and_a_person_names_none() {
    let cases = [
        (json!({ "slot": "scout" }), Some("scout"), true),
        (json!({ "slot": "agent:scout", "given": "agent:other" }), Some("scout"), true),
        (json!({ "given": "agent:other" }), Some("other"), false),
        (json!({ "given": "user:acct_1" }), None, false),
        (json!({ "slot": "", "given": "" }), None, false),
        (json!({ "slot": "agent:" }), None, true),
        (json!({}), None, false),
    ];
    for (said, named, by_the_step) in cases {
        assert_eq!(named_in(&args(said.clone())).as_deref(), named, "{said}");
        assert_eq!(named_by_the_step(&args(said.clone())), by_the_step, "{said}");
    }
}

#[test]
fn a_conversation_is_carried_on_only_where_and_by_what_it_was_held() {
    let at = Path::new("/data/projects/shop");
    let kept = keeping("s1", "first-program", Some("work"), true, at);
    assert_eq!(
        remembered(Some(&kept), false, at, "first-program"),
        (Some("s1".into()), Some("work".into()), Some(true))
    );
    // Asked in another folder, or of another program, it has no handle, and keeps its sign-in and home.
    let elsewhere =
        remembered(Some(&kept), false, Path::new("/data/projects/shop/.lanes/shop-1"), "first-program");
    assert_eq!(elsewhere, (None, Some("work".into()), Some(true)));
    assert_eq!(remembered(Some(&kept), false, at, "second-program").0, None);
    // What a program from before kept: a bare handle, held in a home of its own only in a kept channel.
    assert_eq!(
        remembered(Some(&json!("s0")), true, at, "first-program"),
        (Some("s0".into()), None, Some(true))
    );
    assert_eq!(
        remembered(Some(&json!("s0")), false, at, "first-program"),
        (Some("s0".into()), None, Some(false))
    );
    assert_eq!(remembered(None, false, at, "first-program"), (None, None, None));
}
