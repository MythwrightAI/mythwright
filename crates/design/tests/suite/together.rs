//! Two people editing one design at once (D8), held to the client's by
//! one table of cases (`crates/design/tests/cases/designtogethercases.json`): saves merged by
//! node id, property by property, the later save's where both changed one;
//! one person's undo over what others did since; and where a pinned
//! comment stands as its node moves or is taken away.

use design::merged::{together, undone};
use design::pinned::{Pinned, pinned};
use serde_json::{Value, json};

/// The table the client reads too.
fn table() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cases/designtogethercases.json");
    let kept = std::fs::read_to_string(path).expect("the table of cases is in the client's sources");
    serde_json::from_str(&kept).expect("the table is a mapping of cases")
}

/// Every case that came to something else, each said, so that one run shows them all.
fn held(name: &str, came: Vec<(String, Value, Value)>) {
    let wrong: Vec<String> = came
        .iter()
        .filter(|(_, came, meant)| came != meant)
        .map(|(says, came, meant)| format!("{says}\n  came: {came}\n  meant: {meant}"))
        .collect();
    assert!(came.len() >= 5, "the table has its {name}");
    assert!(wrong.is_empty(), "{} of the {name} came to something else:\n{}", wrong.len(), wrong.join("\n"));
}

fn text(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap() + "\n"
}

fn read(text: Option<String>) -> Value {
    text.map(|text| serde_json::from_str(&text).unwrap()).unwrap_or(Value::Null)
}

#[test]
fn saves_made_at_once_merge_by_node_and_property_the_later_winning_case_for_case() {
    let came = table()["merge"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| {
            let path = case["path"].as_str().unwrap();
            let merged =
                together(path, Some(&text(&case["base"])), Some(&text(&case["now"])), &text(&case["saved"]));
            (case["says"].to_string(), read(merged.text), case["then"].clone())
        })
        .collect();
    held("merges", came);
}

#[test]
fn an_undo_takes_back_only_ones_own_change_case_for_case() {
    let came = table()["undo"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| {
            let path = case["path"].as_str().unwrap();
            let went = undone(path, &text(&case["now"]), &text(&case["before"]), &text(&case["after"]));
            (case["says"].to_string(), read(went.text), case["then"].clone())
        })
        .collect();
    held("undos", came);
}

#[test]
fn a_pin_follows_its_node_and_is_gone_with_it_case_for_case() {
    let came = table()["pins"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| {
            let stands = match pinned(&case["tree"], case["node"].as_str()) {
                Pinned::Frame => json!({ "frame": true }),
                Pinned::Node { within } => json!({ "within": within }),
                Pinned::Gone => json!({ "gone": true }),
            };
            (case["says"].to_string(), stands, case["then"].clone())
        })
        .collect();
    held("pins", came);
}

#[test]
fn a_designers_landing_still_keeps_the_persons_whole_node_where_both_changed_it() {
    let base = json!({ "name": "home", "device": "phone", "root": { "id": "root", "kind": "frame", "children": [
        { "id": "title", "kind": "text", "props": { "text": "Shop" } } ] } });
    let mut mine = base.clone();
    mine["root"]["children"][0]["props"]["text"] = json!("Our shop");
    let mut theirs = base.clone();
    theirs["root"]["children"][0]["style"] = json!({ "color": "{color.accent}" });
    let landed = design::merged::merge(
        "design/screens/home.json",
        Some(&text(&base)),
        Some(&text(&mine)),
        &text(&theirs),
    );
    assert_eq!(read(landed.text), mine, "the person's node, whole");
    assert_eq!(landed.kept, ["title"]);
}
