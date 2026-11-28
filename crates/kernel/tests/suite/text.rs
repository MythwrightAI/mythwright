//! What a value is as text, and a duration as people write one, each as a
//! table of cases.

use kernel::duration;
use kernel::text::{display, revision, slug, truthy};
use serde_json::{Value, json};

#[test]
fn a_value_is_said_as_text_as_it_is_and_anything_else_as_json() {
    let cases: &[(Value, &str)] = &[
        (json!("words"), "words"),
        (Value::Null, ""),
        (json!(3), "3"),
        (json!(true), "true"),
        (json!([1]), "[1]"),
    ];
    for (value, said) in cases {
        assert_eq!(display(value), *said, "{value}");
    }
}

#[test]
fn a_slug_is_lowercase_words_joined_by_single_dashes() {
    let cases = [
        ("Corner Shop!", "corner-shop"),
        ("  a  b ", "a-b"),
        ("ab-12", "ab-12"),
        ("--", ""),
        ("Ünï x", "n-x"),
    ];
    for (text, slug_of) in cases {
        assert_eq!(slug(text), slug_of, "{text}");
    }
}

#[test]
fn nothing_false_zero_and_empty_are_false_and_everything_else_is_true() {
    let cases: &[(Value, bool)] = &[
        (Value::Null, false),
        (json!(false), false),
        (json!(0), false),
        (json!(""), false),
        (json!([]), false),
        (json!({}), false),
        (json!(0.5), true),
        (json!("0"), true),
        (json!([0]), true),
        (json!({ "a": null }), true),
    ];
    for (value, is) in cases {
        assert_eq!(truthy(value), *is, "{value}");
    }
}

#[test]
fn a_revision_is_the_same_for_the_same_words_and_another_for_other_words() {
    assert_eq!(revision("behaviour:std/review@12"), revision("behaviour:std/review@12"));
    assert_ne!(revision("behaviour:std/review@12"), revision("behaviour:std/review@13"));
    assert_eq!(revision("").len(), 16);
}

#[test]
fn a_duration_needs_its_unit_and_is_written_back_the_shortest_way() {
    let cases = [
        ("90s", 90_000),
        ("5m", 300_000),
        ("1h30m", 5_400_000),
        ("300 minutes", 18_000_000),
        ("250ms", 250),
        ("1.5s", 1500),
        ("2d", 172_800_000),
    ];
    for (written, millis) in cases {
        assert_eq!(duration::parse(written), Ok(millis), "{written}");
    }
    for wrong in ["", "300", "5 fortnights", "m"] {
        assert!(duration::parse(wrong).is_err(), "{wrong}");
    }
    assert_eq!(duration::format(90_000), "1m30s");
    assert_eq!(duration::format(0), "0s");
    assert_eq!(duration::format(86_400_250), "1d250ms");
}

#[test]
fn a_behaviours_instance_is_known_by_its_name_without_its_version() {
    for (named, known) in [
        ("std/review@12", "std/review"),
        ("deploy@1b234dd4be9ac0e7", "deploy"),
        ("deploy", "deploy"),
        ("", ""),
    ] {
        assert_eq!(kernel::text::unversioned(named), known, "{named}");
    }
}
