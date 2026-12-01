//! The tokens, trees and components the client checks too
//! (`ui/src/designcases.json`): each read here comes to what its case says,
//! kept or refused in the same sentence.

use design::{component, tokens, tree};
use serde_json::Value;

/// The table the client reads too.
fn table() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../ui/src/designcases.json");
    let kept = std::fs::read_to_string(path).expect("the table of design cases is in the client's sources");
    serde_json::from_str(&kept).expect("the table is a mapping of cases")
}

/// Every case whose sentence is not the one it came to, each said, so that one run shows them all.
fn held(name: &str, came: Vec<(String, Option<String>, Value)>) {
    let wrong: Vec<String> = came
        .iter()
        .filter(|(_, sentence, meant)| sentence.as_deref() != meant.as_str())
        .map(|(case, sentence, meant)| format!("{case}\n  came: {sentence:?}\n  meant: {meant}"))
        .collect();
    assert!(came.len() > 10, "the table has its {name}");
    assert!(wrong.is_empty(), "{} of the {name} came to something else:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn tokens_are_kept_or_refused_in_their_sentence_case_for_case() {
    let table = table();
    let came = table["tokens"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| (case[0].to_string(), tokens::checked(&case[0]).err(), case[1].clone()))
        .collect();
    held("tokens", came);
}

#[test]
fn a_tree_is_kept_or_refused_in_its_sentence_case_for_case() {
    let table = table();
    let against = tokens::checked(&table["against"]).expect("the tokens trees are checked against");
    let came = table["trees"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| {
            let checked = tree::checked(&case[0], tree::Against { props: &[], tokens: Some(&against) });
            (case[0].to_string(), checked.err(), case[1].clone())
        })
        .collect();
    held("trees", came);
}

#[test]
fn a_component_is_kept_or_refused_in_its_sentence_case_for_case() {
    let table = table();
    let against = tokens::checked(&table["against"]).expect("the tokens components are checked against");
    let came = table["components"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| {
            let checked = component::checked(case[0].as_str().unwrap(), &case[1], Some(&against));
            (case[1].to_string(), checked.err(), case[2].clone())
        })
        .collect();
    held("components", came);
}

#[test]
fn a_tree_checked_with_no_tokens_known_takes_any_reference() {
    let tree =
        serde_json::json!({ "id": "r", "kind": "frame", "style": { "background": "{color.whatever}" } });
    assert!(tree::checked(&tree, tree::Against { props: &[], tokens: None }).is_ok());
}

#[test]
fn tokens_that_would_leave_a_component_wrong_that_was_right_are_refused_naming_it_case_for_case() {
    let table = table();
    let came = table["leaves"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| {
            let was = (!case[0].is_null()).then(|| tokens::checked(&case[0]).expect("what was there checks"));
            let now = tokens::checked(&case[1]).expect("what is written checks");
            let components: Vec<(String, Value)> = case[2]
                .as_object()
                .unwrap()
                .iter()
                .map(|(name, value)| (name.clone(), value.clone()))
                .collect();
            (case[1].to_string(), design::leaves(was.as_ref(), &now, &components).err(), case[3].clone())
        })
        .collect::<Vec<_>>();
    assert!(came.len() >= 5);
    let wrong: Vec<String> = came
        .iter()
        .filter(|(_, sentence, meant)| sentence.as_deref() != meant.as_str())
        .map(|(case, sentence, meant)| format!("{case}\n  came: {sentence:?}\n  meant: {meant}"))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_screen_is_kept_or_refused_in_its_sentence_case_for_case() {
    let table = table();
    let against = tokens::checked(&table["against"]).expect("the tokens screens are checked against");
    let came = table["screens"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| {
            let checked = design::screen::checked(case[0].as_str().unwrap(), &case[1], Some(&against));
            (case[1].to_string(), checked.err(), case[2].clone())
        })
        .collect();
    held("screens", came);
}

#[test]
fn a_canvas_is_kept_or_refused_in_its_sentence_case_for_case() {
    let table = table();
    let came = table["canvas"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| {
            let screens: Option<Vec<String>> = case[1]
                .as_array()
                .map(|names| names.iter().map(|name| name.as_str().unwrap().to_string()).collect());
            let checked = design::canvas::checked(&case[0], screens.as_deref());
            (case[0].to_string(), checked.err(), case[2].clone())
        })
        .collect();
    held("canvas", came);
}
