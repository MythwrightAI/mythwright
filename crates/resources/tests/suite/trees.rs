//! A workspace's tree as plain values, held to the table of cases the client holds too (`crates/resources/tests/cases/treecases.json`).

use resources::tree::{Op, apply, checked, drawn};
use serde_json::{Value, json};

fn cases() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cases/treecases.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn a_tree_is_drawn_as_the_cases_say() {
    for case in cases()["drawn"].as_array().unwrap() {
        let tree = checked(&case["tree"]).unwrap();
        let implied: Vec<String> = serde_json::from_value(case["implied"].clone()).unwrap();
        let drawn: Vec<Value> = drawn(&tree, &implied).iter().map(|node| node.to_value()).collect();
        assert_eq!(Value::Array(drawn), case["drawn"], "{}", case["said"]);
    }
}

#[test]
fn each_operation_comes_to_what_the_cases_say_or_is_refused_in_their_words() {
    for case in cases()["apply"].as_array().unwrap() {
        let said = &case["said"];
        let kept = (!case["tree"].is_null()).then(|| checked(&case["tree"]).unwrap());
        let seen: Vec<String> = serde_json::from_value(case["seen"].clone()).unwrap();
        let came = Op::read(&case["op"]).and_then(|op| apply(kept.as_ref(), &seen, &op));
        match case.get("refused") {
            Some(refused) => assert_eq!(came.unwrap_err(), refused.as_str().unwrap(), "{said}"),
            None => {
                let applied = came.unwrap_or_else(|why| panic!("{said}: {why}"));
                assert!(applied.changed, "{said}");
                assert_eq!(applied.tree.to_value()["items"], case["items"], "{said}");
                assert_eq!(applied.done, case.get("done").cloned().unwrap_or(Value::Null), "{said}");
            }
        }
    }
}

#[test]
fn a_change_that_comes_to_what_is_kept_changes_nothing() {
    let kept = checked(&json!({ "next": 2, "items": [{ "thing": "project:shop" }, { "folder": "w1", "name": "Making", "items": [] }] })).unwrap();
    let still =
        apply(Some(&kept), &[], &Op::read(&json!({ "op": "move", "nodes": ["w1"] })).unwrap()).unwrap();
    assert!(!still.changed);
    let named = apply(
        Some(&kept),
        &[],
        &Op::read(&json!({ "op": "name", "folder": "w1", "name": "Making" })).unwrap(),
    )
    .unwrap();
    assert!(!named.changed);
}

#[test]
fn a_tree_is_held_to_its_caps() {
    let folders: Vec<Value> =
        (1..=500).map(|n| json!({ "folder": format!("w{n}"), "name": format!("F{n}") })).collect();
    let full = checked(&json!({ "items": folders })).unwrap();
    let refused = apply(Some(&full), &[], &Op::read(&json!({ "op": "folder", "name": "One more" })).unwrap())
        .unwrap_err();
    assert_eq!(refused, "A tree holds 500 folders at most, and this one would hold 501.");
    let things: Vec<Value> = (1..=2000).map(|n| json!({ "thing": format!("link:project:p{n}") })).collect();
    let crowded = checked(&json!({ "items": things })).unwrap();
    let refused =
        apply(Some(&crowded), &[], &Op::read(&json!({ "op": "link", "address": "project:shop" })).unwrap())
            .unwrap_err();
    assert_eq!(refused, "A tree holds 2000 things and folders at most, and this one would hold 2001.");
}

#[test]
fn what_is_kept_wrong_is_said_so() {
    assert!(
        checked(&json!({ "items": [{ "thing": "board" }] }))
            .unwrap_err()
            .contains("is no thing of a workspace's tree")
    );
    assert!(
        checked(&json!({ "items": [{ "thing": "project:shop" }, { "thing": "project:shop" }] }))
            .unwrap_err()
            .contains("twice")
    );
    assert!(checked(&json!({ "items": [{ "folder": "f1", "name": "Outline's" }] })).is_err());
}
