//! Redaction (card 1122, O8): each pattern and what it leaves, Luhn's check, a header known by its key, a project's
//! secrets masked inside any value, the setting read and refused, and a request redacted before its items are made,
//! counted by rule and never by what was found.

use received::redact::{Pattern, Redaction, Rules, is_header, luhn, masked};
use received::way::Signal;
use received::{Encoding, Limits, WARN};
use serde_json::{Value, json};

#[test]
fn each_pattern_masks_what_it_finds_and_leaves_what_it_does_not() {
    let cases: [(Pattern, &str, Option<&str>); 16] = [
        (Pattern::Bearer, "Authorization: Bearer abc.DEF-123_xyz", Some("Authorization: ‹bearer›")),
        (Pattern::Bearer, "sent bearer   tok3n/with+slash==", Some("sent ‹bearer›")),
        (Pattern::Bearer, "a bearer token was missing", None),
        (
            Pattern::PrivateKeys,
            "-----BEGIN RSA PRIVATE KEY-----\nMIIE\n-----END RSA PRIVATE KEY-----!",
            Some("‹private key›!"),
        ),
        (Pattern::PrivateKeys, "cut: -----BEGIN OPENSSH PRIVATE KEY-----\nb3Bl", Some("cut: ‹private key›")),
        (Pattern::PrivateKeys, "-----BEGIN PUBLIC KEY-----\nMIIB", None),
        (Pattern::Cards, "paid with 4111 1111 1111 1111.", Some("paid with ‹card›.")),
        (Pattern::Cards, "4111-1111-1111-1111 and 5500005555555559", Some("‹card› and ‹card›")),
        (Pattern::Cards, "378282246310005", Some("‹card›")),
        (Pattern::Cards, "4111 1111 1111 1112", None),
        (Pattern::Cards, "at 1700000000000 ms", None),
        (Pattern::Cards, "order 12345", None),
        (Pattern::Emails, "from ada.lovelace+ops@mail.example.co.uk, cc", Some("from ‹email›, cc")),
        (Pattern::Emails, "user@localhost and @handle", None),
        (Pattern::Headers, "Cookie: a=b", None),
        (Pattern::Emails, "nothing here", None),
    ];
    for (pattern, text, wanted) in cases {
        assert_eq!(masked(pattern, text).as_deref(), wanted, "{pattern:?}: {text}");
    }
}

#[test]
fn a_card_number_is_one_whose_thirteen_to_nineteen_digits_pass_luhns_check() {
    let cases = [
        ("4111111111111111", true),
        ("4111 1111 1111 1111", true),
        ("4111111111111112", false),
        ("4222222222222", true),
        ("411111111111", false),
        ("41111111111111111111", false),
        ("6011111111111117", true),
    ];
    for (text, card) in cases {
        assert_eq!(luhn(text), card, "{text}");
    }
}

#[test]
fn a_header_is_known_by_its_key_alone_or_by_its_last_word() {
    let cases = [
        ("http.request.header.authorization", true),
        ("http.request.header.cookie", true),
        ("http.response.header.set-cookie", true),
        ("Authorization", true),
        ("proxy-authorization", true),
        ("http.request.header.content-type", false),
        ("authorization.kind", false),
        ("cookies", false),
    ];
    for (key, header) in cases {
        assert_eq!(is_header(key), header, "{key}");
    }
}

#[test]
fn a_projects_secret_is_masked_wherever_it_is_the_longest_first_and_one_too_short_is_not_sought() {
    let secrets = vec!["s3cret-one".to_string(), "s3cret-one-longer".to_string(), "abc".to_string()];
    let mut redaction = Redaction::new(Rules::default(), secrets, b"");
    let cases = [
        ("key=s3cret-one-longer;", "key=‹secret›;"),
        ("s3cret-ones3cret-one", "‹secret›‹secret›"),
        ("abc stays: too short to be told from text", "abc stays: too short to be told from text"),
        ("S3CRET-ONE is another text", "S3CRET-ONE is another text"),
    ];
    for (text, wanted) in cases {
        assert_eq!(redaction.text(text), wanted, "{text}");
    }
    assert_eq!(redaction.counts.secrets, 2, "each value once, whatever it held");
}

