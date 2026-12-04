//! What a press of a button does (`typed::button`), as plain values: what
//! is kept of it as it is said, what nothing said is, what a copy and a
//! declaration come to, and that a button keeps no value.

use serde_json::{Value, json};
use typed::Field;
use typed::button::{Button, Buttons, declared, given, read, read_all};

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
    let like = Field {
        button: Some(Buttons::one(Button { label: "Logs".into(), ..Button::usual() })),
        ..all[4].clone()
    };
    assert_eq!(given("more", "button", None, Some(&like), &all).unwrap().unwrap().0[0].label, "Logs");
    assert_eq!(given("more", "button", None, None, &all).unwrap(), Some(Buttons::one(Button::usual())));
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
    assert_eq!(all[4].button.as_ref().map(|one| one.0[0].field.as_str()), Some("log"));
    let mut all = fields();
    declared(&mut all, &[]).unwrap();
    assert_eq!(all[4].button, Some(Buttons::one(Button::usual())));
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

fn several(said: Value) -> Result<Value, String> {
    read_all("logs", &said, &fields()).map(|kept| json!(kept)).map_err(|err| err.message)
}

#[test]
fn a_column_of_several_buttons_keeps_each_in_order_with_its_own_words_and_one_is_kept_as_one() {
    let both = json!([
        { "label": "Sync now", "icon": "refresh-cw", "shows": "icon" },
        { "label": "Log", "open": "file", "field": "log", "icon": "scroll-text", "shows": "both" },
        { "label": "Set", "do": { "do": "set", "field": "log", "to": "kept" }, "shows": "words" },
    ]);
    assert_eq!(
        several(both).unwrap(),
        json!([
            { "label": "Sync now", "open": "row", "in": "drawer", "icon": "refresh-cw", "shows": "icon" },
            { "label": "Log", "open": "file", "field": "log", "in": "drawer", "icon": "scroll-text", "shows": "both" },
            { "label": "Set", "do": { "do": "set", "field": "log", "to": "kept" } },
        ])
    );
    // One, as a list or by itself, is kept and written as one, as a column of one button always was.
    assert_eq!(
        several(json!([{ "label": "Up" }])).unwrap(),
        json!({ "label": "Up", "open": "row", "in": "drawer" })
    );
    let kept: Buttons = serde_json::from_value(json!({ "label": "Up", "open": "row" })).unwrap();
    assert_eq!(kept.0.len(), 1);
    let kept: Buttons = serde_json::from_value(json!([{ "label": "A" }, { "label": "B" }])).unwrap();
    assert_eq!(
        (kept.nth(1).map(|one| one.label.as_str()), kept.nth(2).map(|one| one.label.as_str())),
        (Some("A"), Some("B"))
    );
    assert_eq!((kept.nth(0), kept.nth(3)), (None, None));
    // The column's first is what a press of the column does; another is pressed by which it is.
    let mut column = fields()[4].clone();
    column.button = Some(kept);
    assert_eq!(Button::of(&column).label, "A");
    assert_eq!(Button::nth(&column, 2).map(|one| one.label), Some("B".to_string()));
    assert_eq!(Button::nth(&column, 3), None);
    // A column that says nothing has the usual button first, and no second.
    assert_eq!((Button::nth(&fields()[4], 1), Button::nth(&fields()[4], 2)), (Some(Button::usual()), None));
}

#[test]
fn several_buttons_each_say_their_words_and_an_icon_shown_is_named() {
    let cases = [
        (json!([]), "a list of from 1 to 6 buttons, and it says 0"),
        (
            json!([{ "label": "a" }, { "label": "b" }, { "label": "c" }, { "label": "d" }, { "label": "e" }, { "label": "f" }, { "label": "g" }]),
            "it says 7",
        ),
        (json!([{ "label": "Sync" }, { "icon": "pause", "shows": "icon" }]), "its button 2 says no words"),
        (json!([{ "label": "Sync", "shows": "icon" }]), "is drawn with its icon, and says none"),
        (json!([{ "label": "Sync", "icon": "Refresh CW" }]), "says `icon`, and an icon is said by its name"),
        (json!([{ "label": "Sync", "icon": "pause", "shows": "sideways" }]), "none of: words, icon, both"),
        (
            json!([{ "label": "Sync" }, { "label": "Up", "open": "sideways" }]),
            "none of: file, record, link, row",
        ),
    ];
    for (said, words) in cases {
        let why = several(said.clone()).map(|kept| panic!("{said} was kept as {kept}")).unwrap_err();
        assert!(why.contains(words), "{said}: {why}");
    }
    // Words alone need no icon, and an icon may be kept for a button drawn as its words.
    assert_eq!(
        several(json!({ "label": "Sync", "icon": "pause", "shows": "words" })).unwrap(),
        json!({ "label": "Sync", "open": "row", "in": "drawer", "icon": "pause" })
    );
}

#[test]
fn a_button_shows_its_other_face_by_what_a_column_of_the_row_says_and_a_face_said_wrong_is_refused() {
    let kept = several(json!({ "label": "Pause", "icon": "pause", "shows": "icon", "face": { "field": "Log", "is": ["paused", " "], "label": " Resume ", "icon": "play" } })).unwrap();
    assert_eq!(kept["face"], json!({ "field": "log", "is": ["paused"], "label": "Resume", "icon": "play" }));
    // One thing it says is a list of one; nothing said is no face.
    let one =
        several(json!({ "label": "Pause", "face": { "field": "log", "is": "paused", "label": "Resume" } }))
            .unwrap();
    assert_eq!(one["face"], json!({ "field": "log", "is": ["paused"], "label": "Resume" }));
    assert!(several(json!({ "label": "Pause", "face": null })).unwrap().get("face").is_none());
    let cases = [
        (json!({ "face": "paused" }), "says `face` as a mapping"),
        (json!({ "face": { "field": "log", "is": [], "label": "Resume" } }), "says `face` as a mapping"),
        (json!({ "face": { "field": "log", "is": ["paused"] } }), "says `face` as a mapping"),
        (
            json!({ "face": { "field": "gone", "is": ["paused"], "label": "Resume" } }),
            "which is no column of the row; there are: title, log",
        ),
        (
            json!({ "face": { "field": "logs", "is": ["paused"], "label": "Resume" } }),
            "which is no column of the row",
        ),
        (
            json!({ "face": { "field": "log", "is": ["paused"], "label": "Resume", "when": 1 } }),
            "says `when` of its face",
        ),
        (
            json!({ "face": { "field": "log", "is": ["paused"], "label": "Resume", "icon": "Play Now" } }),
            "says `icon` of its face",
        ),
    ];
    for (said, words) in cases {
        let why = several(said.clone()).map(|kept| panic!("{said} was kept as {kept}")).unwrap_err();
        assert!(why.contains(words), "{said}: {why}");
    }
}
