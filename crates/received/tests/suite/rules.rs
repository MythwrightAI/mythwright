//! The rules for what comes from outside: a body that is not well made is
//! refused whole and nothing panics; what is not read is passed over by
//! its wire type; nesting is held; and what a request makes is bounded.

use received::{CUT, DEEPEST, Encoding, Limits, logs, metrics, spans};
use serde_json::json;

use crate::logs::record;
use crate::metrics::{P, PV, counter, gauge, point};
use crate::pb::{Attrs, Pb, Under, V, put_varint, request_json, request_pb, service};
use crate::pinned::n;
use crate::spans::{S, root};

fn traces(span: Pb) -> Vec<u8> {
    request_pb("traces", &service("shop"), vec![span])
}

fn refused(body: &[u8]) -> String {
    match spans(body, Encoding::Protobuf, &Limits::default()) {
        Err(refused) => refused.0,
        Ok(batch) => panic!("expected the body refused, and it was read: {batch:?}"),
    }
}

#[test]
fn a_number_past_ten_bytes_or_past_64_bits_is_refused_whole() {
    let mut body = vec![0x0a];
    body.extend([0xff; 10]);
    body.push(0x01);
    assert!(refused(&body).contains("past ten bytes"), "{}", refused(&body));
    let mut wide = vec![0x08];
    wide.extend([0xff; 9]);
    wide.push(0x02);
    assert!(refused(&wide).contains("past 64 bits"));
    // The largest there is, ten bytes long, is read (as a field the request does not have: passed over).
    let mut most = vec![0x10];
    most.extend([0xff; 9]);
    most.push(0x01);
    assert!(spans(&most, Encoding::Protobuf, &Limits::default()).is_ok());
}

#[test]
fn a_length_past_the_end_of_the_body_is_refused_whole() {
    let mut body = vec![0x0a];
    put_varint(&mut body, 1_000);
    body.extend([0; 10]);
    assert!(refused(&body).contains("1000 bytes long, and 10 are left"), "{}", refused(&body));
    // A length that would overflow, as well.
    let mut huge = vec![0x0a];
    put_varint(&mut huge, u64::MAX);
    assert!(refused(&huge).starts_with("The request is not OTLP"));
}

#[test]
fn a_field_the_decoder_does_not_read_is_passed_over_by_each_wire_type() {
    let span = root(1).pb().varint(1_000, 5).fixed64(1_001, 6).bytes(1_002, b"seven").fixed32(1_003, 8);
    let batch = spans(&traces(span), Encoding::Protobuf, &Limits::default()).unwrap();
    assert_eq!(batch.items.len(), 1);
    // And in JSON, a key it does not know is ignored, as is one written as its protobuf name.
    let mut span = root(1).json();
    span["somethingNew"] = json!({ "deep": [1, 2] });
    span["parent_span_id"] = json!("not even hex");
    let body = request_json("traces", &service("shop"), vec![span]);
    assert_eq!(spans(&body, Encoding::Json, &Limits::default()).unwrap().items.len(), 1);
}

#[test]
fn a_group_and_the_wire_types_six_and_seven_are_refused_whole() {
    for wire in [3, 4, 6, 7] {
        let span = root(1).pb().tag(1_000, wire);
        let said = refused(&traces(span));
        assert!(said.contains("1000"), "wire type {wire}: {said}");
    }
    assert!(refused(&[0x00]).contains("numbered 0"));
}

#[test]
fn a_field_read_with_another_wire_type_than_its_own_is_refused_whole() {
    let span = Pb::new().varint(n("trace", "Span", "trace_id"), 1);
    assert!(refused(&traces(span)).contains("traceId"));
}

