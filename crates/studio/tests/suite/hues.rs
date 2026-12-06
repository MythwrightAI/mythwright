//! The colour each option of a choice is drawn in (`typed::hues`), as
//! plain values: what a colour is, what a declaration says, what somebody
//! chooses and how it stands over the declaration, follows an option
//! renamed and is kept when the table is declared again.

use std::collections::BTreeMap;

use serde_json::json;
use typed::Field;
use typed::hues::{
    HUES, choose, columns_chosen, columns_said, declared, given, hue, of, of_columns, read, renamed,
    uncoloured,
};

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

fn status() -> Field {
    let of = ["backlog", "ready", "blocked", "done"].map(String::from).to_vec();
    let mut status = Field::plain("status".into(), "choice".into(), of);
    status.colours = BTreeMap::from([("backlog".into(), "grey".into()), ("done".into(), "green".into())]);
    status
}

#[test]
fn a_boards_columns_are_drawn_as_chosen_else_declared_left_to_right_and_a_column_with_neither_in_none() {
    let mut status = status();
    status.colours_chosen.insert("done".into(), "pink".into());
    status.colours_chosen.insert("blocked".into(), "red".into());
    let drawn = of_columns(&status);
    let said: Vec<(&str, &str)> = drawn.iter().map(|(column, hue)| (column.as_str(), hue.as_str())).collect();
    assert_eq!(said, [("backlog", "grey"), ("blocked", "red"), ("done", "pink")]);
}

#[test]
fn a_colour_said_of_a_boards_column_is_refused_naming_the_column_or_the_columns_there_are() {
    let status = status();
    let wanted = |said: serde_json::Value| columns_chosen(&status, said.as_object().unwrap());
    let chosen = wanted(json!({ "done": "Gray", "ready": null, "blocked": "" })).unwrap();
    assert_eq!(serde_json::Value::Object(chosen), json!({ "done": "grey", "ready": null, "blocked": null }));
    let said = wanted(json!({ "done": "teal" })).unwrap_err().message;
    assert!(
        said.starts_with("the column `done` cannot be drawn in `teal`: the colours are default, grey"),
        "{said}"
    );
    let said = wanted(json!({ "shipped": "green" })).unwrap_err().message;
    assert_eq!(
        said,
        "`shipped` is not a column of this board; its columns are: backlog, ready, blocked, done"
    );
}

#[test]
fn what_the_command_line_says_of_a_columns_colour_is_a_column_and_a_colour_or_declared_again() {
    let said = columns_said(&["done=green", " review = Purple ", "ready=declared", "blocked="]).unwrap();
    let said = serde_json::Value::Object(said);
    assert_eq!(said, json!({ "done": "green", "review": "Purple", "ready": null, "blocked": null }));
    let wrong = columns_said(&["green"]).unwrap_err();
    assert!(wrong.starts_with("`--colour green` says a column and its colour"), "{wrong}");
}

#[test]
fn a_choice_kept_with_no_colours_is_given_those_now_declared_of_what_it_offers_and_one_with_some_is_not() {
    let declared = status();
    let mut kept = vec![Field { colours: BTreeMap::new(), ..status() }];
    kept[0].of.retain(|column| column != "done");
    kept[0].colours_chosen.insert("backlog".into(), "brown".into());
    assert!(uncoloured(&declared, &kept));
    assert_eq!(given(&mut kept, std::slice::from_ref(&declared)), ["status"]);
    assert_eq!(kept[0].colours, BTreeMap::from([("backlog".to_string(), "grey".to_string())]));
    assert_eq!(of(&kept[0], "backlog"), Some("brown"), "what somebody chose stands over it");
    // Given once, it is not given again; nor is a column of its own, nor one nothing declared offers.
    assert!(!uncoloured(&declared, &kept));
    let theirs = vec![Field { colours: BTreeMap::new(), of: vec!["waiting".into()], ..status() }];
    assert!(!uncoloured(&declared, &theirs));
}
