//! What a pinned tab shows (`kernel::pinned`), case for case with the
//! table the client reads: the line each is known by, the sentence the
//! rest are refused in, and a key read back to what it was said of.

use kernel::pinned::{LONGEST, Pinned, checked};
use serde_json::{Value, json};

fn table() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../ui/src/pinnedcases.json");
    let kept = std::fs::read_to_string(path).expect("the table of tabs is in the client's sources");
    serde_json::from_str(&kept).expect("the table is a list of cases")
}

#[test]
fn a_tab_is_known_by_its_key_or_refused_in_its_sentence_case_for_case() {
    let table = table();
    assert_eq!(table["longest"], json!(LONGEST), "the client holds a word to what is kept");
    let cases = table["cases"].as_array().unwrap();
    assert!(cases.len() > 20, "the table is there");
    for case in cases {
        let came = checked(&case[0]);
        assert_eq!(came.as_ref().ok().map(Pinned::key).as_deref(), case[1].as_str(), "{}", case[0]);
        assert_eq!(came.as_ref().err().map(String::as_str), case[2].as_str(), "{}", case[0]);
    }
}

#[test]
fn a_key_comes_back_to_the_tab_it_was_said_of_but_for_what_is_not_part_of_it() {
    for case in table()["cases"].as_array().unwrap().iter().filter(|case| case[1].is_string()) {
        let tab = checked(&case[0]).unwrap();
        let back = Pinned::from_key(&tab.key()).unwrap();
        // A wiki's page is known by its id: what it was called is said beside it, and is no part of its key.
        assert_eq!(back, Pinned { title: None, wiki: None, ..tab }, "{}", case[0]);
    }
    assert_eq!(Pinned::from_key("board:shop#Mine").unwrap().view.as_deref(), Some("Mine"));
    assert!(Pinned::from_key("activity:shop").unwrap_err().contains("said as `activity` alone"));
    assert!(Pinned::from_key("settings").unwrap_err().starts_with("`settings` is no page"));
    assert!(Pinned::from_key("table:shop").unwrap_err().contains("says its `name`"));
}

#[test]
fn a_tab_is_of_the_project_it_names_and_a_projects_own_page_of_that_project() {
    let of = |said: Value| checked(&said).unwrap().project_of().map(str::to_string);
    assert_eq!(of(json!({ "kind": "board", "project": "shop" })).as_deref(), Some("shop"));
    assert_eq!(of(json!({ "kind": "project", "id": "shop" })).as_deref(), Some("shop"));
    assert_eq!(of(json!({ "kind": "activity" })), None);
    assert_eq!(of(json!({ "kind": "topic", "id": "factory-topics-1" })), None);
}
