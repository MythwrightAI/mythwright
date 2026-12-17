use kernel::body::{required, text};
use kernel::cookie::{kept, sent};
use serde_json::json;

#[test]
fn a_cookie_is_found_by_its_name_among_those_a_browser_sent() {
    let cases = [
        (Some("mw_session=abc"), Some("abc")),
        (Some("theme=dark; mw_session=abc; other=1"), Some("abc")),
        (Some("mw_session=first; mw_session=second"), Some("first")),
        (Some("  mw_session=spaced  ;x=1"), Some("spaced")),
        (Some("mw_session_old=no; theme=dark"), None),
        (Some("mw_session"), None),
        (Some(""), None),
        (None, None),
    ];
    for (header, wanted) in cases {
        assert_eq!(sent(header, "mw_session"), wanted, "{header:?}");
    }
}

#[test]
fn the_session_cookie_is_kept_from_scripts_and_other_sites() {
    assert_eq!(
        kept("mw_session", "tok", 30, false),
        "mw_session=tok; Path=/; HttpOnly; SameSite=Strict; Max-Age=2592000"
    );
    assert_eq!(kept("s", "", 0, false), "s=; Path=/; HttpOnly; SameSite=Strict; Max-Age=0");
    // Served over HTTPS, it is sent over nothing else.
    assert_eq!(kept("s", "t", 1, true), "s=t; Path=/; HttpOnly; SameSite=Strict; Max-Age=86400; Secure");
}

#[test]
fn a_field_of_a_body_is_its_words_and_one_needed_is_named_where_missing() {
    let body = json!({ "name": "shop", "empty": "", "count": 3 });
    let cases = [("name", Some("shop")), ("empty", None), ("count", None), ("gone", None)];
    for (key, wanted) in cases {
        assert_eq!(text(&body, key), wanted, "{key}");
    }
    assert_eq!(required(&body, "name").unwrap(), "shop");
    assert_eq!(required(&body, "empty").unwrap_err().message, "`empty` is needed");
}
