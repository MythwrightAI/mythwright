//! Captured exports (card 1120, O6): a request as it is captured is what was decoded and redacted, written again as
//! OTLP's JSON request on one line, which read again makes the same items and leaves out the same; and the files they
//! are kept in: a member a request, read in a window by the time each came, a day's limit, trimmed by whole days,
//! a member cut short read to there, and a project's taken away whole.

use received::archived::{Captures, Kept, day_of, start_of};
use received::redact::{Redaction, Rules};
use received::way::Signal;
use received::{Encoding, Limits};
use serde_json::{Value, json};

use crate::logs::{L, record};
use crate::metrics::{M, P, PV, counter, gauge, point};
use crate::pb::{Under, V, request_json, request_pb, service};
use crate::spans::{S, root};

const DAY: i64 = 86_400_000;
/// Noon on the 7th of December 2026, UTC.
const NOON: i64 = 1_796_644_800_000;

/// `body` captured as `signal` with `redaction`, the capture read again with nothing redacted, and both batches.
fn again(body: &[u8], encoding: Encoding, signal: Signal, redaction: &mut Redaction) -> Value {
    let limits = Limits::default();
    let (batch, line) =
        received::redacted_captured(body, encoding, signal, (&limits, 1), redaction).expect("read");
    let line = line.expect("captured");
    assert_eq!(line.last(), Some(&b'\n'), "one line");
    assert!(!line[..line.len() - 1].contains(&b'\n'), "one line");
    let read = received::redacted(&line, Encoding::Json, signal, (&limits, 1), &mut Redaction::none())
        .expect("the capture reads as OTLP's JSON");
    assert_eq!(read.items, batch.items, "the same items");
    assert_eq!(read.left, batch.left, "the same left out");
    serde_json::from_slice(&line).unwrap()
}

fn under() -> Under {
    let mut under = service("shop");
    under.resource.push(("deep", V::List(vec![("list", V::Array(vec![V::Int(-7), V::Double(f64::NAN)]))])));
    under.resource.push(("raw", V::Bytes(vec![0, 1, 2, 250])));
    under.scope_attrs.push(("on", V::Bool(true)));
    under
}

#[test]
fn spans_captured_read_again_to_the_same_items_in_either_encoding() {
    let mut child = root(2);
    child.parent = vec![1; 8];
    let mut failed = root(3);
    failed.status = Some(("STATUS_CODE_ERROR", "boom"));
    failed.exception = Some("disk full");
    let mut bad = root(4);
    bad.trace = vec![1, 2, 3];
    let all: Vec<S> = vec![root(1), child, failed, bad];
    for (body, encoding) in [
        (request_pb("traces", &under(), all.iter().map(S::pb).collect()), Encoding::Protobuf),
        (request_json("traces", &under(), all.iter().map(S::json).collect()), Encoding::Json),
    ] {
        let captured = again(&body, encoding, Signal::Spans, &mut Redaction::none());
        // Every span read is captured, those left out of the rows among them, so that a row is made of any of them later.
        let spans = &captured["resourceSpans"][0]["scopeSpans"][0]["spans"];
        assert_eq!(spans.as_array().map(Vec::len), Some(4), "{captured}");
    }
}

#[test]
fn points_of_each_kind_captured_read_again_to_the_same_items() {
    let mut histogram: M = counter(vec![point(PV::Hist(4, Some(2.5))), point(PV::Hist(0, None))]);
    (histogram.kind, histogram.name) = ("histogram", "latency");
    let mut exponential: M = counter(vec![point(PV::None)]);
    exponential.kind = "exponential_histogram";
    let mut flagged: P = point(PV::Double(f64::INFINITY));
    flagged.flags = 1;
    let all: Vec<M> = vec![
        counter(vec![point(PV::Int(-3)), point(PV::Double(0.5))]),
        gauge(vec![flagged, point(PV::None)]),
        histogram,
        exponential,
    ];
    for (body, encoding) in [
        (request_pb("metrics", &under(), all.iter().map(M::pb).collect()), Encoding::Protobuf),
        (request_json("metrics", &under(), all.iter().map(M::json).collect()), Encoding::Json),
    ] {
        again(&body, encoding, Signal::Metrics, &mut Redaction::none());
    }
}

