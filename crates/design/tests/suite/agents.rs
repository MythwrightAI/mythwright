//! What a designer's files come to: checked together against the library
//! as the file route checks a write, refused in its sentence; merged by
//! node id over a person's edits as they land; and what a designer is
//! shown of the library and of what is selected.

use design::asked::{self, Picked};
use design::library::Library;
use design::merged::{Merged, merge};
use serde_json::{Value, json};

const TOKENS: &str = r##"{ "color": { "$type": "color", "accent": { "$value": "#4f46e5" } }, "space": { "$type": "dimension", "4": { "$value": "16px" } } }"##;

fn library() -> Library {
    Library {
        tokens: Some(TOKENS.into()),
        screens: vec!["home".into()],
        components: vec![(
            "button".into(),
            r#"{ "name": "button", "title": "Button", "props": [{ "name": "tone", "type": "choice", "of": ["primary", "ghost"], "default": "primary" }], "variants": [{ "name": "Ghost", "props": { "tone": "ghost" } }], "root": { "id": "root", "kind": "frame", "children": [{ "id": "label", "kind": "slot", "props": { "name": "label" } }] } }"#.into(),
        )],
    }
}

fn screen(name: &str, root: Value) -> String {
    json!({ "name": name, "device": "phone", "root": root }).to_string()
}

fn files(all: &[(&str, &str)]) -> Vec<(String, String)> {
    all.iter().map(|(path, text)| (path.to_string(), text.to_string())).collect()
}

#[test]
fn a_new_screen_and_the_canvas_that_places_it_check_together() {
    let welcome =
        screen("welcome", json!({ "id": "root", "kind": "frame", "style": { "padding": "{space.4}" } }));
    let canvas = r#"{ "pages": [{ "id": "p", "name": "P", "frames": [{ "screen": "home", "x": 0, "y": 0 }, { "screen": "welcome", "x": 500, "y": 0 }] }] }"#;
    // The canvas comes first in the answer, and is checked after the screen it places all the same.
    assert_eq!(
        library()
            .check_all(&files(&[("design/canvas.json", canvas), ("design/screens/welcome.json", &welcome)])),
        Ok(())
    );
    // Alone, the canvas places a screen there is not.
    let (path, why) = library().check_all(&files(&[("design/canvas.json", canvas)])).unwrap_err();
    assert_eq!(path, "design/canvas.json");
    assert!(why.contains("welcome"), "{why}");
}

#[test]
fn a_file_refused_is_said_by_its_path_in_the_sentence_the_file_route_says() {
    let wrong = screen(
        "welcome",
        json!({ "id": "root", "kind": "frame", "style": { "background": "{color.nope}" } }),
    );
    let (path, why) = library().check_all(&files(&[("design/screens/welcome.json", &wrong)])).unwrap_err();
    assert_eq!(path, "design/screens/welcome.json");
    assert_eq!(
        Err(why),
        library().check("design/screens/welcome.json", &wrong),
        "the same sentence as one write"
    );
}

#[test]
fn a_designer_answers_with_tokens_screens_components_and_the_canvas_and_nothing_else() {
    for path in ["src/main.rs", "design/blocks.json"] {
        let (said, why) = library().check_all(&files(&[(path, "{}")])).unwrap_err();
        assert_eq!(said, path);
        assert!(why.starts_with(&format!("`{path}` is no file a design is made of")), "{why}");
        for named in [
            "design/tokens.json",
            "design/screens/<name>.json",
            "design/components/<name>.json",
            "design/canvas.json",
            "design/site.json",
        ] {
            assert!(why.contains(named), "{why}");
        }
    }
}

#[test]
fn tokens_check_alone_in_the_sentence_the_file_route_says() {
    let library = library();
    assert_eq!(library.check_all(&files(&[("design/tokens.json", TOKENS)])), Ok(()));
    let changed = TOKENS.replace("#4f46e5", "#111111");
    assert_eq!(library.check_all(&files(&[("design/tokens.json", &changed)])), Ok(()));

    for wrong in [
        "{ \"color\": ",
        r##"{ "color": { "$type": "color", "link": { "$value": "{color.nope}" } } }"##,
        r#"{ "space": { "$type": "dimension", "2": { "$value": "8" } } }"#,
    ] {
        let (path, why) = library.check_all(&files(&[("design/tokens.json", wrong)])).unwrap_err();
        assert_eq!(path, "design/tokens.json");
        assert_eq!(Err(why), library.check("design/tokens.json", wrong), "the same sentence as one write");
    }
}

