//! What a saved request says, checked as it is kept and written as it is sent.

use requests::written::{body, called, cut, headers, in_path, in_query, method, path, query};

#[test]
fn a_method_is_one_the_api_answers_written_as_it_writes_it() {
    assert_eq!(method("patch").unwrap(), "PATCH");
    assert!(method("FETCH").unwrap_err().message.contains("no method the API answers"));
}

#[test]
fn a_path_is_one_of_the_factorys_api_and_says_no_query_or_address() {
    for good in ["/api/meta", "/api/board/items/{{card}}", "/api/projects/shop/files/a%20b"] {
        assert!(path(good).is_ok(), "{good}");
    }
    for (wrong, says) in [
        ("https://elsewhere.example/api/meta", "is not a path of the API"),
        ("/pages/shop/docs", "is not a path of the API"),
        ("api/meta", "is not a path of the API"),
        ("/api/board?status=ready", "the query is a field of its own"),
        ("/api/board items", "is not a path as it is sent"),
        ("/api/x/../accounts", "is not a path as it is sent"),
    ] {
        let refused = path(wrong).unwrap_err().message;
        assert!(refused.contains(says), "{wrong}: {refused}");
    }
}

#[test]
fn a_query_and_headers_are_a_line_each_and_no_header_says_who_it_is_from() {
    assert_eq!(
        query("status=ready\n\n limit=2 \nflag").unwrap(),
        [("status".into(), "ready".into()), ("limit".into(), "2".into()), ("flag".into(), String::new())]
    );
    assert!(query("=x").is_err());
    assert_eq!(headers("Accept: text/plain\nX-Card: {{card}}").unwrap().len(), 2);
    assert!(headers("no colon here").unwrap_err().message.contains("is no header"));
    for said in ["Authorization: Bearer key_x", "cookie: session=1", "Host: elsewhere"] {
        assert!(headers(said).unwrap_err().message.contains("never with a token"), "{said}");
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
}

#[test]
fn an_answer_is_called_by_its_status_and_what_is_kept_ends_where_a_letter_does() {
    assert_eq!(called(200), "200 OK");
    assert_eq!(called(403), "403 Forbidden");
    assert_eq!(called(599), "599");
    assert_eq!(cut("abc", 5), ("abc", false));
    assert_eq!(cut("aéb", 2), ("a", true));
}
