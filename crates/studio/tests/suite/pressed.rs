//! What a press of a button does (`typed::button`), as plain values: what
//! is kept of it as it is said, what nothing said is, what a copy and a
//! declaration come to, and that a button keeps no value.

use serde_json::{Value, json};
use typed::Field;
use typed::button::{Button, declared, given, read};

fn fields() -> Vec<Field> {
    let one = |name: &str, kind: &str, of: &[&str]| {
        Field::plain(name.into(), kind.into(), of.iter().map(|one| one.to_string()).collect())
    };
    vec![
        one("title", "text", &[]),
        one("log", "text", &[]),
        one("seconds", "number", &[]),
        one("parent", "record", &["builds"]),
        one("logs", "button", &[]),
    ]
}

fn kept(said: Value) -> Value {
    json!(read("logs", &said, &fields()).unwrap_or_else(|err| panic!("{said}: {}", err.message)))
}

fn refused(said: Value) -> String {
    read("logs", &said, &fields()).map(|kept| panic!("{said} was kept as {kept:?}")).unwrap_err().message
}

#[test]
fn what_a_press_opens_is_kept_by_the_column_it_goes_by_and_where_with_the_usual_where_nothing_is_said() {
    assert_eq!(kept(Value::Null), json!({ "open": "row", "in": "drawer" }));
    assert_eq!(kept(json!({})), json!({ "open": "row", "in": "drawer" }));
    // A column is said by its name or its heading, and kept by its name; what is not its kind's is dropped.
    assert_eq!(
        kept(json!({ "open": "file", "field": "Log", "link": "https://x.example" })),
        json!({ "open": "file", "field": "log", "in": "drawer" })
    );
    assert_eq!(
        kept(json!({ "open": "record", "field": "parent", "in": "new", "label": " Up " })),
        json!({ "label": "Up", "open": "record", "field": "parent", "in": "new" })
    );
    // A web address opens in a tab, a new one where nothing says.
    assert_eq!(
        kept(json!({ "open": "link", "link": "https://ci.example/{Title}" })),
        json!({ "open": "link", "link": "https://ci.example/{Title}", "in": "new" })
    );
    assert_eq!(
        kept(json!({ "do": { "do": "set", "field": "log", "to": "kept" } })),
        json!({ "do": { "do": "set", "field": "log", "to": "kept" } })
    );
}

#[test]
fn what_no_press_may_do_is_refused_in_a_sentence() {
    let cases = [
        (json!("row"), "as a mapping"),
        (json!({ "opens": "row" }), "which a button does not"),
        (json!({ "open": "sideways" }), "none of: file, record, link, row"),
        (json!({ "open": "file", "field": "seconds" }), "which is not words"),
        (json!({ "open": "file", "field": "gone" }), "there are: title, log"),
        (json!({ "open": "record", "field": "log" }), "which is not a relation"),
        (json!({ "open": "link", "link": "javascript:x" }), "begins `https://`"),
        (json!({ "open": "link", "link": "https://a b" }), "no spaces"),
        (
            json!({ "open": "link", "link": "https://x.example", "in": "drawer" }),
            "only what is the factory's",
        ),
        (json!({ "open": "row", "in": "elsewhere" }), "none of: drawer, same, new"),
        (json!({ "open": "row", "do": { "do": "set", "field": "log", "to": 1 } }), "a press does one"),
        (json!({ "do": { "do": "set", "field": "logs", "to": 1 } }), "no column of the table it may set"),
        (json!({ "do": { "do": "fly" } }), "`then` is what is done"),
        (json!({ "label": "a\nb" }), "on one line"),
    ];
    for (said, words) in cases {
        let why = refused(said.clone());
        assert!(why.contains(words), "{said}: {why}");
    }
}

#[test]
fn a_button_added_does_what_it_is_said_to_or_what_it_is_a_copy_of_and_no_other_kind_says_a_press() {
    let all = fields();
    let like = Field { button: Some(Button { label: "Logs".into(), ..Button::usual() }), ..all[4].clone() };
    assert_eq!(given("more", "button", None, Some(&like), &all).unwrap().unwrap().label, "Logs");
    assert_eq!(given("more", "button", None, None, &all).unwrap(), Some(Button::usual()));
    assert_eq!(given("notes", "text", None, None, &all).unwrap(), None);
    let why = given("notes", "text", Some(&json!({ "open": "row" })), None, &all).unwrap_err().message;
    assert!(why.contains("only a button says what a press does"), "{why}");
    assert_eq!(Button::of(&all[4]), Button::usual());
    assert_eq!(Button::usual().called(&all[4]), "Logs");
}

#[test]
fn a_declared_button_is_checked_against_the_fields_declared_with_it() {
    let mut all = fields();
    declared(&mut all, &[("logs".into(), json!({ "open": "file", "field": "log" }))]).unwrap();
    assert_eq!(all[4].button.as_ref().map(|one| one.field.as_str()), Some("log"));
    let mut all = fields();
    declared(&mut all, &[]).unwrap();
    assert_eq!(all[4].button, Some(Button::usual()));
    let mut all = fields();
    let why = declared(&mut all, &[("title".into(), json!({}))]).unwrap_err().message;
    assert!(why.contains("only a button"), "{why}");
}

#[test]
fn a_button_keeps_no_value_and_nothing_is_nothing_in_it() {
    let all = fields();
    let button = &all[4];
    assert_eq!(typed::fields::misfits("shop", "builds", button, [Value::Null, json!(""), json!("  ")]), 0);
    assert_eq!(
        typed::fields::misfits("shop", "builds", button, [json!(""), json!(3), json!("x"), json!(false)]),
        3
    );
}