#[test]
fn tokens_are_checked_first_against_the_components_answered_with_them() {
    let chip = r#"{ "name": "chip", "root": { "id": "r", "kind": "frame", "style": { "background": "{color.accent}", "padding": "{space.4}" } } }"#;
    let library = Library { components: vec![("chip".into(), chip.into())], ..library() };
    let gone = r##"{ "color": { "$type": "color", "accent": { "$value": "#111111" } } }"##;
    let (path, why) = library.check_all(&files(&[("design/tokens.json", gone)])).unwrap_err();
    assert_eq!(path, "design/tokens.json");
    assert_eq!(
        why,
        "These tokens would leave the component `chip` wrong: `r`'s `padding` refers to `space.4`, which is no token. \
         Change `chip` first, or keep the token."
    );

    // Answered with the component that uses the new tokens, the tokens are laid over the library and checked first.
    let moved = r#"{ "name": "chip", "root": { "id": "r", "kind": "frame", "style": { "background": "{color.accent}", "padding": "{space.2}" } } }"#;
    let next = r##"{
        "color": { "$type": "color", "accent": { "$value": "#111111" } },
        "space": { "$type": "dimension", "2": { "$value": "8px" } }
    }"##;
    assert_eq!(
        library.check_all(&files(&[("design/components/chip.json", moved), ("design/tokens.json", next)])),
        Ok(())
    );
    // A new token a new screen names checks together, with the tokens listed after the screen.
    let welcome = screen(
        "welcome",
        json!({ "id": "root", "kind": "frame", "style": { "background": "{color.surface}" } }),
    );
    let added = TOKENS.replace("#4f46e5\" }", "#4f46e5\" }, \"surface\": { \"$value\": \"#ffffff\" }");
    assert_eq!(
        library
            .check_all(&files(&[("design/screens/welcome.json", &welcome), ("design/tokens.json", &added)])),
        Ok(())
    );
}

#[test]
fn a_component_that_would_hold_itself_through_another_is_refused_with_the_loop() {
    let card = r#"{ "name": "card", "root": { "id": "root", "kind": "frame", "children": [{ "id": "b", "kind": "instance", "props": { "component": "badge" } }] } }"#;
    let badge = r#"{ "name": "badge", "root": { "id": "root", "kind": "frame", "children": [{ "id": "c", "kind": "instance", "props": { "component": "card" } }] } }"#;
    let (_, why) = library()
        .check_all(&files(&[("design/components/card.json", card), ("design/components/badge.json", badge)]))
        .unwrap_err();
    assert!(why.contains("would hold itself"), "{why}");
}

#[test]
fn an_interaction_may_go_to_a_screen_answered_with_it_and_not_to_one_there_is_not() {
    let to = |to: &str| {
        screen(
            "welcome",
            json!({ "id": "root", "kind": "frame", "children": [{ "id": "go", "kind": "text", "props": { "text": "Go" }, "interactions": [{ "on": "tap", "do": "navigate", "to": to }] }] }),
        )
    };
    let other = screen("other", json!({ "id": "root", "kind": "frame" }));
    assert_eq!(
        library().check_all(&files(&[
            ("design/screens/welcome.json", &to("other")),
            ("design/screens/other.json", &other)
        ])),
        Ok(())
    );
    let (_, why) =
        library().check_all(&files(&[("design/screens/welcome.json", &to("nowhere"))])).unwrap_err();
    assert_eq!(why, "`go`'s interaction 1 goes to `nowhere`, which is no screen of the project.");
}

fn tree(heading: &str, lead: &str, extra: Option<Value>) -> String {
    let mut children = vec![
        json!({ "id": "heading", "kind": "text", "props": { "text": heading } }),
        json!({ "id": "lead", "kind": "text", "props": { "text": lead } }),
    ];
    children.extend(extra);
    serde_json::to_string_pretty(&json!({ "name": "home", "device": "phone", "root": { "id": "root", "kind": "frame", "children": children } })).unwrap()
}

