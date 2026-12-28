//! Who a step's work is named for (`work::named`), and what an agent's
//! program remembered of a conversation as it is kept (`work::remembered`).

use std::path::Path;

use serde_json::{Map, Value, json};
use work::named::{named_by_the_step, named_in};
use work::remembered::{Home, keeping, remembered};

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
    let mut kept = Value::Null;
    for home in [Home::Theirs, Home::InPlace, Home::Own] {
        kept = keeping("s1", "first-program", Some("work"), home, at);
        assert_eq!(
            remembered(Some(&kept), false, at, "first-program"),
            (Some("s1".into()), Some("work".into()), Some(home))
        );
    }
    // Asked in another folder, or of another program, it has no handle, and keeps its sign-in and home.
    let elsewhere =
        remembered(Some(&kept), false, Path::new("/data/projects/shop/.lanes/shop-1"), "first-program");
    assert_eq!(elsewhere, (None, Some("work".into()), Some(Home::Own)));
    assert_eq!(remembered(Some(&kept), false, at, "second-program").0, None);
    // What a program from before kept: a bare handle, held in a home of its own only in a kept channel.
    assert_eq!(
        remembered(Some(&json!("s0")), true, at, "first-program"),
        (Some("s0".into()), None, Some(Home::Own))
    );
    assert_eq!(
        remembered(Some(&json!("s0")), false, at, "first-program"),
        (Some("s0".into()), None, Some(Home::Theirs))
    );
    assert_eq!(remembered(None, false, at, "first-program"), (None, None, None));
}

#[test]
fn a_turn_costs_the_increase_in_its_conversations_total_even_when_read_twice() {
    let mut kept = Value::Null;
    for (turn, resumed, total, expected) in [
        ("a", false, Some(5.80512), Some(5.80512)),
        ("a", true, Some(5.80512), Some(5.80512)),
        ("b", true, Some(6.43), Some(0.62488)),
        ("b", true, Some(6.43), Some(0.62488)),
        ("c", true, Some(6.43), Some(0.0)),
        ("d", true, Some(1.02), Some(1.02)),
        ("e", true, None, None),
        ("f", true, Some(1.25), Some(0.23)),
        ("g", false, Some(2.0), Some(2.0)),
        ("h", false, None, None),
        ("i", true, Some(3.0), Some(3.0)),
        ("j", true, Some(-1.0), Some(0.0)),
    ] {
        let mut next = json!({"session":"s"});
        let cost = work::remembered::turn_cost(turn, total, resumed.then_some(&kept), &mut next);
        match (cost, expected) {
            (Some(got), Some(want)) => assert!((got - want).abs() < 0.00001, "{turn}: {got} wanted {want}"),
            _ => assert_eq!(cost, expected, "{turn}"),
        }
        kept = next;
    }
    for old in [json!("s"), json!({"session":"s"})] {
        let mut next = json!({"session":"s"});
        assert_eq!(work::remembered::turn_cost("a", Some(1.25), Some(&old), &mut next), Some(1.25));
    }
}
