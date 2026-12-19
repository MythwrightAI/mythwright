//! Where a card's change can be tried (`typed::tried`): which words are a web address with a name after it, and what
//! is said of those that are not.

use serde_json::{Value, json};
use typed::tried::{fits, read};

#[test]
fn a_card_is_tried_at_one_web_address_with_what_to_call_it_after_it() {
    let cases = [
        ("https://staging.example/cart", Some(("https://staging.example/cart", ""))),
        ("http://127.0.0.1:7922/try/", Some(("http://127.0.0.1:7922/try/", ""))),
        (
            "  https://staging.example/cart   The new cart ",
            Some(("https://staging.example/cart", "The new cart")),
        ),
        ("HTTPS://staging.example", Some(("HTTPS://staging.example", ""))),
        ("javascript:alert(1)", None),
        ("javascript://staging.example/%0Aalert(1)", None),
        ("file:///etc/hosts", None),
        ("data:text/html,hello", None),
        ("//staging.example/cart", None),
        ("staging.example/cart", None),
        ("https://", None),
        ("https:///cart", None),
        ("https://:443", None),
        ("https://example.org:99999", None),
        ("http://host:abc", None),
        ("https://[::1", None),
        ("http://[::1]:8080", Some(("http://[::1]:8080", ""))),
        ("The new cart https://staging.example/cart", None),
        ("", None),
    ];
    for (said, is) in cases {
        assert_eq!(read(said), is, "{said}");
    }
}

#[test]
fn what_a_card_says_of_where_it_can_be_tried_is_refused_in_a_sentence_where_it_is_no_address() {
    let of = |name: &str, value: Value| fits(json!({ "try": value }).as_object().unwrap(), name);
    for fine in [json!(null), json!(""), json!("  "), json!("https://staging.example The new cart")] {
        assert_eq!(of("try", fine.clone()), Ok(()), "{fine}");
    }
    let refused = of("try", json!("ftp://staging.example")).unwrap_err();
    assert!(refused.contains("`ftp://staging.example` is nowhere a card can be tried"), "{refused}");
    assert!(refused.contains("beginning `https://` or `http://`"), "{refused}");
    let long = format!("https://staging.example {}", "a".repeat(61));
    assert!(of("try", json!(long)).unwrap_err().contains("60 letters at most"));
    assert!(of("try", json!("https://staging.example One\nTwo")).unwrap_err().contains("one line"));
    // Any other field of a card is nobody's business here.
    assert_eq!(of("picks", json!("ftp://staging.example")), Ok(()));
}