#[test]
fn records_captured_read_again_to_the_same_items_below_the_level_too() {
    let mut nested: L = record(17);
    nested.body = Some(V::List(vec![("user", V::Str("ada")), ("tries", V::Int(3))]));
    let mut bare: L = record(5);
    bare.body = None;
    let all = vec![record(13), nested, bare, record(0)];
    for (body, encoding) in [
        (request_pb("logs", &under(), all.iter().map(L::pb).collect()), Encoding::Protobuf),
        (request_json("logs", &under(), all.iter().map(L::json).collect()), Encoding::Json),
    ] {
        let captured = again(&body, encoding, Signal::Logs, &mut Redaction::none());
        let records = &captured["resourceLogs"][0]["scopeLogs"][0]["logRecords"];
        assert_eq!(records.as_array().map(Vec::len), Some(4), "{captured}");
    }
}

#[test]
fn what_is_captured_is_what_was_redacted_and_nothing_a_decoder_passes_over() {
    let mut span = root(1);
    span.name = "pay with 4111 1111 1111 1111";
    span.attrs.push(("customer", V::Str("ada@example.com")));
    span.attrs.push(("token", V::Owned("sk_live_PLANTED_51Hx9Q".into())));
    let body = request_json("traces", &service("shop"), vec![span.json()]);
    // A field no decoder reads (a link's attributes) is never captured.
    let mut sent: Value = serde_json::from_slice(&body).unwrap();
    sent["resourceSpans"][0]["scopeSpans"][0]["spans"][0]["links"] = json!([{ "traceId": "aa".repeat(16), "spanId": "bb".repeat(8), "attributes": [{ "key": "secret", "value": { "stringValue": "link-PLANTED" } }] }]);
    let body = serde_json::to_vec(&sent).unwrap();
    let mut redaction = Redaction::new(Rules::default(), vec!["sk_live_PLANTED_51Hx9Q".into()], &[]);
    let captured = again(&body, Encoding::Json, Signal::Spans, &mut redaction).to_string();
    for planted in ["4111", "ada@example.com", "PLANTED"] {
        assert!(!captured.contains(planted), "{planted} in {captured}");
    }
    for mark in ["‹card›", "‹email›", "‹secret›"] {
        assert!(captured.contains(mark), "{mark} in {captured}");
    }
}

#[test]
fn a_request_with_nothing_read_is_not_captured() {
    let (_, line) = received::redacted_captured(
        br#"{"resourceSpans":[]}"#,
        Encoding::Json,
        Signal::Spans,
        (&Limits::default(), 1),
        &mut Redaction::none(),
    )
    .unwrap();
    assert_eq!(line, None);
}

#[test]
fn days_are_named_and_read_as_utc_calendar_days() {
    let cases = [
        (0, "1970-01-01"),
        (NOON, "2026-12-07"),
        (NOON + 12 * DAY, "2026-12-19"),
        (951_782_400_000, "2000-02-29"),
    ];
    for (ms, day) in cases {
        assert_eq!(day_of(ms), day, "{ms}");
        assert_eq!(start_of(day), Some(ms - ms.rem_euclid(DAY)), "{day}");
    }
    for wrong in ["2026-13-01", "2026-02-30", "2026-1-01", "today", ""] {
        assert_eq!(start_of(wrong), None, "{wrong}");
    }
}

