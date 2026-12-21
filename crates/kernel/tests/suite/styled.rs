//! A page's blocks' keys of style (card 1221, spec 1246 q5 and q10) as plain text, held to the cases the client reads
//! too (`crates/kernel/tests/cases/blockstylecases.json`): each key read as written and against a library, and the sheet a site lays them
//! out by at each width.

use kernel::topics::styled::{self, Library};
use serde_json::Value;

fn cases() -> Value {
    let path = format!("{}/tests/cases/blockstylecases.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn a_blocks_keys_are_read_as_the_client_reads_them() {
    let cases = cases();
    let tokens = cases["library"]["tokens"].clone();
    let kind_of = |path: &str| tokens[path].as_str().map(str::to_string);
    let nothing = |_: &str| None;
    let widths: Vec<String> = cases["library"]["breakpoints"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one.as_str().unwrap().into())
        .collect();
    let library = Library { kind_of: &kind_of, breakpoints: &widths };
    let none = Library { kind_of: &nothing, breakpoints: &[] };
    for case in cases["keys"].as_array().unwrap() {
        let pairs: Vec<(String, String)> = case["keys"]
            .as_array()
            .unwrap()
            .iter()
            .map(|pair| (pair[0].as_str().unwrap().into(), pair[1].as_str().unwrap().into()))
            .collect();
        let held = match &case["library"] {
            Value::Bool(true) => Some(&library),
            Value::String(said) if said == "none" => Some(&none),
            _ => None,
        };
        let read: Vec<Value> = styled::read(case["lang"].as_str().unwrap(), &pairs, held)
            .iter()
            .map(|one| one.as_value())
            .collect();
        assert_eq!(Value::Array(read), case["read"], "{}", case["says"]);
    }
}

#[test]
fn the_sheet_a_site_lays_keys_out_by_is_the_clients() {
    for case in cases()["sheets"].as_array().unwrap() {
        let widths: Vec<(String, u32)> = case["widths"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| (one[0].as_str().unwrap().into(), one[1].as_u64().unwrap() as u32))
            .collect();
        assert_eq!(styled::sheet(&widths), case["css"].as_str().unwrap(), "{}", case["says"]);
    }
}

#[test]
fn a_key_is_one_of_seven_or_one_of_them_said_at_a_width() {
    assert_eq!(styled::key_of("spacing"), Some(("spacing", None)));
    assert_eq!(styled::key_of("at.phone.columns"), Some(("columns", Some("phone"))));
    assert_eq!(styled::key_of("at.phone.colour"), None);
    assert_eq!(styled::key_of("at..columns"), None);
    assert!(styled::is_style_key("at.anything") && !styled::is_style_key("padding"));
}
