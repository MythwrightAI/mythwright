//! A page's branches as plain values (card 1221, P7; `kernel::topics::branch`): what a branch's name may be, what a
//! branch is a copy of and what choosing it writes, and which rows of the topics' table are in no tree.

use kernel::topics::branch::{CARRIED, OF, apart, carried, line_home, named, same_name};
use serde_json::{Map, Value, json};

fn data(value: Value) -> Map<String, Value> {
    value.as_object().unwrap().clone()
}

#[test]
fn a_branchs_name_is_words_their_spaces_folded_and_sixty_characters_at_most() {
    let cases: &[(&str, Result<&str, &str>)] = &[
        ("Calm", Ok("Calm")),
        ("  Very   calm ", Ok("Very calm")),
        ("", Err("A branch is called something")),
        ("   ", Err("A branch is called something")),
        (&"x".repeat(61), Err("60 characters at most")),
    ];
    for (said, wanted) in cases {
        match (named(said), wanted) {
            (Ok(name), Ok(wanted)) => assert_eq!(name, *wanted, "{said:?}"),
            (Err(why), Err(wanted)) => assert!(why.contains(wanted), "{said:?}: {why}"),
            (got, wanted) => panic!("{said:?}: {got:?}, wanted {wanted:?}"),
        }
    }
    assert_eq!(named(&"é".repeat(60)).unwrap().chars().count(), 60);
    assert!(
        same_name("Calm", "  calm") && same_name("Very  Calm", "very calm") && !same_name("Calm", "Bold")
    );
}

#[test]
fn a_branch_carries_the_pages_text_and_settings_each_said_as_nothing_where_it_says_none() {
    let page = data(json!({
        "title": "Shop", "body": "Words.", "icon": "📘", "page_width": "width.wide", "page_web": true,
        "cover": "gradient:dusk", "discussion": true,
    }));
    let copy = carried(&page);
    assert_eq!(copy.len(), CARRIED.len());
    assert_eq!(copy["body"], "Words.");
    assert_eq!(copy["page_width"], "width.wide");
    assert_eq!(copy["page_web"], true);
    assert_eq!(copy["cover"], "gradient:dusk");
    assert_eq!(copy["page_template"], Value::Null, "nothing said is nothing written, so a choice clears it");
    for own in ["title", "icon", "discussion", "summary", "workspace", "project", "parent"] {
        assert!(!copy.contains_key(own), "{own} is the page's own");
    }
    // A text is words, if none.
    assert_eq!(carried(&Map::new())["body"], "");
}

#[test]
fn a_branch_and_a_parts_row_are_in_no_tree_and_any_other_page_is() {
    assert!(!apart(&data(json!({ "title": "Shop" }))));
    assert!(!apart(&data(json!({ "title": "Shop", OF: "" }))));
    assert!(apart(&data(json!({ "title": "Shop", OF: "@-topics-1" }))));
    assert!(apart(&data(json!({ "title": "Board", "home": "board" }))));
    assert_eq!(line_home(None, None), None);
    assert_eq!(line_home(None, Some("")), None);
    assert_eq!(line_home(None, Some("@-topics-1")).as_deref(), Some("branch"));
    assert_eq!(line_home(Some("board".into()), Some("@-topics-1")).as_deref(), Some("board"));
}