fn place(name: &str) -> std::path::PathBuf {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("captured-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// Every request of `signal` the window holds, each with when.
fn window(captures: &Captures, signal: Signal, (from, to): (i64, i64)) -> Vec<(i64, String)> {
    let mut all = Vec::new();
    captures
        .read("shop", signal, (from, to), |at, line| {
            all.push((at, String::from_utf8(line).unwrap()));
            true
        })
        .unwrap();
    all
}

#[test]
fn each_request_is_a_member_of_its_days_file_read_by_when_it_came() {
    let dir = place("window");
    let captures = Captures::under(&dir);
    for (nth, at) in [NOON, NOON + 1_000, NOON + DAY].into_iter().enumerate() {
        let kept = captures.keep("shop", Signal::Spans, at, format!("{{\"n\":{nth}}}\n").as_bytes(), 1 << 20);
        assert!(matches!(kept, Ok(Kept::Written(_))), "{kept:?}");
    }
    captures.keep("shop", Signal::Logs, NOON, b"{\"log\":1}\n", 1 << 20).unwrap();
    let file = dir.join("archive/otlp/shop/2026-12-07.spans.jsonl.gz");
    assert!(file.is_file());
    assert_eq!(
        window(&captures, Signal::Spans, (0, i64::MAX)),
        vec![
            (NOON, "{\"n\":0}\n".into()),
            (NOON + 1_000, "{\"n\":1}\n".into()),
            (NOON + DAY, "{\"n\":2}\n".into())
        ]
    );
    assert_eq!(window(&captures, Signal::Spans, (NOON + 1_000, NOON + DAY)).len(), 1);
    assert_eq!(window(&captures, Signal::Logs, (0, i64::MAX)).len(), 1);
    let held = captures.held("shop", NOON + DAY).unwrap();
    assert_eq!((held.files, held.from), (3, Some(NOON)));
    assert!(held.today > 0 && held.today < held.bytes, "{held:?}");

    // A member cut short by a stop ends the file's reading there; what came before it is read.
    let whole = std::fs::read(&file).unwrap();
    std::fs::write(&file, &whole[..whole.len() - 5]).unwrap();
    let mut read = Vec::new();
    let reading = captures.read("shop", Signal::Spans, (NOON, NOON + DAY), |at, _| {
        read.push(at);
        true
    });
    assert_eq!((read, reading.unwrap().cut), (vec![NOON], 1));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn past_its_bytes_a_day_a_request_is_not_kept_until_the_next_day() {
    let dir = place("full");
    let captures = Captures::under(&dir);
    // Text that does not compress, so that the bytes kept are about the bytes sent.
    let mut seed = 7u64;
    let line: Vec<u8> = (0..4_000)
        .map(|_| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            b"0123456789abcdef"[(seed >> 60) as usize]
        })
        .collect();
    let first = captures.keep("shop", Signal::Metrics, NOON, &line, 1_000).unwrap();
    assert_eq!(first, Kept::Full, "one member is past 1,000 bytes");
    let Kept::Written(bytes) = captures.keep("shop", Signal::Metrics, NOON, &line, 10_000).unwrap() else {
        panic!("kept under 10,000 bytes")
    };
    assert_eq!(
        captures.keep("shop", Signal::Spans, NOON, &line, bytes + 10).unwrap(),
        Kept::Full,
        "the day's are spent"
    );
    assert!(matches!(
        captures.keep("shop", Signal::Spans, NOON + DAY, &line, bytes + 10).unwrap(),
        Kept::Written(_)
    ));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_days_files_go_once_every_request_of_it_is_older_than_the_days_kept_and_a_project_goes_whole() {
    let dir = place("trim");
    let captures = Captures::under(&dir);
    for day in 0..4 {
        captures.keep("shop", Signal::Spans, NOON - day * DAY, b"{}\n", 1 << 20).unwrap();
    }
    captures.keep("depot", Signal::Spans, NOON - 3 * DAY, b"{}\n", 1 << 20).unwrap();
    // At noon on the 7th, keeping 2 days: the 4th's requests are all older than two days, the 5th's not all.
    let trimmed = captures.trim("shop", 2, NOON).unwrap();
    assert_eq!(trimmed.files, 1);
    assert_eq!(captures.held("shop", NOON).unwrap().from, Some(NOON - 2 * DAY));
    assert_eq!(captures.held("depot", NOON).unwrap().files, 1, "another project's are its own");
    // A project's id that is not one plain name names no folder.
    assert_eq!(captures.held("../depot", NOON).unwrap().files, 0);
    captures.forget("shop").unwrap();
    assert!(!dir.join("archive/otlp/shop").exists());
    assert_eq!(captures.held("depot", NOON).unwrap().files, 1);
    let _ = std::fs::remove_dir_all(&dir);
}