#[test]
fn a_setting_is_changed_part_by_part_and_what_cannot_be_is_refused_in_a_sentence() {
    let all_on = Rules::default();
    let changed = all_on
        .changed(&json!({ "patterns": { "emails": false, "cards": true }, "allowed": [" user.id ", "user.id", "region"] }))
        .unwrap();
    assert!(!changed.on(Pattern::Emails) && changed.on(Pattern::Cards));
    assert_eq!(changed.allowed, Some(vec!["user.id".to_string(), "region".to_string()]));
    let again = changed.changed(&json!({ "allowed": null, "hashed": ["user.id"] })).unwrap();
    assert_eq!(
        (again.allowed.clone(), again.hashed.clone(), again.on(Pattern::Emails)),
        (None, vec!["user.id".into()], false)
    );
    assert_eq!(Rules::read(&again.said()), again, "read back as it is said");
    assert_eq!(Rules::read(&Value::Null), Rules::default(), "nothing kept is every pattern on");

    let long = "k".repeat(256);
    let many: Vec<String> = (0..201).map(|nth| format!("key.{nth}")).collect();
    let refused = [
        (json!({ "patterns": { "phones": true } }), "no pattern `phones`"),
        (json!({ "patterns": { "emails": "off" } }), "`redaction.patterns.emails` is true or false"),
        (json!({ "patterns": [] }), "`redaction.patterns` is an object"),
        (json!({ "allowed": "user.id" }), "`redaction.allowed` is a list"),
        (json!({ "allowed": [""] }), "empty"),
        (json!({ "hashed": [long] }), "longer than 255"),
        (json!({ "hashed": ["two\nlines"] }), "not one line"),
        (json!({ "hashed": many }), "at most 200"),
        (json!({ "hashed": [1] }), "only keys, as text"),
        (json!({ "masked": [] }), "nothing called `masked`"),
        (json!("everything"), "is an object"),
    ];
    for (asked, words) in refused {
        let said = all_on.changed(&asked).unwrap_err();
        assert!(said.contains(words), "{asked}: {said}");
    }
}

fn text(key: &str, value: &str) -> Value {
    json!({ "key": key, "value": { "stringValue": value } })
}

fn request(attrs: Vec<Value>) -> Vec<u8> {
    let point = json!({ "timeUnixNano": "1700000000000000000", "asInt": "1", "attributes": attrs });
    let metric = json!({ "name": "tries", "unit": "1", "gauge": { "dataPoints": [point] } });
    let resource = json!({ "attributes": [text("service.name", "shop"), text("host.name", "box-1")] });
    let body = json!({ "resourceMetrics": [{ "resource": resource, "scopeMetrics": [{ "scope": { "name": "q" }, "metrics": [metric] }] }] });
    serde_json::to_vec(&body).unwrap()
}

/// The point's attributes as its item says them, and the counts, of `attrs` redacted by `rules` with `key`.
fn redacted(rules: &Rules, key: &[u8], attrs: Vec<Value>) -> (Value, Value) {
    let mut redaction = Redaction::new(rules.clone(), vec!["tok-planted-9".into()], key);
    let batch = received::redacted(
        &request(attrs),
        Encoding::Json,
        Signal::Metrics,
        (&Limits::default(), WARN),
        &mut redaction,
    )
    .unwrap();
    let item = &batch.items[0];
    assert_eq!(item["service"], "shop", "a key a row is made of is kept whatever the list names");
    (serde_json::from_str(item["attrs"].as_str().unwrap()).unwrap(), redaction.counts.said())
}

#[test]
fn a_request_is_redacted_before_its_items_are_made_and_counted_by_rule_and_never_by_what() {
    let header = json!({ "key": "http.request.header.authorization", "value": { "arrayValue": { "values": [{ "stringValue": "Basic dXNlcjpwYXNz" }] } } });
    let nested = json!({ "key": "ctx", "value": { "kvlistValue": { "values": [text("cookie", "sid=1"), text("note", "tok-planted-9 used")] } } });
    let attrs =
        || vec![text("user.id", "u-1"), text("mail", "ada@example.com"), header.clone(), nested.clone()];

    let (kept, counts) = redacted(&Rules::default(), b"k", attrs());
    assert_eq!(
        kept,
        json!({
            "ctx": { "cookie": "‹header›", "note": "‹secret› used" }, "http.request.header.authorization": "‹header›",
            "mail": "‹email›", "user.id": "u-1",
        })
    );
    assert_eq!(
        counts,
        json!({
            "masked": { "secrets": 1, "bearer": 0, "headers": 2, "private_keys": 0, "cards": 0, "emails": 1 },
            "dropped": 0, "hashed": 0,
        })
    );

    // Only the keys named, the rest of the point's and the resource's dropped; the one grouped by hashed.
    let rules = Rules::default()
        .changed(&json!({ "patterns": { "headers": false }, "allowed": ["user.id", "ctx"], "hashed": ["user.id"] }))
        .unwrap();
    let (kept, counts) = redacted(&rules, b"project-one", attrs());
    let hashed = kept["user.id"].as_str().unwrap().to_string();
    assert!(hashed.starts_with("hash:") && hashed.len() == 21 && !hashed.contains("u-1"), "{hashed}");
    assert_eq!(kept, json!({ "ctx": { "cookie": "sid=1", "note": "‹secret› used" }, "user.id": hashed }));
    assert_eq!(
        (&counts["dropped"], &counts["hashed"]),
        (&json!(3), &json!(1)),
        "two of the point's, the host"
    );

    // The same value is the same hash with the same key, and another with another.
    assert_eq!(redacted(&rules, b"project-one", attrs()).0["user.id"], hashed.as_str());
    assert_ne!(redacted(&rules, b"project-two", attrs()).0["user.id"], hashed.as_str());
}

