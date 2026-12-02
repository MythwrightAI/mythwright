//! The search's settings: each with its default, read as it is given, and
//! refused with a sentence where it is given wrong.

use search::Tuning;
use search::tuning::{changed, typed};
use serde_json::{Map, Value, json};

fn said(value: Value) -> Map<String, Value> {
    value.as_object().unwrap().clone()
}

#[test]
fn every_setting_has_a_default_and_is_read_as_it_is_said() {
    let usual = Tuning::default();
    assert_eq!(Tuning::read(&Map::new()).unwrap(), usual);
    assert_eq!(
        (usual.index.as_str(), usual.analysis.clone()),
        ("fts5", vec!["words".to_string(), "parts".to_string()])
    );
    assert_eq!((usual.title, usual.body, usual.here, usual.typos), (6.0, 1.0, 1.5, true));
    let tuned = Tuning::read(&said(json!({
        "weight.title": 2,
        "analysis": ["stems"],
        "recent.half_life": "7d",
        "kind.recipe": 3,
        "kind.message": 0.5,
        "typos": false,
        "most_read": 50,
    })))
    .unwrap();
    assert_eq!(tuned.title, 2.0);
    assert_eq!(tuned.analysis, ["stems"]);
    assert!(!tuned.parts());
    assert_eq!(tuned.half_life, 7 * 86_400_000);
    assert_eq!(
        (tuned.kind("recipe"), tuned.kind("message"), tuned.kind("card"), tuned.kind("unheard")),
        (3.0, 0.5, 1.1, 1.0)
    );
    assert!(!tuned.typos);
    assert_eq!(tuned.most_read, 50);
    // Shown each with what it is now and where nobody says.
    let shown = tuned.shown();
    let title = shown.iter().find(|one| one.name == "weight.title").unwrap();
    assert_eq!((&title.value, &title.default), (&json!(2.0), &json!(6.0)));
    assert!(shown.iter().any(|one| one.name == "kind.recipe" && one.default == json!(1.0)));
    assert!(shown.iter().all(|one| !one.sentence.is_empty()));
}

#[test]
fn a_setting_given_wrong_is_refused_with_a_sentence() {
    for (wrong, says) in [
        (json!({ "weight.title": "lots" }), "`weight.title` is a number from 0 to 1000"),
        (json!({ "weight.body": -1 }), "`weight.body` is a number from 0 to 1000"),
        (json!({ "analysis": ["words", "stems"] }), "says how words are split once"),
        (json!({ "analysis": ["parts"] }), "says how words are split once"),
        (json!({ "analysis": ["letters"] }), "`letters` is no way of splitting"),
        (json!({ "recent.half_life": "soon" }), "`recent.half_life`"),
        (json!({ "typos": "maybe" }), "`typos` is `true` or `false`"),
        (json!({ "most_read": 0 }), "`most_read` is a whole number from 1"),
        (json!({ "kind.": 2 }), "names no kind"),
        (json!({ "colour": "blue" }), "`colour` is no setting of the search's"),
    ] {
        let refused = Tuning::read(&said(wrong.clone())).unwrap_err();
        assert!(refused.contains(says), "{wrong}: {refused}");
    }
}

#[test]
fn settings_changed_keep_what_was_said_and_nothing_puts_one_back_to_its_default() {
    let kept = said(json!({ "weight.title": 2, "typos": false }));
    let now = changed(&kept, &said(json!({ "typos": null, "weight.here": 3 }))).unwrap();
    assert_eq!(Value::Object(now), json!({ "weight.title": 2, "weight.here": 3 }));
    assert!(changed(&kept, &said(json!({ "weight.here": "x" }))).is_err());
    // As typed on a command line.
    assert_eq!(typed("weight.title", "8"), json!(8.0));
    assert_eq!(typed("typos", "off"), json!(false));
    assert_eq!(typed("analysis", "stems,parts"), json!(["stems", "parts"]));
    assert_eq!(typed("recent.half_life", "7d"), json!("7d"));
    assert_eq!(typed("kind.card", "2"), json!(2.0));
    assert_eq!(typed("weight.title", "default"), Value::Null);
}
