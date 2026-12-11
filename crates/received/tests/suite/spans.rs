//! Spans: which are kept, what each is made into, and its id; both encodings.

use received::{Encoding, Limits, spans};
use serde_json::{Value, json};

use crate::pb::{Attrs, Pb, Under, V, attrs_json, attrs_pb, hex, request_json, request_pb, service};
use crate::pinned::{e, n};

/// A span as a case writes it.
#[derive(Debug, Clone)]
pub struct S {
    pub trace: Vec<u8>,
    pub span: Vec<u8>,
    pub parent: Vec<u8>,
    pub name: &'static str,
    pub kind: &'static str,
    pub start: u64,
    pub end: u64,
    pub attrs: Attrs,
    pub status: Option<(&'static str, &'static str)>,
    pub exception: Option<&'static str>,
}

pub fn root(nth: u8) -> S {
    S {
        trace: vec![nth; 16],
        span: vec![nth; 8],
        parent: vec![],
        name: "GET /items",
        kind: "SPAN_KIND_SERVER",
        start: 1_700_000_000_000_000_000,
        end: 1_700_000_000_250_000_000,
        attrs: vec![("http.route", V::Str("/items"))],
        status: None,
        exception: None,
    }
}

impl S {
    pub fn pb(&self) -> Pb {
        let f = |field: &str| n("trace", "Span", field);
        let mut span = Pb::new()
            .bytes(f("trace_id"), &self.trace)
            .bytes(f("span_id"), &self.span)
            .bytes(f("parent_span_id"), &self.parent)
            .text(f("name"), self.name)
            .varint(f("kind"), e("trace", "SpanKind", self.kind) as u64)
            .fixed64(f("start_time_unix_nano"), self.start)
            .fixed64(f("end_time_unix_nano"), self.end);
        span = Pb([span.0, attrs_pb(f("attributes"), &self.attrs).0].concat());
        if let Some(message) = self.exception {
            let event = Pb::new().text(n("trace", "Span.Event", "name"), "exception");
            let event = Pb([
                event.0,
                attrs_pb(
                    n("trace", "Span.Event", "attributes"),
                    &vec![("exception.message", V::Str(message))],
                )
                .0,
            ]
            .concat());
            span = span.msg(f("events"), event);
        }
        if let Some((code, message)) = self.status {
            let status = Pb::new()
                .text(n("trace", "Status", "message"), message)
                .varint(n("trace", "Status", "code"), e("trace", "StatusCode", code) as u64);
            span = span.msg(f("status"), status);
        }
        span
    }

    pub fn json(&self) -> Value {
        let mut span = json!({
            "traceId": hex(&self.trace),
            "spanId": hex(&self.span),
            "parentSpanId": hex(&self.parent),
            "name": self.name,
            "kind": e("trace", "SpanKind", self.kind),
            "startTimeUnixNano": self.start.to_string(),
            "endTimeUnixNano": self.end.to_string(),
            "attributes": attrs_json(&self.attrs),
        });
        if let Some(message) = self.exception {
            span["events"] = json!([{ "name": "exception", "attributes": attrs_json(&vec![("exception.message", V::Str(message))]) }]);
        }
        if let Some((code, message)) = self.status {
            span["status"] = json!({ "message": message, "code": e("trace", "StatusCode", code) });
        }
        span
    }
}

/// The spans of a request sent both ways, the same both ways.
pub fn both(under: &Under, all: &[S]) -> received::Batch {
    let pb = spans(
        &request_pb("traces", under, all.iter().map(S::pb).collect()),
        Encoding::Protobuf,
        &Limits::default(),
    )
    .unwrap();
    let js = spans(
        &request_json("traces", under, all.iter().map(S::json).collect()),
        Encoding::Json,
        &Limits::default(),
    )
    .unwrap();
    assert_eq!(pb, js, "the same request read as protobuf and as JSON");
    pb
}

#[test]
fn a_span_is_kept_where_it_has_no_parent_is_a_servers_or_a_consumers_or_failed() {
    let child = |nth: u8, kind: &'static str| S { parent: vec![99; 8], kind, ..root(nth) };
    let failed = S { status: Some(("STATUS_CODE_ERROR", "it broke")), ..child(5, "SPAN_KIND_CLIENT") };
    let cases = [
        (root(1), true),
        (child(2, "SPAN_KIND_SERVER"), true),
        (child(3, "SPAN_KIND_CONSUMER"), true),
        (child(4, "SPAN_KIND_CLIENT"), false),
        (failed, true),
        (child(6, "SPAN_KIND_INTERNAL"), false),
        (child(7, "SPAN_KIND_PRODUCER"), false),
    ];
    let all: Vec<S> = cases.iter().map(|(span, _)| span.clone()).collect();
    let batch = both(&service("shop"), &all);
    let kept: Vec<String> =
        batch.items.iter().map(|item| item["span"].as_str().unwrap().to_string()).collect();
    let wanted: Vec<String> =
        cases.iter().filter(|(_, kept)| *kept).map(|(span, _)| hex(&span.span)).collect();
    assert_eq!(kept, wanted);
    assert_eq!(batch.left.not_kept, 3);
    assert_eq!(batch.left.dropped(), 3);
}

