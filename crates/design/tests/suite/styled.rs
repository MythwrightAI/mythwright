//! The library that ships has every key of a page's blocks as a token (card 1221, spec 1246 q10): a text size scale
//! and colour schemes, each scheme with its colours in light and dark; and a site lays the keys out at its widths.

use design::render::Library;
use design::{starter, tokens, topical};
use kernel::topics::styled::{self, SCHEME_COLOURS};

fn shipped() -> Library {
    Library::of(Some(starter::FILES[0].1), &[])
}

#[test]
fn the_library_that_ships_has_a_text_size_scale_and_colour_schemes_that_check() {
    let tokens = tokens::read(starter::FILES[0].1).expect("the starter tokens check");
    for size in ["small", "body", "large", "display"] {
        assert_eq!(
            tokens.kind_of(&format!("text.{size}")).map(|kind| kind.word()),
            Some("typography"),
            "{size}"
        );
    }
    for scheme in ["light", "dark", "accent"] {
        for colour in SCHEME_COLOURS {
            let path = format!("scheme.{scheme}.{colour}");
            assert_eq!(tokens.kind_of(&path).map(|kind| kind.word()), Some("color"), "{path}");
        }
        // Where the library has a dark mode, a scheme's ground and its words say theirs, or follow a token that does.
        for colour in ["background", "text"] {
            let token = &tokens.tokens[&format!("scheme.{scheme}.{colour}")];
            assert!(
                token.modes.contains_key("dark")
                    || token.value.as_str().is_some_and(|said| said.starts_with('{'))
            );
        }
    }
    assert!(tokens.kind_of("space.8").is_some(), "the room the spec's section says");
}

#[test]
fn every_key_of_the_specs_example_and_each_scale_reads_against_the_library_that_ships() {
    let said = topical::style_library(&shipped());
    let kind_of = |path: &str| said["tokens"][path].as_str().map(str::to_string);
    let widths: Vec<String> =
        said["breakpoints"].as_array().unwrap().iter().map(|one| one.as_str().unwrap().to_string()).collect();
    assert_eq!(widths, ["phone", "tablet", "desktop"]);
    let library = styled::Library { kind_of: &kind_of, breakpoints: &widths };
    let pairs: Vec<(String, String)> = [
        ("background", "color.surface-raised"),
        ("spacing", "space.8"),
        ("align", "centre"),
        ("width", "width.reading"),
        ("columns", "2"),
        ("at.phone.columns", "1"),
        ("text", "text.display"),
        ("at.phone.text", "text.body"),
        ("scheme", "scheme.dark"),
        ("at.tablet.scheme", "scheme.accent"),
        ("at.phone.scheme", "scheme.light"),
    ]
    .iter()
    .map(|(key, value)| (key.to_string(), value.to_string()))
    .collect();
    for key in styled::read("columns", &pairs, Some(&library)) {
        assert_eq!(key.wrong, None, "{}: {}", key.key, key.value);
    }
    let wrong = styled::read("section", &[("background".into(), "color.nope".into())], Some(&library));
    assert_eq!(wrong[0].wrong.as_deref(), Some("color.nope is no colour of the design library."));
}

#[test]
fn a_site_lays_keys_out_at_its_librarys_widths_and_at_the_shipped_ones_where_it_has_none() {
    let widths: Vec<(String, u32)> =
        shipped().breakpoints.iter().map(|one| (one.name.clone(), one.width)).collect();
    let shipped_widths: Vec<(String, u32)> =
        topical::SHIPPED_WIDTHS.iter().map(|(name, width)| (name.to_string(), *width)).collect();
    assert_eq!(widths, shipped_widths, "the shipped widths are the starter's breakpoints");
    assert_eq!(topical::keys_sheet(&Library::default()), styled::sheet(&shipped_widths));
    assert!(
        topical::keys_sheet(&shipped())
            .contains("@media (max-width: 767.98px) { .laid { --laid-bg-now: var(--laid-bg-phone,")
    );
}

#[test]
fn a_pages_scheme_typeface_and_text_are_asked_of_its_renderer_where_the_library_has_them_and_said_where_not()
{
    let settings = |scheme: &str, typeface: &str, text: &str| kernel::topics::page::Settings {
        scheme: Some(scheme.into()),
        typeface: Some(typeface.into()),
        text: Some(text.into()),
        ..Default::default()
    };
    let (asked, notes) = design::laidout::look(
        "/shop",
        &settings("scheme.dark", "font.family.serif", "text.large"),
        &shipped(),
    );
    assert_eq!(
        asked,
        serde_json::json!({ "scheme": "scheme.dark", "typeface": "font.family.serif", "text": "text.large" })
    );
    assert!(notes.is_empty(), "{notes:?}");
    let (asked, notes) =
        design::laidout::look("/shop", &settings("scheme.nope", "space.8", "color.accent"), &shipped());
    assert_eq!(asked, serde_json::json!({}), "nothing the library has not is drawn");
    assert_eq!(
        notes,
        [
            "The page `/shop` is drawn in its own scheme: scheme.nope is no colour scheme of the design library: a scheme is a group of colours saying background and text, as scheme.dark.",
            "The page `/shop` is drawn in its own text: color.accent is a color of the design library, not a text size.",
            "The page `/shop` is drawn in its own typeface: space.8 is no font family of the design library.",
        ]
    );
    // With no tokens at all there is nothing to name: nothing asked, nothing said.
    let (asked, notes) =
        design::laidout::look("/shop", &settings("scheme.dark", "x", "y"), &Library::default());
    assert_eq!((asked, notes.len()), (serde_json::json!({}), 0));
}
