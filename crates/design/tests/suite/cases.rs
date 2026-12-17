//! The tokens, trees and components the client checks too
//! (`crates/design/tests/cases/designcases.json`): each read here comes to what its case says,
//! kept or refused in the same sentence.

use design::{component, tokens, tree};
use serde_json::Value;

/// The table the client reads too.
fn table() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cases/designcases.json");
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
            let components: Option<Vec<String>> = case
                .get(3)
                .and_then(Value::as_array)
                .map(|names| names.iter().map(|name| name.as_str().unwrap().to_string()).collect());
            let checked = design::canvas::checked(&case[0], screens.as_deref(), components.as_deref());
            (case[0].to_string(), checked.err(), case[2].clone())
        })
        .collect();
    held("canvas", came);
}

#[test]
fn an_instance_comes_to_its_component_with_its_variant_props_overrides_and_slots_case_for_case() {
    let table = table();
    let cases = table["resolve"].as_array().expect("the table has instances resolved");
    assert!(cases.len() >= 6, "the table has its instances resolved");
    let wrong: Vec<String> = cases
        .iter()
        .filter_map(|case| {
            let components: std::collections::BTreeMap<String, Value> = case[1]
                .as_object()
                .unwrap()
                .iter()
                .map(|(name, value)| (name.clone(), value.clone()))
                .collect();
            let came = design::instance::resolve(&case[0], &components).as_value();
            (came != case[2]).then(|| format!("{}\n  came: {came}\n  meant: {}", case[0], case[2]))
        })
        .collect();
    assert!(
        wrong.is_empty(),
        "{} of the instances came to something else:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn a_component_that_would_hold_itself_is_refused_naming_the_loop_case_for_case() {
    let table = table();
    let cases = table["loops"].as_array().expect("the table has its loops");
    assert!(cases.len() >= 4, "the table has its loops");
    let wrong: Vec<String> = cases
        .iter()
        .filter_map(|case| {
            let others: Vec<(String, Value)> = case[2]
                .as_object()
                .unwrap()
                .iter()
                .map(|(name, value)| (name.clone(), value.clone()))
                .collect();
            let came = design::instance::loops(case[0].as_str().unwrap(), &case[1], &others).err();
            (came.as_deref() != case[3].as_str())
                .then(|| format!("{}\n  came: {came:?}\n  meant: {}", case[1], case[3]))
        })
        .collect();
    assert!(wrong.is_empty(), "{} of the loops came to something else:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn what_an_interaction_names_is_there_or_refused_in_its_sentence_case_for_case() {
    let table = table();
    let against = tokens::checked(&table["against"]).expect("the tokens prototypes are checked against");
    let came = table["prototypes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| {
            let (kind, name, value, reach) =
                (case[0].as_str().unwrap(), case[1].as_str().unwrap(), &case[2], &case[3]);
            let screens: Option<Vec<String>> = reach["screens"]
                .as_array()
                .map(|names| names.iter().map(|name| name.as_str().unwrap().to_string()).collect());
            let components: Option<Vec<(String, Value)>> = reach["components"]
                .as_object()
                .map(|all| all.iter().map(|(name, value)| (name.clone(), value.clone())).collect());
            let reach =
                design::prototype::Reach { screens: screens.as_deref(), components: components.as_deref() };
            let of = match kind {
                "component" => design::prototype::Of::Component(value),
                _ => design::prototype::Of::Screen,
            };
            let checked = match kind {
                "component" => component::checked(name, value, Some(&against)).map(|_| ()),
                _ => design::screen::checked(name, value, Some(&against)).map(|_| ()),
            }
            .and_then(|()| design::prototype::reaches(name, &value["root"], of, reach));
            (value.to_string(), checked.err(), case[4].clone())
        })
        .collect();
    held("prototypes", came);
}