fn texts(merged: &Merged) -> Vec<(String, String)> {
    let value: Value = serde_json::from_str(merged.text.as_deref().unwrap()).unwrap();
    value["root"]["children"]
        .as_array()
        .unwrap()
        .iter()
        .map(|node| {
            (node["id"].as_str().unwrap().to_string(), node["props"]["text"].as_str().unwrap().to_string())
        })
        .collect()
}

fn pairs(all: &[(&str, &str)]) -> Vec<(String, String)> {
    all.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
}

#[test]
fn a_file_nobody_touched_since_is_the_designers_as_it_is() {
    let base = tree("Hi", "Lead", None);
    let theirs = tree("Hello", "Lead", None);
    assert_eq!(
        merge("design/screens/home.json", Some(&base), Some(&base), &theirs),
        Merged { text: Some(theirs), kept: vec![] }
    );
}

#[test]
fn a_node_both_changed_is_the_persons_and_one_only_the_designer_changed_is_the_designers() {
    let base = tree("Hi", "Lead", None);
    let mine = tree("Log in", "Lead", None);
    let theirs = tree("Welcome", "Your orders", None);
    let merged = merge("design/screens/home.json", Some(&base), Some(&mine), &theirs);
    assert_eq!(texts(&merged), pairs(&[("heading", "Log in"), ("lead", "Your orders")]));
    assert_eq!(merged.kept, ["heading"]);
}

#[test]
fn nodes_each_side_added_are_both_kept_in_their_places() {
    let base = tree("Hi", "Lead", None);
    let mine = tree("Hi", "Lead", Some(json!({ "id": "mine", "kind": "text", "props": { "text": "A" } })));
    let mut theirs: Value = serde_json::from_str(&base).unwrap();
    let new = json!({ "id": "theirs", "kind": "text", "props": { "text": "B" } });
    theirs["root"]["children"].as_array_mut().unwrap().insert(1, new);
    let merged = merge("design/screens/home.json", Some(&base), Some(&mine), &theirs.to_string());
    assert_eq!(texts(&merged), pairs(&[("heading", "Hi"), ("theirs", "B"), ("lead", "Lead"), ("mine", "A")]));
    assert!(merged.kept.is_empty());
}

#[test]
fn a_node_one_side_took_away_is_gone_unless_the_other_changed_it() {
    let base = tree("Hi", "Lead", Some(json!({ "id": "foot", "kind": "text", "props": { "text": "Foot" } })));
    // The designer takes the foot away; the person changed nothing of it.
    let mine =
        tree("Hey", "Lead", Some(json!({ "id": "foot", "kind": "text", "props": { "text": "Foot" } })));
    let theirs = tree("Hi", "Lead", None);
    assert_eq!(
        texts(&merge("design/screens/home.json", Some(&base), Some(&mine), &theirs)),
        pairs(&[("heading", "Hey"), ("lead", "Lead")])
    );
    // The person changed the foot the designer took away: theirs is kept, and said.
    let mine =
        tree("Hi", "Lead", Some(json!({ "id": "foot", "kind": "text", "props": { "text": "Footer" } })));
    let merged = merge("design/screens/home.json", Some(&base), Some(&mine), &theirs);
    assert_eq!(texts(&merged), pairs(&[("heading", "Hi"), ("lead", "Lead"), ("foot", "Footer")]));
    assert_eq!(merged.kept, ["foot"]);
    // The person took away the lead the designer changed: it stays away, and that is said.
    let mine = json!({ "name": "home", "device": "phone", "root": { "id": "root", "kind": "frame", "children": [{ "id": "heading", "kind": "text", "props": { "text": "Hi" } }, { "id": "foot", "kind": "text", "props": { "text": "Foot" } }] } }).to_string();
    let theirs =
        tree("Hi", "New lead", Some(json!({ "id": "foot", "kind": "text", "props": { "text": "Foot" } })));
    let merged = merge("design/screens/home.json", Some(&base), Some(&mine), &theirs);
    assert_eq!(texts(&merged), pairs(&[("heading", "Hi"), ("foot", "Foot")]));
    assert_eq!(merged.kept, ["lead"]);
}

