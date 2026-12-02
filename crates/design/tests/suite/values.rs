//! What a value of a token may be, and what a reference is.

use design::values::{
    is_colour, is_dimension, is_duration, is_font_family, is_font_weight, is_path, reference, references_in,
};
use serde_json::json;

#[test]
fn a_colour_is_hex_a_colour_function_or_transparent() {
    for fine in [
        "#fff",
        "#ffff",
        "#4f46e5",
        "#4f46e580",
        "rgb(1 2 3)",
        "rgba(1, 2, 3, 0.5)",
        "oklch(70% 0.1 250)",
        "transparent",
    ] {
        assert!(is_colour(fine), "{fine}");
    }
    for not in ["#ff", "#fffff", "#ggg", "red", "rgb()", "rgb(1;2)", "url(x)", "rgb(1 2 3", ""] {
        assert!(!is_colour(not), "{not}");
    }
}

#[test]
fn a_dimension_is_a_number_with_its_unit_or_nought() {
    for fine in [
        json!("16px"),
        json!("1.5rem"),
        json!("-0.01em"),
        json!("50%"),
        json!("0"),
        json!({ "value": 4, "unit": "px" }),
    ] {
        assert!(is_dimension(&fine), "{fine}");
    }
    for not in [
        json!("16"),
        json!(16),
        json!("px"),
        json!("1.px"),
        json!(".5rem"),
        json!("16pt"),
        json!({ "value": 4 }),
    ] {
        assert!(!is_dimension(&not), "{not}");
    }
    assert!(is_duration(&json!("120ms")) && is_duration(&json!("0.2s")) && !is_duration(&json!("fast")));
}

#[test]
fn a_font_is_named_and_a_weight_is_a_number_or_a_name_of_one() {
    assert!(is_font_family(&json!("system-ui")) && is_font_family(&json!(["Inter", "sans-serif"])));
    assert!(
        !is_font_family(&json!([])) && !is_font_family(&json!("a;b")) && !is_font_family(&json!("\"a\""))
    );
    assert!(is_font_weight(&json!(400)) && is_font_weight(&json!("semi-bold")));
    assert!(
        !is_font_weight(&json!(0)) && !is_font_weight(&json!(1001)) && !is_font_weight(&json!("heavier"))
    );
}

#[test]
fn a_reference_is_a_path_in_braces_and_nothing_else() {
    assert_eq!(reference("{color.accent}"), Some("color.accent"));
    assert_eq!(reference("{space.2}"), Some("space.2"));
    assert_eq!(reference("{color..accent}"), None);
    assert_eq!(reference(" {color.accent}"), None);
    assert!(is_path("a.b-c.d_e") && !is_path("a b") && !is_path(""));
}

#[test]
fn references_are_found_among_literal_parts_and_anything_else_in_braces_is_refused() {
    assert_eq!(references_in("{space.2} {space.4}"), Some(vec!["space.2", "space.4"]));
    assert_eq!(references_in("calc(100% - {space.4})"), Some(vec!["space.4"]));
    assert_eq!(references_in("1px"), Some(vec![]));
    assert_eq!(references_in("{space.2"), None);
    assert_eq!(references_in("{a b}"), None);
    assert_eq!(references_in("red; color: blue"), None);
    assert_eq!(references_in("{space.2};"), None);
}