#[test]
fn a_repeated_field_packed_and_one_not_in_one_message_are_both_read_past() {
    // A histogram point's bucket counts (`repeated fixed64`): once packed, then twice as fields of their own.
    let f = |field: &str| n("metrics", "HistogramDataPoint", field);
    let packed: Vec<u8> = [3u64, 4].iter().flat_map(|count| count.to_le_bytes()).collect();
    let point = Pb::new()
        .fixed64(f("time_unix_nano"), crate::metrics::AT)
        .fixed64(f("count"), 7)
        .bytes(f("bucket_counts"), &packed)
        .fixed64(f("bucket_counts"), 5)
        .fixed64(f("bucket_counts"), 6);
    let data = Pb::new()
        .msg(n("metrics", "Histogram", "data_points"), point)
        .varint(n("metrics", "Histogram", "aggregation_temporality"), 2);
    let metric = Pb::new()
        .text(n("metrics", "Metric", "name"), "latency")
        .msg(n("metrics", "Metric", "histogram"), data);
    let request = request_pb("metrics", &service("shop"), vec![metric]);
    let batch = metrics(&request, Encoding::Protobuf, &Limits::default()).unwrap();
    assert_eq!(batch.items[0]["count"], json!(7));
}

/// A value nested `deep` lists down.
fn nested(deep: usize) -> V {
    (1..deep).fold(V::Str("bottom"), |inner, _| V::List(vec![("in", inner)]))
}

#[test]
fn a_value_nested_past_the_deepest_is_written_as_cut_the_same_in_both_encodings() {
    let with = |deep: usize| {
        let attrs: Attrs = vec![("v", nested(deep))];
        crate::metrics::both(&service("shop"), &[counter(vec![P { attrs, ..point(PV::Int(1)) }])])
    };
    let kept = with(DEEPEST);
    assert!(kept.items[0]["attrs"].as_str().unwrap().contains("bottom"));
    assert_eq!(kept.left.deep, 0);
    // Still well inside the 128 levels `serde_json` reads, with the request's own wrappers.
    let past = with(DEEPEST + 4);
    let written = past.items[0]["attrs"].as_str().unwrap();
    assert!(!written.contains("bottom") && written.contains(CUT), "{written}");
    assert_eq!(past.left.deep, 1);
}

#[test]
fn a_json_body_past_what_serde_json_reads_is_refused_whole_and_nothing_panics() {
    let body = format!("{}{}", "[".repeat(10_000), "]".repeat(10_000));
    let said = spans(body.as_bytes(), Encoding::Json, &Limits::default()).unwrap_err();
    assert!(said.0.contains("not JSON as OTLP sends it"), "{said}");
    // An enum sent by its name, which OTLP's JSON does not allow (spec).
    let mut span = root(1).json();
    span["kind"] = json!("SPAN_KIND_SERVER");
    let body = request_json("traces", &service("shop"), vec![span]);
    assert!(spans(&body, Encoding::Json, &Limits::default()).unwrap_err().0.contains("`kind`"));
}

#[test]
fn invalid_utf8_in_a_string_is_replaced_and_the_rest_is_read() {
    let span = S { name: "x", ..root(1) }.pb().bytes(n("trace", "Span", "name"), &[b'o', 0xff, b'k']);
    let batch = spans(&traces(span), Encoding::Protobuf, &Limits::default()).unwrap();
    assert_eq!(batch.items[0]["name"], json!("o\u{fffd}k"));
}

#[test]
fn a_resource_said_twice_is_merged_as_protobuf_merges_it() {
    // A request whose ResourceSpans says its resource twice, both after its spans.
    let resource = Pb::new()
        .msgs(n("resource", "Resource", "attributes"), [crate::pb::kv("service.name", &V::Str("shop"))]);
    let scope = Pb::new().msg(n("trace", "ScopeSpans", "spans"), root(1).pb());
    let group = Pb::new()
        .msg(n("trace", "ResourceSpans", "scope_spans"), scope)
        .msg(
            n("trace", "ResourceSpans", "resource"),
            Pb::new()
                .msgs(n("resource", "Resource", "attributes"), [crate::pb::kv("host.name", &V::Str("a"))]),
        )
        .msg(n("trace", "ResourceSpans", "resource"), resource);
    let body = Pb::new().msg(n("collector/trace", "ExportTraceServiceRequest", "resource_spans"), group).0;
    let batch = spans(&body, Encoding::Protobuf, &Limits::default()).unwrap();
    // Its service is from the second, said after the spans: a resource is read before what is under it, wherever it is.
    assert_eq!(batch.items[0]["service"], json!("shop"));
}