#[test]
fn a_span_is_made_into_its_ids_service_name_kind_status_times_error_and_route() {
    let under = Under {
        resource: vec![
            ("service.name", V::Str("shop")),
            ("service.instance.id", V::Str("shop-1")),
            ("host.name", V::Str("a")),
        ],
        ..service("shop")
    };
    let span = S { status: Some(("STATUS_CODE_ERROR", "")), exception: Some("no such item"), ..root(1) };
    let batch = both(&under, &[span]);
    let item = &batch.items[0];
    assert_eq!(item["trace"], json!(hex(&[1; 16])));
    assert_eq!(item["span"], json!(hex(&[1; 8])));
    assert_eq!(item["parent"], json!(""));
    assert_eq!((&item["service"], &item["instance"]), (&json!("shop"), &json!("shop-1")));
    assert_eq!(
        (&item["name"], &item["kind"], &item["status"]),
        (&json!("GET /items"), &json!("server"), &json!("error"))
    );
    assert_eq!(item["start"], json!(1_700_000_000_000u64));
    assert_eq!(item["ms"], json!(250.0));
    // How long it took is to the microsecond, as a person reads milliseconds: never the nanoseconds' long tail (card 1183).
    let odd = S { end: 1_700_000_000_000_000_000 + 24_440_453, ..root(2) };
    assert_eq!(both(&under, &[odd]).items[0]["ms"], json!(24.44));
    let short = S { end: 1_700_000_000_000_000_000 + 1_234_567, ..root(3) };
    assert_eq!(both(&under, &[short]).items[0]["ms"], json!(1.235));
    // The status's message, or where it says none, the exception's.
    assert_eq!(item["error"], json!("no such item"));
    assert_eq!(item["route"], json!("/items"));
    let said =
        S { status: Some(("STATUS_CODE_ERROR", "timed out")), exception: Some("no such item"), ..root(1) };
    assert_eq!(both(&under, &[said]).items[0]["error"], json!("timed out"));
}

#[test]
fn a_span_sent_again_is_the_same_item_and_its_id_is_its_trace_and_span() {
    let first = both(&service("shop"), &[root(1)]);
    let again = both(&service("shop"), &[S { name: "renamed", ..root(1) }]);
    assert_eq!(first.items[0]["id"], again.items[0]["id"]);
    assert_eq!(first.items[0]["id"].as_str().unwrap().len(), 64, "a SHA-256, as hex");
    assert_ne!(both(&service("shop"), &[root(2)]).items[0]["id"], first.items[0]["id"]);
}

#[test]
fn a_span_whose_ids_are_not_as_the_spec_has_them_is_left_out_and_counted() {
    let cases = [
        S { trace: vec![], ..root(1) },
        S { trace: vec![1; 15], ..root(1) },
        S { trace: vec![0; 16], ..root(1) },
        S { span: vec![1; 7], ..root(1) },
        S { span: vec![0; 8], ..root(1) },
        S { parent: vec![1; 4], ..root(1) },
        S { parent: vec![0; 8], ..root(1) },
    ];
    for span in cases {
        let batch = both(&service("shop"), std::slice::from_ref(&span));
        assert!(batch.items.is_empty(), "{span:?}");
        assert_eq!(batch.left.bad_ids, 1, "{span:?}");
    }
}

#[test]
fn a_kind_or_a_status_the_release_does_not_have_is_said_as_its_number() {
    let mut span = root(1).pb();
    // A server's span whose status code is 7, a code the release does not have, and so not an error.
    span = span.msg(n("trace", "Span", "status"), Pb::new().varint(n("trace", "Status", "code"), 7));
    let body = request_pb("traces", &service("shop"), vec![span]);
    let batch = spans(&body, Encoding::Protobuf, &Limits::default()).unwrap();
    assert_eq!(batch.items[0]["status"], json!("7"));
    let odd = S { parent: vec![9; 8], ..root(2) }.pb().varint(n("trace", "Span", "kind"), 9);
    let body = request_pb("traces", &service("shop"), vec![odd]);
    assert_eq!(spans(&body, Encoding::Protobuf, &Limits::default()).unwrap().left.not_kept, 1);
    assert_eq!(received::kind_of(9), "9");
}
