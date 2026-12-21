//! Colours of the palette dropped from a text, keeping its words, case for
//! case with the client (`crates/kernel/tests/cases/inkcases.json`).

use kernel::inked::{PALETTE, unmarked};
use serde_json::Value;

fn table() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cases/inkcases.json");
    let kept = std::fs::read_to_string(path).expect("the table of colours is in the client's sources");
    serde_json::from_str(&kept).expect("the table is the palette and its cases")
}

#[test]
fn the_palette_is_the_clients() {
    let table = table();
    let names: Vec<&str> =
        table["palette"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect();
    assert_eq!(names, PALETTE);
}

#[test]
fn a_colour_of_the_palette_is_dropped_and_anything_else_kept_case_for_case() {
    let table = table();
    let cases = table["plain"].as_array().unwrap();
    assert!(cases.len() > 5, "the table is there");
    for case in cases {
        let (text, plain) = (case[0].as_str().unwrap(), case[1].as_str().unwrap());
        assert_eq!(unmarked(text), plain, "{text}");
    }
}

#[test]
fn a_text_with_no_colour_is_handed_back_as_it_is() {
    assert!(matches!(unmarked("plain <b>words</b>"), std::borrow::Cow::Borrowed(_)));
}