#[test]
fn no_cut_of_a_well_made_body_and_no_byte_changed_in_it_panics() {
    let under =
        Under { resource: vec![("service.name", V::Str("shop")), ("deep", nested(30))], ..service("shop") };
    let body = request_pb(
        "traces",
        &under,
        vec![root(1).pb(), S { status: Some(("STATUS_CODE_ERROR", "x")), ..root(2) }.pb()],
    );
    for end in 0..body.len() {
        let _ = spans(&body[..end], Encoding::Protobuf, &Limits::default());
    }
    for at in 0..body.len() {
        for byte in [0x00, 0x01, 0x7f, 0x80, 0xff] {
            let mut changed = body.clone();
            changed[at] = byte;
            let _ = spans(&changed, Encoding::Protobuf, &Limits::default());
            let _ = metrics(&changed, Encoding::Protobuf, &Limits::default());
            let _ = logs(&changed, Encoding::Protobuf, &Limits::default(), 0);
        }
    }
    let json = request_json("traces", &under, vec![root(1).json()]);
    for end in 0..json.len() {
        let _ = spans(&json[..end], Encoding::Json, &Limits::default());
    }
}

#[test]
fn a_request_makes_at_most_its_most_items_and_counts_what_would_have_been_kept_past_it() {
    let limits = Limits { most_items: 3, ..Limits::default() };
    let all: Vec<Pb> = (1..=5)
        .map(|nth| root(nth).pb())
        .chain([S { parent: vec![9; 8], kind: "SPAN_KIND_CLIENT", ..root(6) }.pb()])
        .collect();
    let batch = spans(&request_pb("traces", &service("shop"), all), Encoding::Protobuf, &limits).unwrap();
    assert_eq!(batch.items.len(), 3);
    assert_eq!(
        (batch.left.over, batch.left.not_kept),
        (2, 1),
        "past the most, only what would have been kept is over"
    );
}

#[test]
fn the_first_item_past_the_most_bytes_ends_the_request_and_a_later_small_one_is_over_too() {
    let one = spans(
        &request_pb("traces", &service("shop"), vec![root(1).pb()]),
        Encoding::Protobuf,
        &Limits::default(),
    )
    .unwrap();
    let size = serde_json::to_string(&one.items[0]).unwrap().len();
    // Room for two items and a little: the third passes it and is over, and so is the small fourth after it.
    let limits = Limits { most_bytes: size * 2 + size / 2, ..Limits::default() };
    let big = S { name: "a name long enough to be over what is left", ..root(4) };
    let all = vec![root(1).pb(), root(2).pb(), big.pb(), S { name: "x", ..root(5) }.pb()];
    let batch = spans(&request_pb("traces", &service("shop"), all), Encoding::Protobuf, &limits).unwrap();
    assert_eq!(batch.items.len(), 2);
    assert_eq!(batch.left.over, 2);
    assert_eq!(batch.left.rejected(), 2, "reported to the sender as rejected");
    let written: usize = batch.items.iter().map(|item| serde_json::to_string(item).unwrap().len()).sum();
    assert!(written <= limits.most_bytes, "{written}");
}

#[test]
fn four_mebibytes_of_empty_spans_make_nothing_and_are_counted() {
    // A span with nothing in it: `spans` (field 2 of ScopeSpans), 0 bytes long. Its ids are not valid.
    let empty = Pb::new().bytes(n("trace", "ScopeSpans", "spans"), &[]).0;
    let count = 4 * 1024 * 1024 / empty.len();
    let scope = Pb(empty.repeat(count));
    let group = Pb::new().msg(n("trace", "ResourceSpans", "scope_spans"), scope);
    let body = Pb::new().msg(n("collector/trace", "ExportTraceServiceRequest", "resource_spans"), group).0;
    let batch = spans(&body, Encoding::Protobuf, &Limits::default()).unwrap();
    assert!(batch.items.is_empty());
    assert_eq!(batch.left.bad_ids, count as u64);
}

