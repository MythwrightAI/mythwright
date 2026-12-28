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

#[test]
fn a_part_read_out_of_a_text_begins_a_line_and_ends_where_a_letter_does() {
    use kernel::text::whole_part;
    let cases: &[(&[u8], bool, (usize, usize))] = &[
        // From the start, nothing is cut but a letter half read at the end.
        (b"one\ntwo\n", false, (0, 8)),
        ("ab\u{e9}".as_bytes(), false, (0, 4)),
        (&[b'a', b'b', 0xC3], false, (0, 2)),
        (&[b'a', 0xE2, 0x82], false, (0, 1)),
        (&[b'a', 0xF0, 0x9F, 0x98], false, (0, 1)),
        ("a\u{1F600}".as_bytes(), false, (0, 5)),
        // With a byte from before: after the first line's end.
        (b"xne\ntwo\n", true, (4, 8)),
        (b"\none\n", true, (1, 5)),
        // No line ends in it: after that byte, and never inside a letter.
        (b"xlong", true, (1, 5)),
        (&[b'x', 0xA9, b'a'], true, (2, 3)),
        (b"", true, (0, 0)),
        (b"", false, (0, 0)),
    ];
    for (bytes, before, part) in cases {
        assert_eq!(whole_part(bytes, *before), *part, "{bytes:?} {before}");
    }
}

#[test]
fn the_first_line_that_says_anything_is_what_a_long_text_is_about_cut_to_its_most() {
    use kernel::text::first_line;
    let cases: &[(&str, usize, Option<&str>)] = &[
        (
            "Review rocketfactory-31: the colour engine",
            80,
            Some("Review rocketfactory-31: the colour engine"),
        ),
        // The marks a Markdown line begins with, and lines that say nothing, are passed over.
        ("\n\n## What you are asked\n\nMore.", 80, Some("What you are asked")),
        ("  - > * a quote in a list", 80, Some("a quote in a list")),
        // Longer than the most: cut, with a mark that it was.
        ("abcdefghij", 5, Some("abcd…")),
        ("one two three", 5, Some("one…")),
        ("\u{e9}t\u{e9} long", 3, Some("\u{e9}t…")),
        ("", 80, None),
        ("   \n#\n- \n", 80, None),
    ];
    for (text, most, said) in cases {
        assert_eq!(first_line(text, *most).as_deref(), *said, "{text:?} {most}");
    }
}

#[test]
fn field_lists_keep_words_or_read_whole_json_arrays() {
    use kernel::text::field_list;
    for (written, expected) in [
        (" a, , b ", json!(["a", "b"])),
        ("[draft],final", json!(["[draft]", "final"])),
        ("[2026-12-26]", json!(["[2026-12-26]"])),
        ("[draft]", json!(["[draft]"])),
        ("[null, true]", json!([null, true])),
        (r#"["/a","/b"]"#, json!(["/a", "/b"])),
        ("  [\"one,two\"]\n", json!(["one,two"])),
        ("[]", json!([])),
        ("[1,-2.5,true,null]", json!([1, -2.5, true, null])),
        ("[false]", json!([false])),
    ] {
        assert_eq!(field_list("reads", written, "list", false).unwrap(), expected, "{written}");
    }
    for bad in [r#"["/a","/b""#, "[[1]]", "[{}]", "[1,]", "[1 2]", "[1e999]", "[", "[true"] {
        let error = field_list("reads", bad, "list", false).unwrap_err();
        assert!(error.contains("reads=/a,/b") && error.contains(r#"reads=["/a","/b"]"#), "{error}");
    }
    assert_eq!(field_list("after", "a,b", "records", false).unwrap(), json!("a,b"));
    assert_eq!(field_list("after", r#"["a","b"]"#, "records", false).unwrap(), json!(["a", "b"]));
    assert_eq!(field_list("reads", "[1,2]", "list", true).unwrap(), json!(["[1,2]"]));
}
