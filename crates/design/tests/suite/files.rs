//! Which files of a project are the design library's, what may be
//! written to each, and the library a project starts with.

use design::{File, checked, file_of, starter, tokens};

#[test]
fn the_tokens_and_each_component_are_known_by_where_they_are() {
    assert_eq!(file_of("design/tokens.json"), Some(File::Tokens));
    assert_eq!(file_of("./design/tokens.json"), Some(File::Tokens));
    assert_eq!(file_of("design/components/button.json"), Some(File::Component("button".into())));
    assert_eq!(
        file_of("design/components/notes.md"),
        None,
        "only a component's own file is held to its form"
    );
    assert_eq!(file_of("design/components/old/button.json"), None);
    assert_eq!(file_of("design/screens/home.json"), None);
    assert_eq!(file_of("docs/tokens.json"), None);
    assert_eq!(design::component_path("nav-bar"), "design/components/nav-bar.json");
}

#[test]
fn a_file_that_is_not_the_libraries_is_written_whatever_it_holds() {
    assert_eq!(checked("design/notes.md", "{ not json", None), Ok(()));
}

#[test]
fn tokens_that_are_not_json_are_refused_saying_so() {
    let why = checked("design/tokens.json", "{ \"color\": ", None).unwrap_err();
    assert!(why.starts_with("The tokens are not JSON:"), "{why}");
}

#[test]
fn a_component_is_held_to_the_tokens_of_its_project_where_they_read() {
    let component = r#"{ "name": "chip", "root": { "id": "r", "kind": "frame", "style": { "background": "{color.nope}" } } }"#;
    let tokens = r##"{ "color": { "$type": "color", "accent": { "$value": "#000" } } }"##;
    assert_eq!(
        checked("design/components/chip.json", component, Some(tokens)),
        Err("`r`'s `background` refers to `color.nope`, which is no token.".into())
    );
    assert_eq!(
        checked("design/components/chip.json", component, None),
        Ok(()),
        "no tokens, nothing to hold it to"
    );
    assert_eq!(checked("design/components/chip.json", component, Some("not tokens")), Ok(()));
}

#[test]
fn a_component_kept_under_a_name_it_cannot_have_is_refused() {
    let why = checked("design/components/Chip.json", r#"{ "name": "Chip" }"#, None).unwrap_err();
    assert!(why.starts_with("`design/components/Chip.json` is no component's file"), "{why}");
    let why = checked(
        "design/components/chip.json",
        r#"{ "name": "pill", "root": { "id": "r", "kind": "frame" } }"#,
        None,
    )
    .unwrap_err();
    assert_eq!(why, "The component is called `pill` and is kept as `chip`: its name is its file's.");
}

#[test]
fn the_library_a_project_starts_with_checks_whole() {
    let (path, text) = starter::FILES[0];
    assert_eq!(path, design::TOKENS);
    let tokens = tokens::read(text).expect("the starter tokens check");
    assert!(
        tokens.tokens.values().filter(|token| token.modes.contains_key("dark")).count() >= 9,
        "light and dark"
    );
    for group in ["color", "space", "radius", "font.size", "type", "shadow", "breakpoint"] {
        assert!(tokens.groups.contains(group), "the starter has {group}");
    }
    let names: Vec<&str> = starter::FILES[1..].iter().map(|(path, _)| *path).collect();
    assert_eq!(
        names,
        [
            "design/components/button.json",
            "design/components/input.json",
            "design/components/card.json",
            "design/components/nav-bar.json"
        ]
    );
    for (path, text) in &starter::FILES[1..] {
        assert_eq!(checked(path, text, Some(starter::FILES[0].1)), Ok(()), "{path}");
    }
    let button = design::component::read("button", starter::FILES[1].1, Some(&tokens)).unwrap();
    let tones: Vec<&str> =
        button.props.iter().find(|prop| prop.name == "tone").unwrap().of.iter().map(String::as_str).collect();
    assert_eq!(tones, ["primary", "secondary", "destructive"]);
    let sizes = &button.props.iter().find(|prop| prop.name == "size").unwrap().of;
    assert_eq!(sizes, &["sm", "md", "lg"]);
}
