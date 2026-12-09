//! Attributes carried as an object (card 1206, T4; `docs/design/telemetry-tables.md` §2.5): a span's, a point's and a
//! log record's, each key a value a table's contract may make a column of, after the redaction and held to a most;
//! a point's written `attrs` kept beside them as it was. Both encodings.

use received::redact::{Redaction, Rules};
use received::way::Signal;
use received::{Encoding, Limits, MOST_ATTRIBUTES, WARN};
use serde_json::{Value, json};

use crate::logs::record;
use crate::pb::{V, service};
use crate::spans::root;

#[test]
fn a_span_carries_its_attributes_as_an_object_each_by_its_key() {
    let span = crate::spans::S {
        attrs: vec![
            ("http.route", V::Str("/checkout")),
            ("customer.tier", V::Str("gold")),
            ("retries", V::Int(3)),
            ("cached", V::Bool(false)),
            ("ratio", V::Double(0.5)),
            ("tags", V::Array(vec![V::Str("a"), V::Str("b")])),
        ],
        ..root(1)
    };
    let batch = crate::spans::both(&service("shop"), &[span]);
    assert_eq!(
        batch.items[0]["attributes"],
        json!({ "http.route": "/checkout", "customer.tier": "gold", "retries": 3, "cached": false, "ratio": 0.5, "tags": "[\"a\",\"b\"]" })
    );
    // What was there before stays as it was.
    assert_eq!(batch.items[0]["route"], json!("/checkout"));
}

#[test]
fn a_log_record_carries_its_attributes_too_which_were_not_read_before() {
    let log = crate::logs::L {
        attrs: vec![("user.id", V::Str("u-7")), ("payment.provider", V::Str("acme"))],
        ..record(17)
    };
    let batch = crate::logs::both(&[log], WARN);
    assert_eq!(batch.items[0]["attributes"], json!({ "user.id": "u-7", "payment.provider": "acme" }));
    // Its id is made of what it was before: a record sent again is the same row.
    let bare = crate::logs::both(&[record(17)], WARN);
    assert_eq!(batch.items[0]["id"], bare.items[0]["id"]);
    assert_eq!(bare.items[0]["attributes"], json!({}));
}

#[test]
fn a_points_written_attrs_stay_as_they_were_beside_the_object() {
    let point = crate::metrics::P {
        attrs: vec![("a", V::Str("x")), ("b", V::Int(2))],
        ..crate::metrics::point(crate::metrics::PV::Int(3))
    };
    let batch = crate::metrics::both(&service("shop"), &[crate::metrics::gauge(vec![point])]);
    assert_eq!(batch.items[0]["attrs"], json!(r#"{"a":"x","b":2}"#));
    assert_eq!(batch.items[0]["attributes"], json!({ "a": "x", "b": 2 }));
}

#[test]
fn attributes_past_the_most_are_cut_and_counted_and_a_long_text_is_cut() {
    let keys: Vec<&'static str> =
        (0..MOST_ATTRIBUTES + 6).map(|nth| &*Box::leak(format!("k{nth:03}").into_boxed_str())).collect();
    let long: &'static str = Box::leak("x".repeat(Limits::default().most_text + 50).into_boxed_str());
    let mut attrs: Vec<(&'static str, V)> = keys.iter().map(|key| (*key, V::Str("v"))).collect();
    attrs[0] = ("k000", V::Str(long));
    let span = crate::spans::S { attrs, ..root(1) };
    let batch = crate::spans::both(&service("shop"), &[span]);
    let kept = batch.items[0]["attributes"].as_object().unwrap();
    assert_eq!(kept.len(), MOST_ATTRIBUTES);
    assert!(kept.contains_key("k000") && !kept.contains_key(&format!("k{:03}", MOST_ATTRIBUTES)));
    assert!(kept["k000"].as_str().unwrap().len() <= Limits::default().most_text + '…'.len_utf8());
    assert_eq!(batch.left.cut, 1);
}

#[test]
fn an_attribute_is_what_the_redaction_left_of_it() {
    let mut redaction = Redaction::new(Rules::default(), vec!["tok-planted-9".into()], b"");
    let text = |key: &str, value: &str| json!({ "key": key, "value": { "stringValue": value } });
    let record = json!({
        "timeUnixNano": "1", "severityNumber": 17, "body": { "stringValue": "paid" },
        "attributes": [text("customer.email", "ada@example.com"), text("token", "tok-planted-9"), text("tier", "gold")],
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
    assert_eq!(
        logs.items[0]["attributes"],
        json!({ "customer.email": "‹email›", "token": "‹secret›", "tier": "gold" })
    );
    let said: Value = serde_json::to_value(&logs.items).unwrap();
    assert!(!said.to_string().contains("tok-planted-9") && !said.to_string().contains("ada@example.com"));
}

#[test]
fn the_keys_that_came_are_said_once_each_in_the_order_first_seen_and_never_a_value() {
    let items = [
        json!({ "attributes": { "b": "secret-ish", "a": 1 } }),
        json!({ "attributes": { "a": 2, "c": true } }),
        json!({ "name": "no attributes" }),
    ];
    let keys = received::keys_of(&items);
    assert_eq!(keys, ["a", "b", "c"].map(String::from), "serde_json keeps an object's keys in order");
    let many: Vec<Value> =
        (0..MOST_ATTRIBUTES + 5).map(|nth| json!({ "attributes": { format!("k{nth:03}"): 1 } })).collect();
    assert_eq!(received::keys_of(&many).len(), MOST_ATTRIBUTES);
}
