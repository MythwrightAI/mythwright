//! Log records: which are kept, by severity number or text; their time, body and ids; both encodings.

use received::{Encoding, Limits, WARN, logs};
use serde_json::{Value, json};

use crate::pb::{Attrs, Pb, V, attrs_json, attrs_pb, hex, request_json, request_pb, service};
use crate::pinned::n;

pub const TIME: u64 = 1_700_000_000_123_000_000;

/// A record as a case writes it.
#[derive(Debug, Clone)]
pub struct L {
    pub time: u64,
    pub observed: u64,
    pub severity: i64,
    pub text: &'static str,
    pub body: Option<V>,
    pub trace: Vec<u8>,
    pub span: Vec<u8>,
    /// Its attributes (card 1206, T4).
    pub attrs: Attrs,
}

pub fn record(severity: i64) -> L {
    L {
        time: TIME,
        observed: TIME + 5,
        severity,
        text: "",
        body: Some(V::Str("disk almost full")),
        trace: vec![3; 16],
        span: vec![4; 8],
        attrs: Vec::new(),
    }
}

impl L {
    pub fn pb(&self) -> Pb {
        let f = |field: &str| n("logs", "LogRecord", field);
        let mut log = Pb::new()
            .fixed64(f("time_unix_nano"), self.time)
            .fixed64(f("observed_time_unix_nano"), self.observed)
            .varint(f("severity_number"), self.severity as u64)
            .text(f("severity_text"), self.text)
            .bytes(f("trace_id"), &self.trace)
            .bytes(f("span_id"), &self.span);
        if let Some(body) = &self.body {
            log = log.msg(f("body"), body.pb());
        }
        Pb([log.0, attrs_pb(f("attributes"), &self.attrs).0].concat())
    }

    pub fn json(&self) -> Value {
        let mut log = json!({
            "timeUnixNano": self.time.to_string(),
            "observedTimeUnixNano": self.observed.to_string(),
            "severityNumber": self.severity,
            "severityText": self.text,
            "traceId": hex(&self.trace),
            "spanId": hex(&self.span),
        });
        if let Some(body) = &self.body {
            log["body"] = body.json();
        }
        if !self.attrs.is_empty() {
            log["attributes"] = attrs_json(&self.attrs);
        }
        log
    }
}

pub fn both(all: &[L], level: i64) -> received::Batch {
    let pb = logs(
        &request_pb("logs", &service("shop"), all.iter().map(L::pb).collect()),
        Encoding::Protobuf,
        &Limits::default(),
        level,
    )
    .unwrap();
    let js = logs(
        &request_json("logs", &service("shop"), all.iter().map(L::json).collect()),
        Encoding::Json,
        &Limits::default(),
        level,
    )
    .unwrap();
    assert_eq!(pb, js, "the same request read as protobuf and as JSON");
    pb
}

#[test]
fn a_record_is_kept_at_the_level_or_above_by_its_number_or_where_it_has_none_by_its_text() {
    // Each record's severity number and text, and whether it is kept at WARN.
    let cases: [(i64, &str, Option<bool>); 12] = [
        (9, "", Some(false)),
        (12, "", Some(false)),
        (13, "", Some(true)),
        (17, "", Some(true)),
        (24, "", Some(true)),
        (0, "WARN", Some(true)),
        (0, "warning", Some(true)),
        (0, "Err", Some(true)),
        (0, "ERROR2", Some(true)),
        (0, "info", Some(false)),
        (0, "", None),
        (0, "loud", None),
    ];
    for (severity, text, kept) in cases {
        let batch = both(&[L { text, ..record(severity) }], WARN);
        let said = (batch.items.len(), batch.left.not_kept, batch.left.no_severity);
        let wanted = match kept {
            Some(true) => (1, 0, 0),
            Some(false) => (0, 1, 0),
            None => (0, 0, 1),
        };
        assert_eq!(said, wanted, "{severity} {text:?}");
    }
    assert_eq!(received::severity_of_text("ERROR2"), Some(18));
    assert_eq!(received::severity_name(18), "ERROR");
    assert_eq!(both(&[record(9)], 9).items.len(), 1, "the level is the receiver's to say");
}

#[test]
fn a_record_is_made_into_its_service_time_severity_body_and_ids() {
    let item = both(&[record(17)], WARN).items[0].clone();
    assert_eq!(item["service"], json!("shop"));
    assert_eq!(item["time"], json!(TIME / 1_000_000));
    assert_eq!(item["severity"], json!("ERROR"));
    assert_eq!(item["body"], json!("disk almost full"), "a string body as it is");
    assert_eq!((&item["trace"], &item["span"]), (&json!(hex(&[3; 16])), &json!(hex(&[4; 8]))));
    // Where its own time is 0, the time it was observed (spec).
    let observed = both(&[L { time: 0, ..record(17) }], WARN).items[0].clone();
    assert_eq!(observed["time"], json!((TIME + 5) / 1_000_000));
}

#[test]
fn a_body_that_is_not_a_string_is_written_one_way() {
    let body = V::List(vec![("user", V::Int(7)), ("action", V::Str("login"))]);
    let item = both(&[L { body: Some(body), ..record(17) }], WARN).items[0].clone();
    assert_eq!(item["body"], json!(r#"{"action":"login","user":7}"#));
    assert_eq!(both(&[L { body: None, ..record(17) }], WARN).items[0]["body"], json!(""));
}

#[test]
fn a_records_ids_that_are_not_valid_are_as_if_not_said_and_it_is_still_kept() {
    let item = both(&[L { trace: vec![0; 16], span: vec![1; 3], ..record(17) }], WARN).items[0].clone();
    assert_eq!((&item["trace"], &item["span"]), (&json!(""), &json!("")));
}

#[test]
fn two_records_alike_in_the_same_nanosecond_are_one_id_and_any_difference_is_another() {
    let id = |log: L| both(&[log], WARN).items[0]["id"].clone();
    // Its scope and its own attributes are not in its id: records alike in all else are one row.
    assert_eq!(id(record(17)), id(record(18)));
    assert_ne!(id(record(17)), id(L { time: TIME + 1, ..record(17) }));
    assert_ne!(id(record(17)), id(L { body: Some(V::Str("other")), ..record(17) }));
    assert_ne!(id(record(17)), id(L { span: vec![5; 8], ..record(17) }));
}
