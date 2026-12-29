//! Which blueprints what a setting is handed names to be begun, and what each is handed there (`behaviour::naming`).

use behaviour::Setting;
use behaviour::naming::handed;
use serde_json::{Value, json};

fn setting(offers: Option<&str>, cells: &[&str]) -> Setting {
    serde_json::from_value(json!({
        "name": "a", "kind": "any", "sentence": "", "optional": true, "offers": offers, "offers_in": cells,
    }))
    .unwrap()
}

/// Each blueprint `setting` finds in `value`, with what it is handed.
fn begun(setting: &Setting, value: Value) -> Value {
    setting.begins(&value).into_iter().map(|one| json!([one.name, one.with])).collect()
}

#[test]
fn a_setting_names_blueprints_whole_or_in_the_cells_of_each_row_it_is_handed() {
    let whole = setting(Some("blueprints"), &[]);
    assert_eq!(begun(&whole, json!("a@1, b")), json!([["a@1", {}], ["b", {}]]));
    assert_eq!(begun(&whole, json!(["a@1", "b"])), json!([["a@1", {}], ["b", {}]]));

    let cells = setting(None, &["does", "review"]);
    let rows = json!([
        { "does": "a@1", "title": "c@1", "with": ["review=b@2", "steps = x, y"] },
        { "review": ["b@1"], "with": { "pool": 2 } },
        "d@1",
    ]);
    let wanted = json!([["a@1", { "review": "b@2", "steps": "x, y" }], ["b@1", { "pool": 2 }]]);
    assert_eq!(begun(&cells, rows.clone()), wanted);
    assert_eq!(begun(&cells, rows[0].clone()), json!([wanted[0]]), "a row alone is read as one of a list");

    // One that says neither names none, whatever it is handed.
    assert_eq!(begun(&setting(None, &[]), rows), json!([]));
    assert_eq!(begun(&cells, json!("a@1")), json!([]));
}

#[test]
fn a_word_said_for_something_else_names_no_blueprint_where_it_is_one_and_does_in_any_other_cell() {
    let words = |of: &str| [(of.to_string(), vec!["work".to_string(), "usual".into()])].into();
    let whole = Setting { words: words("a"), ..setting(Some("blueprints"), &[]) };
    assert_eq!(begun(&whole, json!(["usual", "b@1", "c"])), json!([["b@1", {}], ["c", {}]]));

    let cells = Setting { words: words("does"), ..setting(None, &["does", "review"]) };
    assert_eq!(begun(&cells, json!([{ "does": "work", "review": "work" }])), json!([["work", {}]]));
    // With a version it is a blueprint's, whatever the word.
    assert_eq!(begun(&cells, json!({ "does": "work@2" })), json!([["work@2", {}]]));
}

#[test]
fn what_a_row_hands_is_a_mapping_or_lines_of_a_name_and_a_value() {
    let cases = [
        (json!({ "a": [1] }), json!({ "a": [1] })),
        (json!(["a=b=c", " d = e ", "no value"]), json!({ "a": "b=c", "d": "e" })),
        (json!("a=b"), json!({})),
        (json!(null), json!({})),
    ];
    for (with, wanted) in cases {
        assert_eq!(Value::Object(handed(&with)), wanted, "{with}");
    }
}
