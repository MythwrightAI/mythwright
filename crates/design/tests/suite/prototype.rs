//! What an interaction may be on and open, and what an easing token is.

use design::prototype::{is_key, is_link};
use design::values::is_cubic_bezier;
use serde_json::json;

#[test]
fn a_key_is_one_letter_figure_or_sign_or_a_named_key() {
    for fine in ["a", "K", "7", "/", "é", "Escape", "ArrowLeft", "Space", "PageDown"] {
        assert!(is_key(fine), "{fine}");
    }
    for not in ["", " ", "\n", "Esc", "ab", "space", "F13"] {
        assert!(!is_key(not), "{not}");
    }
}

#[test]
fn a_link_is_an_address_on_the_web_or_to_write_to() {
    for fine in ["https://example.com", "http://localhost:8080/a?b=c", "mailto:someone@example.com"] {
        assert!(is_link(fine), "{fine}");
    }
    for not in
        ["https://", "javascript:alert(1)", "/pricing", "https://a b", "https://a\"><script>", "ftp://x"]
    {
        assert!(!is_link(not), "{not}");
    }
}

#[test]
fn a_cubic_bezier_is_four_numbers_whose_times_go_forward() {
    for fine in [json!([0.2, 0, 0, 1]), json!([0, -0.5, 1, 1.5]), json!([1, 1, 0, 0])] {
        assert!(is_cubic_bezier(&fine), "{fine}");
    }
    for not in [
        json!([1.2, 0, 0, 1]),
        json!([0, 0, -0.1, 1]),
        json!([0, 0, 1]),
        json!("ease"),
        json!([0, "0", 1, 1]),
    ] {
        assert!(!is_cubic_bezier(&not), "{not}");
    }
}
