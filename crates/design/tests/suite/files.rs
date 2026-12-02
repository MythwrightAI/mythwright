//! Which files of a project are the design library's, what may be
//! written to each, and the library a project starts with.

use design::{File, Known, checked, file_of, starter, tokens};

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
    assert_eq!(file_of("design/screens/home.json"), Some(File::Screen("home".into())));
    assert_eq!(file_of("design/canvas.json"), Some(File::Canvas));
    assert_eq!(file_of("design/screens/old/home.json"), None);
    assert_eq!(design::screen_path("sign-in"), "design/screens/sign-in.json");
    assert_eq!(file_of("docs/tokens.json"), None);
    assert_eq!(design::component_path("nav-bar"), "design/components/nav-bar.json");
}

#[test]
fn a_file_that_is_not_the_libraries_is_written_whatever_it_holds() {
    assert_eq!(checked("design/notes.md", "{ not json", Known::default()), Ok(()));
}

#[test]
fn tokens_that_are_not_json_are_refused_saying_so() {
    let why = checked("design/tokens.json", "{ \"color\": ", Known::default()).unwrap_err();
    assert!(why.starts_with("The tokens are not JSON:"), "{why}");
}

#[test]
fn a_component_is_held_to_the_tokens_of_its_project_where_they_read() {
    let component = r#"{ "name": "chip", "root": { "id": "r", "kind": "frame", "style": { "background": "{color.nope}" } } }"#;
    let tokens = r##"{ "color": { "$type": "color", "accent": { "$value": "#000" } } }"##;
    assert_eq!(
        checked(
            "design/components/chip.json",
            component,
            Known { tokens: Some(tokens), ..Default::default() }
        ),
        Err("`r`'s `background` refers to `color.nope`, which is no token.".into())
    );
    assert_eq!(
        checked("design/components/chip.json", component, Known::default()),
        Ok(()),
        "no tokens, nothing to hold it to"
    );
    assert_eq!(
        checked(
            "design/components/chip.json",
            component,
            Known { tokens: Some("not tokens"), ..Default::default() }
        ),
        Ok(())
    );
}

#[test]
fn a_component_kept_under_a_name_it_cannot_have_is_refused() {
    let why = checked("design/components/Chip.json", r#"{ "name": "Chip" }"#, Known::default()).unwrap_err();
    assert!(why.starts_with("`design/components/Chip.json` is no component's file"), "{why}");
    let why = checked(
        "design/components/chip.json",
        r#"{ "name": "pill", "root": { "id": "r", "kind": "frame" } }"#,
        Known::default(),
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
            "design/components/nav-bar.json",
            "design/components/article-page.json",
            "design/screens/sign-in.json",
            "design/blocks.json",
            "design/canvas.json"
        ]
    );
    let screens = vec!["sign-in".to_string()];
    let components: Vec<(String, String)> = starter::FILES[1..6]
        .iter()
        .map(|(path, text)| {
            (path.trim_start_matches("design/components/").trim_end_matches(".json").into(), text.to_string())
        })
        .collect();
    for (path, text) in &starter::FILES[1..] {
        let known = Known {
            tokens: Some(starter::FILES[0].1),
            screens: Some(&screens),
            components: Some(&components),
        };
        assert_eq!(checked(path, text, known), Ok(()), "{path}");
    }
    let screen = design::screen::read("sign-in", starter::FILES[6].1, Some(&tokens)).unwrap();
    assert_eq!(
        (screen.device.width, screen.device.height, screen.device.preset.as_deref()),
        (390, 844, Some("phone"))
    );
    let button = design::component::read("button", starter::FILES[1].1, Some(&tokens)).unwrap();
    let tones: Vec<&str> =
        button.props.iter().find(|prop| prop.name == "tone").unwrap().of.iter().map(String::as_str).collect();
    assert_eq!(tones, ["primary", "secondary", "destructive"]);
    let sizes = &button.props.iter().find(|prop| prop.name == "size").unwrap().of;
    assert_eq!(sizes, &["sm", "md", "lg"]);
}
