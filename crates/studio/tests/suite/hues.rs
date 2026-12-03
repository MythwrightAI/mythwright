//! The colour each option of a choice is drawn in (`typed::hues`), as
//! plain values: what a colour is, what a declaration says, what somebody
//! chooses and how it stands over the declaration, follows an option
//! renamed and is kept when the table is declared again.

use std::collections::BTreeMap;

use serde_json::json;
use typed::Field;
use typed::hues::{HUES, choose, declared, hue, of, read, renamed};

fn stage() -> Field {
    Field::plain("stage".into(), "choice".into(), vec!["new".into(), "old".into()])
}

#[test]
fn a_colour_is_one_of_ten_by_name_in_any_case_and_gray_is_grey() {
    assert_eq!(HUES.len(), 10);
    for (written, kept) in
        [("red", "red"), (" Red ", "red"), ("gray", "grey"), ("GREY", "grey"), ("default", "default")]
    {
        assert_eq!(hue(written).unwrap(), kept, "{written}");
    }
    for wrong in ["", "teal", "accent", "#ff0000", "amber"] {
        let said = hue(wrong).unwrap_err().message;
        assert!(
            said.contains("no colour an option is drawn in; there are: default, grey"),
            "{wrong}: {said}"
        );
    }
}

#[test]
fn a_declaration_says_a_colour_of_options_a_choice_offers_and_of_nothing_else() {
    let of = ["passed".to_string(), "failed".to_string()];
    let said = json!({ "Failed": "RED", "passed": "green" });
    assert_eq!(
        declared("result", "choice", &of, Some(&said)).unwrap(),
        BTreeMap::from([
            ("failed".to_string(), "red".to_string()),
            ("passed".to_string(), "green".to_string())
        ])
    );
    assert!(declared("result", "choice", &of, None).unwrap().is_empty());
    for (kind, said, words) in [
        (
            "choice",
            json!({ "cancelled": "red" }),
            "of `cancelled`, which is not one of what it offers: passed, failed",
        ),
        ("choice", json!({ "failed": "teal" }), "and `teal` is no colour"),
        ("choice", json!(["red"]), "which says a colour for each option"),
        ("text", json!({ "failed": "red" }), "and it is a `text`"),
    ] {
        let wrong = declared("result", kind, &of, Some(&said)).unwrap_err().message;
        assert!(wrong.starts_with("the field `result` says `colours`"), "{wrong}");
        assert!(wrong.contains(words), "{words}: {wrong}");
    }
}

#[test]
fn what_somebody_chooses_stands_over_the_declaration_until_let_go_and_follows_an_option_renamed() {
    let mut field = stage();
    field.colours = BTreeMap::from([("old".to_string(), "red".to_string())]);
    assert_eq!((of(&field, "new"), of(&field, "old")), (None, Some("red")));
    let chosen = read(&field, &json!({ "old": "blue", "new": "green" })).unwrap();
    choose(&mut field, &chosen);
    assert_eq!((of(&field, "new"), of(&field, "old")), (Some("green"), Some("blue")));
    let let_go = read(&field, &json!({ "old": null })).unwrap();
    choose(&mut field, &let_go);
    assert_eq!(of(&field, "old"), Some("red"), "let go, the declaration's again");
    renamed(&mut field, "new", "fresh");
    assert_eq!(field.colours_chosen, BTreeMap::from([("fresh".to_string(), "green".to_string())]));
    for (said, words) in [
        (json!({ "older": "red" }), "`older` is not something `stage` offers: new, old"),
        (json!({ "old": "teal" }), "`teal` is no colour"),
        (json!("red"), "`colours` says a colour for each option"),
    ] {
        assert!(read(&field, &said).unwrap_err().message.contains(words), "{words}");
    }
    let title = Field::plain("title".into(), "text".into(), Vec::new());
    assert!(read(&title, &json!({})).unwrap_err().message.contains("only the options of a choice"));
}

#[test]
fn a_field_declared_again_keeps_the_colours_somebody_chose_and_one_kept_before_colours_reads_as_it_did() {
    let mut was = stage();
    was.colours_chosen = BTreeMap::from([("old".to_string(), "pink".to_string())]);
    let mut now = stage();
    now.colours = BTreeMap::from([("old".to_string(), "red".to_string())]);
    typed::chosen::given_back(&mut now, Some(&was));
    assert_eq!(of(&now, "old"), Some("pink"));
    // A field as a program from before colours kept it says none, and is read with none.
    let before: Field =
        serde_json::from_value(json!({ "name": "stage", "kind": "choice", "of": ["new", "old"] })).unwrap();
    assert!(before.colours.is_empty() && before.colours_chosen.is_empty());
    assert_eq!(serde_json::to_value(&before).unwrap().get("colours"), None);
}
