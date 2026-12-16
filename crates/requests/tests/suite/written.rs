//! What a saved request says, checked as it is kept and written as it is sent.

use requests::collected::in_folder;
use requests::outside::{address, is_address};
use requests::written::{
    Goes, body, called, cut, filled, headers, in_address, in_path, in_query, method, path, query,
};

#[test]
fn a_method_is_one_the_api_answers_written_as_it_writes_it() {
    assert_eq!(method("patch").unwrap(), "PATCH");
    assert!(method("FETCH").unwrap_err().message.contains("no method the API answers"));
}

#[test]
fn a_path_is_one_of_the_factorys_api_and_says_no_query_or_address() {
    for good in ["/api/meta", "/api/board/items/{{card}}", "/api/projects/shop/files/a%20b"] {
        assert_eq!(path(good).unwrap(), Goes::Own, "{good}");
    }
    for (wrong, says) in [
        ("/pages/shop/docs", "is not a path of the API"),
        ("api/meta", "is neither a path of the API"),
        ("ftp://elsewhere.example/x", "is neither a path of the API"),
        ("/api/board?status=ready", "the query is a field of its own"),
        ("/api/board items", "is not a path as it is sent"),
        ("/api/x/../accounts", "is not a path as it is sent"),
    ] {
        let refused = path(wrong).unwrap_err().message;
        assert!(refused.contains(says), "{wrong}: {refused}");
    }
}

#[test]
fn an_address_outside_the_factory_is_written_whole_over_plain_http_or_tls() {
    for good in [
        "http://127.0.0.1:8080/health",
        "http://example.test/a?b=c",
        "https://example.test/health",
        "{{base}}/health",
    ] {
        assert_eq!(path(good).unwrap(), Goes::Outside, "{good}");
    }
    assert!(is_address("http://x") && is_address("{{base}}/x") && !is_address("/api/meta"));
    for (wrong, says) in [
        ("ftp://example.test/health", "neither a path of the API"),
        ("https://", "empty host"),
        ("http://", "empty host"),
        ("http://example.test/a b", "is not an address as it is sent"),
        ("http://example.test/a#part", "says a fragment"),
        ("{{base}} /health", "is not an address as it is sent"),
    ] {
        let refused = path(wrong).unwrap_err().message;
        assert!(refused.contains(says), "{wrong}: {refused}");
    }
    // What a `{{name}}` fills is checked once it is.
    assert_eq!(filled("http://127.0.0.1:9/x").unwrap(), Goes::Outside);
    assert_eq!(filled("/api/meta").unwrap(), Goes::Own);
    assert_eq!(filled("https://example.test/").unwrap(), Goes::Outside);
    assert!(filled("/api/x/../accounts").is_err());
    assert_eq!(address("http://127.0.0.1:9/x?y=1").unwrap().port(), Some(9));
}

#[test]
fn a_query_and_headers_are_a_line_each_and_no_header_says_who_it_is_from() {
    assert_eq!(
        query("status=ready\n\n limit=2 \nflag").unwrap(),
        [("status".into(), "ready".into()), ("limit".into(), "2".into()), ("flag".into(), String::new())]
    );
    assert!(query("=x").is_err());
    assert_eq!(headers("Accept: text/plain\nX-Card: {{card}}", Goes::Own).unwrap().len(), 2);
    assert!(headers("no colon here", Goes::Own).unwrap_err().message.contains("is no header"));
    for said in ["Authorization: Bearer key_x", "cookie: session=1", "Host: elsewhere"] {
        assert!(headers(said, Goes::Own).unwrap_err().message.contains("never with a token"), "{said}");
    }
    // To an address, a request carries what that address asks, and nothing of where it goes.
    assert_eq!(headers("Authorization: Bearer {{token}}\nCookie: a=1", Goes::Outside).unwrap().len(), 2);
    for said in ["Host: elsewhere", "Content-Length: 3"] {
        assert!(
            headers(said, Goes::Outside).unwrap_err().message.contains("where it goes is its address"),
            "{said}"
        );
    }
}

#[test]
fn a_body_is_json_once_each_name_in_it_is_filled() {
    assert!(body("").is_ok());
    assert!(body(r#"{"n": {{count}}, "t": "{{title}}"}"#).is_ok());
    assert!(body("{title").unwrap_err().message.contains("is not JSON"));
}

#[test]
fn a_value_is_encoded_as_where_it_goes_takes_it() {
    assert_eq!(in_path("shop-1/a b"), "shop-1/a%20b");
    assert_eq!(in_query("a&b=c/d"), "a%26b%3Dc%2Fd");
    assert_eq!(in_address("http://127.0.0.1:8080/a b"), "http://127.0.0.1:8080/a%20b");
}

#[test]
fn a_collection_is_a_folder_with_the_folders_in_it() {
    assert!(in_folder("Smoke", "Smoke") && in_folder("Smoke/Cards", "Smoke"));
    assert!(in_folder("Smoke/Cards", "/Smoke/"));
    assert!(!in_folder("Smoker", "Smoke"));
    assert!(!in_folder("", "Smoke"));
    assert!(in_folder("", "") && in_folder("Anything/At/All", ""));
}

#[test]
fn an_answer_is_called_by_its_status_and_what_is_kept_ends_where_a_letter_does() {
    assert_eq!(called(200), "200 OK");
    assert_eq!(called(403), "403 Forbidden");
    assert_eq!(called(599), "599");
    assert_eq!(cut("abc", 5), ("abc", false));
    assert_eq!(cut("aéb", 2), ("a", true));
}
