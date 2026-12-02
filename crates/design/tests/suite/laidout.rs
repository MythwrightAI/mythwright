//! A topic's page settings as a template's overrides on the site, and what
//! a page's `/` menu offers, held to the client's cases.

use design::laidout;
use design::render::Library;
use kernel::topics::page::Settings;
use serde_json::{Value, json};

fn library() -> Library {
    let template = include_str!("../../starter/components/article-page.json").to_string();
    Library::of(Some(include_str!("../../starter/tokens.json")), &[("article-page".into(), template)])
}

#[test]
fn a_pages_colours_and_width_are_the_templates_overrides_and_what_names_nothing_is_said() {
    let library = library();
    let component = library.components["article-page"].clone();
    let settings = Settings {
        width: Some("width.wide".into()),
        backgrounds: vec![
            ("root".into(), "color.surface-raised".into()),
            ("footer".into(), "color.accent".into()),
            ("nowhere".into(), "color.accent".into()),
            ("header".into(), "space.2".into()),
        ],
        ..Settings::default()
    };
    let laid = laidout::laid("/about", "article-page", &component, "content", &settings, &library);
    assert_eq!(Value::Object(laid.style), json!({ "background": "{color.surface-raised}" }));
    assert_eq!(laid.overrides["footer"], json!({ "style": { "background": "{color.accent}" } }));
    assert_eq!(
        laid.overrides["main"],
        json!({ "style": { "max-width": "{width.wide}", "margin-left": "auto", "margin-right": "auto" } }),
        "the node that holds the words' slot"
    );
    assert_eq!(
        laid.overrides["middle"],
        json!({ "style": { "max-width": "none" } }),
        "what holds it in, let go"
    );
    assert_eq!(
        laid.notes,
        [
            "The page `/about` colours `nowhere`, which is no part of `article-page`: it is drawn as `article-page` has it.",
            "The page `/about` colours `header` `space.2`, which is no colour token of the design library: it is drawn as `article-page` has it.",
        ]
    );
    let full = Settings { width: Some("full".into()), ..Settings::default() };
    let laid = laidout::laid("/about", "article-page", &component, "content", &full, &library);
    assert_eq!(laid.overrides["main"]["style"]["max-width"], "none");
}

#[test]
fn what_the_menu_offers_reads_or_says_what_is_wrong_as_the_client_does() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../ui/src/layoutofferedcases.json");
    let cases: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    for case in cases {
        let text = case["text"].as_str().unwrap();
        assert_eq!(design::blocks::read(text).err().as_deref(), case["wrong"].as_str(), "{text}");
    }
    let shipped = design::blocks::read(design::blocks::SHIPPED).unwrap();
    assert!(shipped.iter().any(|one| one.title == "Two columns" && one.text.starts_with("```columns")));
    assert!(design::checked("design/blocks.json", "[]", design::Known::default()).is_err());
}