#[test]
fn a_service_name_of_a_mebibyte_under_many_points_is_cut_in_each_and_the_items_are_bounded() {
    let limits = Limits::default();
    let long: String = "s".repeat(1024 * 1024);
    let under = Under { resource: vec![("service.name", V::Owned(long))], ..service("shop") };
    let points: Vec<P> = (0..limits.most_items as u64 + 50)
        .map(|nth| P { time: crate::metrics::AT + nth * 60_000_000_000, ..point(PV::Int(1)) })
        .collect();
    let body = request_pb("metrics", &under, vec![gauge(points).pb()]);
    let batch = metrics(&body, Encoding::Protobuf, &limits).unwrap();
    // Each point carries the service's cut name, so the 4 MiB written ends the request before its most items do.
    let kept = batch.items.len();
    assert!(kept > 1_000 && kept < limits.most_items, "{kept}");
    assert_eq!(batch.left.over, (limits.most_items + 50 - kept) as u64);
    let service = batch.items[0]["service"].as_str().unwrap();
    assert!(service.len() <= limits.most_text && service.ends_with(CUT), "{}", service.len());
    assert_eq!(batch.left.cut, kept as u64);
    let bytes: usize = batch.items.iter().map(|item| item.to_string().len()).sum();
    assert!(bytes <= limits.most_bytes, "{bytes}");
}

#[test]
fn a_log_body_of_four_mebibytes_is_cut_to_its_most() {
    let limits = Limits::default();
    let body = V::Owned("b".repeat(4 * 1024 * 1024));
    let log = crate::logs::L { body: Some(body), ..record(17) };
    let request = request_pb("logs", &service("shop"), vec![log.pb()]);
    let batch = logs(&request, Encoding::Protobuf, &limits, 13).unwrap();
    let said = batch.items[0]["body"].as_str().unwrap();
    assert!(said.len() <= limits.most_long && said.ends_with(CUT));
    assert_eq!(batch.left.cut, 1);
}

#[test]
fn attributes_past_the_most_long_are_cut_and_still_well_formed() {
    let limits = Limits { most_long: 200, ..Limits::default() };
    let attrs: Attrs = (0..100)
        .map(|_| ("k", V::Str("vvvvvvvvvv")))
        .enumerate()
        .map(|(nth, (_, value))| (key(nth), value))
        .collect();
    let body =
        request_pb("metrics", &service("shop"), vec![counter(vec![P { attrs, ..point(PV::Int(1)) }]).pb()]);
    let batch = metrics(&body, Encoding::Protobuf, &limits).unwrap();
    let written = batch.items[0]["attrs"].as_str().unwrap();
    assert!(written.len() < 300, "{written}");
    assert!(serde_json::from_str::<serde_json::Value>(written).is_ok(), "{written}");
    assert_eq!(batch.left.cut, 1);
}

fn key(nth: usize) -> &'static str {
    Box::leak(format!("key{nth:03}").into_boxed_str())
}

#[test]
fn a_json_value_or_point_that_says_two_kinds_at_once_is_refused_whole() {
    let mut span = root(1).json();
    span["attributes"] = json!([{ "key": "a", "value": { "stringValue": "x", "intValue": "1" } }]);
    let body = request_json("traces", &service("shop"), vec![span]);
    assert!(spans(&body, Encoding::Json, &Limits::default()).unwrap_err().0.contains("more than one kind"));
    let metric = json!({ "name": "n", "gauge": { "dataPoints": [{ "asInt": "1", "asDouble": 1.0 }] } });
    let body = request_json("metrics", &service("shop"), vec![metric]);
    assert!(metrics(&body, Encoding::Json, &Limits::default()).unwrap_err().0.contains("both"));
    let metric = json!({ "name": "n", "gauge": { "dataPoints": [] }, "sum": { "dataPoints": [] } });
    let body = request_json("metrics", &service("shop"), vec![metric]);
    assert!(
        metrics(&body, Encoding::Json, &Limits::default())
            .unwrap_err()
            .0
            .contains("more than one kind of data")
    );
}