#[test]
fn a_field_beside_the_tree_both_changed_is_the_persons() {
    let base = json!({ "name": "home", "title": "Home", "device": "phone", "root": { "id": "root", "kind": "frame" } }).to_string();
    let mine = json!({ "name": "home", "title": "Start", "device": "phone", "root": { "id": "root", "kind": "frame" } }).to_string();
    let theirs = json!({ "name": "home", "title": "Welcome", "device": "desktop", "root": { "id": "root", "kind": "frame" } }).to_string();
    let merged = merge("design/screens/home.json", Some(&base), Some(&mine), &theirs);
    let value: Value = serde_json::from_str(merged.text.as_deref().unwrap()).unwrap();
    assert_eq!((value["title"].as_str(), value["device"].as_str()), (Some("Start"), Some("desktop")));
    assert_eq!(merged.kept, ["title"]);
}

#[test]
fn the_canvas_is_merged_by_its_frames_each_side_keeping_what_it_placed() {
    let base =
        r#"{ "pages": [{ "id": "p", "name": "P", "frames": [{ "screen": "home", "x": 0, "y": 0 }] }] }"#;
    let mine =
        r#"{ "pages": [{ "id": "p", "name": "P", "frames": [{ "screen": "home", "x": 40, "y": 0 }] }] }"#;
    let theirs = r#"{ "pages": [{ "id": "p", "name": "P", "frames": [{ "screen": "home", "x": 90, "y": 0 }, { "screen": "welcome", "x": 500, "y": 0 }] }] }"#;
    let merged = merge("design/canvas.json", Some(base), Some(mine), theirs);
    let value: Value = serde_json::from_str(merged.text.as_deref().unwrap()).unwrap();
    assert_eq!(
        value["pages"][0]["frames"],
        json!([{ "screen": "home", "x": 40, "y": 0 }, { "screen": "welcome", "x": 500, "y": 0 }])
    );
    assert_eq!(merged.kept, ["pages/p/frames/home/x"]);
}

#[test]
fn a_screen_the_person_took_away_meanwhile_stays_away() {
    let base = tree("Hi", "Lead", None);
    let theirs = tree("Hello", "Lead", None);
    assert_eq!(
        merge("design/screens/home.json", Some(&base), None, &theirs),
        Merged { text: None, kept: vec!["design/screens/home.json".into()] }
    );
}

#[test]
fn a_node_selected_is_said_by_its_file_and_path() {
    assert_eq!(
        asked::picked("design/screens/home.json#cta/label"),
        Ok(Picked { file: "design/screens/home.json".into(), path: "cta/label".into() })
    );
    for wrong in ["design/screens/home.json", "design/tokens.json#x", "home#cta", "design/screens/home.json#"]
    {
        let why = asked::picked(wrong).unwrap_err();
        assert!(why.starts_with(&format!("`{wrong}` says no node")), "{why}");
    }
}

#[test]
fn a_designer_is_shown_each_component_with_its_props_variants_and_slots() {
    assert_eq!(
        asked::components(&library().components),
        "- `button` (Button); props: tone (choice primary|ghost, default \"primary\"); variants: Ghost; slots: label"
    );
    assert_eq!(
        asked::components(&[("x".into(), "{".into())]),
        "- `x`: its file does not read as JSON, and is not to be used."
    );
    assert_eq!(asked::screens(&[("home".into(), screen("home", json!({})))]), "- `home`, phone");
}

#[test]
fn a_node_selected_is_shown_whole_and_one_inside_an_instance_by_its_override() {
    let home = screen(
        "home",
        json!({ "id": "root", "kind": "frame", "children": [{ "id": "cta", "kind": "instance", "props": { "component": "button" } }] }),
    );
    let pick = asked::picked("design/screens/home.json#cta").unwrap();
    assert_eq!(
        asked::selected(&pick, Some(&home)),
        "- `design/screens/home.json#cta`, in `design/screens/home.json`:\n  {\"id\":\"cta\",\"kind\":\"instance\",\"props\":{\"component\":\"button\"}}"
    );
    let inside = asked::picked("design/screens/home.json#cta/label").unwrap();
    assert!(
        asked::selected(&inside, Some(&home))
            .contains("changed by the instance's override `overrides.label`")
    );
    let gone = asked::picked("design/screens/home.json#nope").unwrap();
    assert_eq!(
        asked::selected(&gone, Some(&home)),
        "- `design/screens/home.json#nope`: there is no node `nope` in it now."
    );
}