#[test]
fn texts_read_beside_attributes_are_masked_a_log_body_a_span_name_and_its_error() {
    let mut redaction = Redaction::new(Rules::default(), vec!["tok-planted-9".into()], b"");
    let record = json!({
        "timeUnixNano": "1", "severityNumber": 17,
        "body": { "kvlistValue": { "values": [text("msg", "card 4111111111111111"), text("authorization", "x")] } },
    });
    let body = json!({ "resourceLogs": [{ "scopeLogs": [{ "logRecords": [record] }] }] });
    let logs = received::redacted(
        &serde_json::to_vec(&body).unwrap(),
        Encoding::Json,
        Signal::Logs,
        (&Limits::default(), WARN),
        &mut redaction,
    )
    .unwrap();
    assert_eq!(logs.items[0]["body"], r#"{"authorization":"‹header›","msg":"card ‹card›"}"#);

    let span = json!({
        "traceId": "01".repeat(16), "spanId": "01".repeat(8), "name": "GET /t/tok-planted-9", "kind": 2,
        "status": { "code": 2, "message": "denied ada@example.com" },
    });
    let body = json!({ "resourceSpans": [{ "scopeSpans": [{ "spans": [span] }] }] });
    let spans = received::redacted(
        &serde_json::to_vec(&body).unwrap(),
        Encoding::Json,
        Signal::Spans,
        (&Limits::default(), WARN),
        &mut redaction,
    )
    .unwrap();
    assert_eq!(
        (&spans.items[0]["name"], &spans.items[0]["error"]),
        (&json!("GET /t/‹secret›"), &json!("denied ‹email›"))
    );
}

#[test]
fn what_is_said_another_way_has_its_texts_and_its_headers_masked() {
    let mut redaction = Redaction::new(Rules::default(), vec!["tok-planted-9".into()], b"");
    let mut said = json!({ "items": [{ "body": "tok-planted-9 by ada@example.com", "Cookie": "a=b", "n": 4111111111111111u64 }] });
    redaction.json(&mut said);
    assert_eq!(
        said,
        json!({ "items": [{ "body": "‹secret› by ‹email›", "Cookie": "‹header›", "n": 4111111111111111u64 }] })
    );
    assert_eq!(Redaction::none().text("ada@example.com"), "ada@example.com", "none does nothing");
}

#[test]
fn an_attributes_name_is_masked_as_its_value_is_and_no_value_is_lost_where_two_come_to_one_name() {
    let nested =
        json!({ "key": "ctx", "value": { "kvlistValue": { "values": [text("by.ada@example.com", "n")] } } });
    let attrs = vec![
        text("tok-planted-9", "one"),
        text("user.id", "u-1"),
        text("mail.ada@example.com", "first"),
        text("mail.bob@example.com", "second"),
        text("mail.ada@example.com", "said again"),
        nested,
    ];
    let (kept, counts) = redacted(&Rules::default(), b"k", attrs.clone());
    assert_eq!(
        kept,
        json!({
            "‹secret›": "one", "user.id": "u-1", "‹email›": "said again", "‹email› 2": "second",
            "ctx": { "‹email›": "n" },
        }),
        "a name said twice is one name still, the last of it kept"
    );
    assert_eq!(
        (&counts["masked"]["secrets"], &counts["masked"]["emails"]),
        (&json!(1), &json!(3)),
        "{counts}"
    );

    // What a project names it names as it is sent, and what is kept of it is masked all the same.
    let rules = Rules::default()
        .changed(&json!({ "allowed": ["tok-planted-9", "user.id"], "hashed": ["tok-planted-9"] }))
        .unwrap();
    let (kept, _) = redacted(&rules, b"k", attrs);
    assert!(kept["‹secret›"].as_str().is_some_and(|one| one.starts_with("hash:")), "{kept}");
    assert_eq!(kept.as_object().map(|all| all.len()), Some(2), "{kept}");

    // A header is known by the name it came by, and a name that is there already is not written over.
    let mut redaction = Redaction::new(Rules::default(), vec!["tok-planted-9".into()], b"");
    let mut said = json!({ "‹secret›": 1, "tok-planted-9": 2, "tok-planted-9.cookie": "sid=1", "plain": 3 });
    redaction.json(&mut said);
    assert_eq!(said, json!({ "‹secret›": 1, "‹secret› 2": 2, "‹secret›.cookie": "‹header›", "plain": 3 }));
}

#[test]
fn the_names_offered_as_a_tables_columns_are_masked_too() {
    let mut redaction = Redaction::new(Rules::default(), vec!["tok-planted-9".into()], b"");
    let attrs = vec![text("seen.tok-planted-9", "1"), text("region", "eu")];
    let batch = received::redacted(
        &request(attrs),
        Encoding::Json,
        Signal::Metrics,
        (&Limits::default(), WARN),
        &mut redaction,
    )
    .unwrap();
    let keys = received::keys_of(&batch.items);
    assert!(keys.iter().any(|key| key == "seen.‹secret›"), "{keys:?}");
    assert!(!format!("{keys:?}").contains("tok-planted-9"), "{keys:?}");
}
