//! OpenTelemetry received over HTTP (card 951, O2): each signal in each encoding said as events of its project in one
//! write; what was rejected answered as a partial success; every refusal a `Status`, in order (the key, then the
//! project, then the body); gzip taken and a bomb stopped; the rate's two buckets; who is told, and that a page is not
//! handed any of it; the project's setting.

use std::io::Write;
use std::sync::Arc;

use flate2::Compression;
use flate2::write::GzEncoder;
use kernel::ManualClock;
use reqwest::header::{CONTENT_ENCODING, CONTENT_TYPE, RETRY_AFTER};
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::kept::key;
use crate::{Rig, soon};

const JSON: &str = "application/json";
const PB: &str = "application/x-protobuf";

/// What a request was answered: how, its `Content-Type`, its `Retry-After`, and its body.
struct Answer {
    status: StatusCode,
    kind: String,
    retry: Option<u64>,
    body: Vec<u8>,
}

impl Answer {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.body)
            .unwrap_or_else(|_| panic!("JSON: {}", String::from_utf8_lossy(&self.body)))
    }

    /// The message of a `Status` in JSON.
    fn message(&self) -> String {
        self.json()["message"].as_str().unwrap_or_default().to_string()
    }
}

/// Sends `body` to `/api/otlp/<path>` with `token`, as `kind`, with `encoding` where one is said.
async fn sent(
    rig: &Rig,
    token: Option<&str>,
    path: &str,
    kind: &str,
    encoding: Option<&str>,
    body: Vec<u8>,
) -> Answer {
    let mut asked =
        crate::client().post(format!("{}/api/otlp/{path}", rig.url)).header(CONTENT_TYPE, kind).body(body);
    if let Some(token) = token {
        asked = asked.bearer_auth(token);
    }
    if let Some(encoding) = encoding {
        asked = asked.header(CONTENT_ENCODING, encoding);
    }
    let answer = asked.send().await.unwrap();
    let status = answer.status();
    let header = |name| answer.headers().get(name).and_then(|value| value.to_str().ok()).map(str::to_string);
    let (kind, retry) =
        (header(CONTENT_TYPE).unwrap_or_default(), header(RETRY_AFTER).and_then(|at| at.parse().ok()));
    Answer { status, kind, retry, body: answer.bytes().await.unwrap().to_vec() }
}

fn hex(byte: u8, count: usize) -> String {
    format!("{byte:02x}").repeat(count)
}

fn resource() -> Value {
    json!({ "attributes": [{ "key": "service.name", "value": { "stringValue": "shop" } }] })
}

/// A server's span, its ids made of `nth`.
fn span(nth: u8) -> Value {
    json!({
        "traceId": hex(nth, 16), "spanId": hex(nth, 8), "name": format!("GET /items/{nth}"), "kind": 2,
        "startTimeUnixNano": "1700000000000000000", "endTimeUnixNano": "1700000000250000000",
    })
}

fn spans(all: Vec<Value>) -> Vec<u8> {
    let request = json!({ "resourceSpans": [{ "resource": resource(), "scopeSpans": [{ "scope": { "name": "web" }, "spans": all }] }] });
    serde_json::to_vec(&request).unwrap()
}

fn metrics() -> Vec<u8> {
    let point = json!({ "timeUnixNano": "1700000000000000000", "asInt": "3" });
    let metric = json!({ "name": "queue.depth", "unit": "1", "gauge": { "dataPoints": [point] } });
    let request = json!({ "resourceMetrics": [{ "resource": resource(), "scopeMetrics": [{ "scope": { "name": "q" }, "metrics": [metric] }] }] });
    serde_json::to_vec(&request).unwrap()
}

/// Logs at the severities given (13 is WARN, 9 INFO).
fn logs(severities: &[u64]) -> Vec<u8> {
    let records: Vec<Value> = severities
        .iter()
        .map(|severity| json!({ "timeUnixNano": "1700000000000000000", "severityNumber": severity, "body": { "stringValue": "disk almost full" } }))
        .collect();
    let request = json!({ "resourceLogs": [{ "resource": resource(), "scopeLogs": [{ "scope": { "name": "app" }, "logRecords": records }] }] });
    serde_json::to_vec(&request).unwrap()
}

fn varint(out: &mut Vec<u8>, mut value: u64) {
    while value >= 0x80 {
        out.push((value as u8) | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

fn field(out: &mut Vec<u8>, number: u64, bytes: &[u8]) {
    varint(out, number << 3 | 2);
    varint(out, bytes.len() as u64);
    out.extend_from_slice(bytes);
}

/// One server's span in protobuf (`trace.proto`: trace_id 1, span_id 2, name 5, kind 6, the times 7 and 8), in an
/// `ExportTraceServiceRequest` (resource_spans 1, scope_spans 2, spans 2).
fn span_pb(nth: u8) -> Vec<u8> {
    let mut span = Vec::new();
    field(&mut span, 1, &[nth; 16]);
    field(&mut span, 2, &[nth; 8]);
    field(&mut span, 5, format!("GET /items/{nth}").as_bytes());
    span.extend_from_slice(&[6 << 3, 2]);
    span.push(7 << 3 | 1);
    span.extend_from_slice(&1_700_000_000_000_000_000u64.to_le_bytes());
    span.push(8 << 3 | 1);
    span.extend_from_slice(&1_700_000_000_250_000_000u64.to_le_bytes());
    let (mut scope, mut group, mut request) = (Vec::new(), Vec::new(), Vec::new());
    field(&mut scope, 2, &span);
    field(&mut group, 2, &scope);
    field(&mut request, 1, &group);
    request
}

fn gzipped(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(bytes).unwrap();
    encoder.finish().unwrap()
}

/// A rig with the project `shop`, and a key that says each of its signals and nothing else.
async fn shop(rig: Rig) -> (Rig, String) {
    rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
    let scopes = ["emit:otel.spans.shop", "emit:otel.metrics.shop", "emit:otel.logs.shop"];
    let token = key(&rig, &rig.token, &scopes).await;
    (rig, token)
}

/// The events said on `topic`, oldest first.
async fn said(rig: &Rig, topic: &str) -> Vec<Value> {
    let query = journal::EventQuery { topics: topic.into(), limit: 1_000, ..Default::default() };
    rig.said(query).await.into_iter().map(|event| event.data).collect()
}

#[tokio::test]
async fn each_signal_in_each_encoding_is_said_as_events_of_its_project_and_answered_empty() {
    let (rig, token) = shop(Rig::new().await).await;
    let taken = sent(&rig, Some(&token), "shop/v1/traces", JSON, None, spans(vec![span(1), span(2)])).await;
    assert_eq!((taken.status, taken.kind.as_str(), taken.json()), (StatusCode::OK, JSON, json!({})));
    let taken = sent(&rig, Some(&token), "shop/v1/traces", PB, None, span_pb(3)).await;
    assert_eq!(
        (taken.status, taken.kind.as_str(), taken.body.len()),
        (StatusCode::OK, PB, 0),
        "the empty response"
    );
    let taken =
        sent(&rig, Some(&token), "shop/v1/traces", JSON, Some("gzip"), gzipped(&spans(vec![span(4)]))).await;
    assert_eq!(taken.status, StatusCode::OK, "{}", taken.message());
    let taken = sent(&rig, Some(&token), "shop/v1/traces", PB, Some("identity"), span_pb(5)).await;
    assert_eq!(taken.status, StatusCode::OK);

    let events = said(&rig, "otel.spans.shop").await;
    let names: Vec<&str> = events
        .iter()
        .flat_map(|event| event["items"].as_array().unwrap())
        .filter_map(|item| item["name"].as_str())
        .collect();
    assert_eq!(names, vec!["GET /items/1", "GET /items/2", "GET /items/3", "GET /items/4", "GET /items/5"]);
    assert_eq!(
        (&events[0]["project"], &events[0]["part"], &events[0]["of"]),
        (&json!("shop"), &json!(1), &json!(1))
    );
    assert_eq!(events[0]["left"]["over"], 0, "the first part says what was left out");

    let taken = sent(&rig, Some(&token), "shop/v1/metrics", JSON, None, metrics()).await;
    assert_eq!(taken.status, StatusCode::OK, "{}", taken.message());
    assert_eq!(said(&rig, "otel.metrics.shop").await[0]["items"][0]["name"], "queue.depth");
    // A log below the project's level (warn unless said) is left out, and is not reported as rejected.
    let taken = sent(&rig, Some(&token), "shop/v1/logs", JSON, None, logs(&[13, 9])).await;
    assert_eq!((taken.status, taken.json()), (StatusCode::OK, json!({})));
    let logged = said(&rig, "otel.logs.shop").await;
    assert_eq!(logged[0]["items"].as_array().unwrap().len(), 1);
    assert_eq!(logged[0]["left"]["not_kept"], 1);
}

#[tokio::test]
async fn a_request_with_no_items_is_answered_and_says_no_event() {
    let (rig, token) = shop(Rig::new().await).await;
    let taken = sent(&rig, Some(&token), "shop/v1/traces", JSON, None, b"{}".to_vec()).await;
    assert_eq!((taken.status, taken.json()), (StatusCode::OK, json!({})));
    let taken = sent(&rig, Some(&token), "shop/v1/logs", PB, None, Vec::new()).await;
    assert_eq!(taken.status, StatusCode::OK);
    let taken = sent(&rig, Some(&token), "shop/v1/metrics", JSON, None, metrics()).await;
    assert_eq!(taken.status, StatusCode::OK, "a request after them is said");
    assert!(said(&rig, "otel.spans.shop").await.is_empty() && said(&rig, "otel.logs.shop").await.is_empty());
}

#[tokio::test]
async fn what_could_not_be_taken_is_answered_as_a_partial_success_in_the_requests_encoding() {
    let (rig, token) = shop(Rig::new().await).await;
    let bad = json!({ "traceId": hex(0, 16), "spanId": hex(1, 8), "name": "zeroes", "kind": 2 });
    let taken = sent(&rig, Some(&token), "shop/v1/traces", JSON, None, spans(vec![span(1), bad])).await;
    assert_eq!(taken.status, StatusCode::OK);
    let partial = &taken.json()["partialSuccess"];
    assert_eq!(partial["rejectedSpans"], "1", "{partial}");
    assert!(partial["errorMessage"].as_str().unwrap().contains("ids not as the spec has them"), "{partial}");
    assert_eq!(said(&rig, "otel.spans.shop").await[0]["left"]["bad_ids"], 1);
}

/// A request refused: its key, path, `Content-Type`, `Content-Encoding` and body; how it is answered, and words of
/// its message.
type Refusal<'a> = (Option<&'a str>, &'a str, &'a str, Option<&'a str>, Vec<u8>, StatusCode, &'a str);

#[tokio::test]
async fn a_refusal_is_a_status_and_the_key_is_asked_before_the_project_and_the_project_before_the_body() {
    let (rig, token) = shop(Rig::new().await).await;
    let elsewhere = key(&rig, &rig.token, &["emit:otel.spans.nowhere"]).await;
    let body = || spans(vec![span(1)]);
    let cases: Vec<Refusal> = vec![
        (None, "shop/v1/traces", JSON, None, body(), StatusCode::UNAUTHORIZED, ""),
        (Some("not-a-key"), "nowhere/v1/traces", JSON, None, body(), StatusCode::UNAUTHORIZED, ""),
        (Some(&token), "shop/v1/spans", JSON, None, body(), StatusCode::NOT_FOUND, "/v1/traces"),
        // Not let say another project's signals, whether or not it is there: 403, not 404.
        (Some(&token), "nowhere/v1/traces", JSON, None, body(), StatusCode::FORBIDDEN, ""),
        (Some(&elsewhere), "shop/v1/traces", JSON, None, body(), StatusCode::FORBIDDEN, ""),
        (
            Some(&elsewhere),
            "nowhere/v1/traces",
            "text/plain",
            None,
            body(),
            StatusCode::NOT_FOUND,
            "no project",
        ),
        (
            Some(&token),
            "shop/v1/traces",
            "text/plain",
            None,
            body(),
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "application/json",
        ),
        (
            Some(&token),
            "shop/v1/traces",
            JSON,
            Some("br"),
            body(),
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "gzip",
        ),
        (
            Some(&token),
            "shop/v1/traces",
            JSON,
            None,
            b"{\"resourceSpans\": 7".to_vec(),
            StatusCode::BAD_REQUEST,
            "",
        ),
        (
            Some(&token),
            "shop/v1/traces",
            JSON,
            None,
            vec![b' '; 4 * 1024 * 1024 + 1],
            StatusCode::PAYLOAD_TOO_LARGE,
            "4 MiB",
        ),
    ];
    for (token, path, kind, encoding, body, status, words) in cases {
        let refused = sent(&rig, token, path, kind, encoding, body).await;
        assert_eq!(refused.status, status, "{path} {kind}: {}", String::from_utf8_lossy(&refused.body));
        assert_eq!(refused.kind, JSON);
        let message = refused.message();
        assert!(!message.is_empty() && message.contains(words), "{path}: {message}");
    }
    // In protobuf where the request was: a `Status` holding its message, field 2.
    let refused = sent(&rig, None, "shop/v1/traces", PB, None, span_pb(1)).await;
    assert_eq!((refused.status, refused.kind.as_str()), (StatusCode::UNAUTHORIZED, PB));
    assert_eq!(refused.body[0], 0x12);
    assert!(
        said(&rig, "otel.spans.shop").await.is_empty() && said(&rig, "otel.spans.nowhere").await.is_empty()
    );
}

#[tokio::test]
async fn a_gzip_bomb_is_stopped_at_four_mebibytes_and_a_stream_cut_short_is_refused() {
    let (rig, token) = shop(Rig::new().await).await;
    let bomb = gzipped(&vec![b' '; 64 * 1024 * 1024]);
    assert!(bomb.len() < 256 * 1024);
    let refused = sent(&rig, Some(&token), "shop/v1/traces", JSON, Some("gzip"), bomb).await;
    assert_eq!(refused.status, StatusCode::PAYLOAD_TOO_LARGE, "{}", refused.message());
    assert!(refused.message().contains("4 MiB"), "{}", refused.message());

    let whole = gzipped(&spans(vec![span(1)]));
    let refused =
        sent(&rig, Some(&token), "shop/v1/traces", JSON, Some("gzip"), whole[..whole.len() / 2].to_vec())
            .await;
    assert_eq!(refused.status, StatusCode::BAD_REQUEST, "{}", refused.message());
    assert!(refused.message().contains("gzip"), "{}", refused.message());
    let refused = sent(&rig, Some(&token), "shop/v1/traces", JSON, Some("gzip"), spans(vec![span(1)])).await;
    assert_eq!(refused.status, StatusCode::BAD_REQUEST, "a body that says gzip and is not");

    // What was refused gave back what it held of the bucket: a valid one is taken after them.
    let taken = sent(&rig, Some(&token), "shop/v1/traces", JSON, Some("gzip"), whole).await;
    assert_eq!(taken.status, StatusCode::OK, "{}", taken.message());
    assert_eq!(said(&rig, "otel.spans.shop").await.len(), 1);
}

/// A rig on a clock that moves only when told.
async fn still() -> (Rig, String, ManualClock) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::with("api-otlp", move |config, _| config.clock = Some(Arc::new(moved))).await;
    let (rig, token) = shop(Rig::owned(rig).await).await;
    (rig, token, clock)
}

#[tokio::test]
async fn bytes_received_are_charged_before_decoding_and_a_spent_bucket_is_answered_429_until_it_fills() {
    let (rig, token, clock) = still().await;
    // Two bodies of the most a request may be take the 8 MiB the bucket holds, read or not.
    let blank = || vec![b' '; 4 * 1024 * 1024];
    for _ in 0..2 {
        let refused = sent(&rig, Some(&token), "shop/v1/traces", JSON, None, blank()).await;
        assert_eq!(refused.status, StatusCode::BAD_REQUEST, "{}", refused.message());
    }
    let held = sent(&rig, Some(&token), "shop/v1/traces", JSON, None, spans(vec![span(1)])).await;
    assert_eq!(held.status, StatusCode::TOO_MANY_REQUESTS, "{}", held.message());
    let retry = held.retry.expect("a Retry-After");
    assert!((1..=2).contains(&retry), "a few KiB at 8 MiB a minute: {retry}");
    assert!(held.message().contains("help otlp"), "{}", held.message());
    // Each signal has buckets of its own.
    assert_eq!(
        sent(&rig, Some(&token), "shop/v1/metrics", JSON, None, metrics()).await.status,
        StatusCode::OK
    );
    clock.advance(std::time::Duration::from_secs(retry));
    let taken = sent(&rig, Some(&token), "shop/v1/traces", JSON, None, spans(vec![span(1)])).await;
    assert_eq!(taken.status, StatusCode::OK, "{}", taken.message());
}

#[tokio::test]
async fn a_signal_says_at_most_its_events_a_minute_and_is_answered_429_by_them_until_one_comes_back() {
    let (rig, token, clock) = still().await;
    let (status, set) = rig
        .call(Method::PUT, "/api/otlp/shop", Some(&rig.token), Some(json!({ "events_per_minute": 2 })))
        .await;
    assert_eq!(status, StatusCode::OK, "{set}");
    for nth in 1..=2 {
        let taken = sent(&rig, Some(&token), "shop/v1/traces", JSON, None, spans(vec![span(nth)])).await;
        assert_eq!(taken.status, StatusCode::OK, "{}", taken.message());
    }
    let held = sent(&rig, Some(&token), "shop/v1/traces", JSON, None, spans(vec![span(3)])).await;
    assert_eq!(held.status, StatusCode::TOO_MANY_REQUESTS, "{}", held.message());
    assert!(held.message().contains("2 events a minute"), "{}", held.message());
    let retry = held.retry.expect("a Retry-After");
    assert!((30..=31).contains(&retry), "one event at two a minute: {retry}");
    assert_eq!(said(&rig, "otel.spans.shop").await.len(), 2, "none said for the one held back");
    clock.advance(std::time::Duration::from_secs(retry));
    let taken = sent(&rig, Some(&token), "shop/v1/traces", JSON, None, spans(vec![span(3)])).await;
    assert_eq!(taken.status, StatusCode::OK, "{}", taken.message());
}

#[tokio::test]
async fn requests_sent_at_once_hold_back_what_they_may_write_and_give_back_what_they_did_not() {
    let (rig, token, _clock) = still().await;
    let sending = (0..8u8)
        .map(|nth| sent(&rig, Some(&token), "shop/v1/traces", JSON, None, spans(vec![span(nth + 1)])));
    let answers = futures_util::future::join_all(sending).await;
    let taken = answers.iter().filter(|answer| answer.status == StatusCode::OK).count();
    for answer in &answers {
        assert!(
            matches!(answer.status, StatusCode::OK | StatusCode::TOO_MANY_REQUESTS),
            "{}",
            answer.message()
        );
    }
    assert!(taken >= 1);
    let events = said(&rig, "otel.spans.shop").await;
    assert_eq!(events.len(), taken, "one event for each taken, none for each refused");
    // What is left in the written bucket is what it held less what was written: nothing held back is kept.
    let wrote: usize = events.iter().map(|event| serde_json::to_string(event).unwrap().len()).sum();
    let level = {
        let buckets = rig.node().app.otlp.lock().unwrap();
        buckets.get(&("shop".to_string(), "spans")).expect("its bucket").written.level
    };
    assert_eq!(level, (4 * 1024 * 1024 - wrote) as f64);
}

#[tokio::test]
async fn telemetry_is_told_to_whoever_reads_records_and_blueprints_and_handed_to_no_page() {
    let (rig, token) = shop(Rig::new().await).await;
    rig.board("shop").await;

    let open = |topics: &str| {
        let address = format!("{}/api/events{topics}", rig.url);
        crate::client().get(address).bearer_auth(&rig.token).send()
    };
    let mut page = open("").await.unwrap();
    let mut named = open("?topics=otel.**,board.item.created").await.unwrap();
    rig.send("/api/board/shop/items", json!({ "title": "Opened" })).await;
    crate::askedonly::topics_until(&mut page, "board.item.created").await;
    crate::askedonly::topics_until(&mut named, "board.item.created").await;
    let taken = sent(&rig, Some(&token), "shop/v1/traces", JSON, None, spans(vec![span(1)])).await;
    assert_eq!(taken.status, StatusCode::OK);
    rig.send("/api/board/shop/items", json!({ "title": "After" })).await;
    let to_page = crate::askedonly::topics_until(&mut page, "board.item.created").await;
    let to_named = crate::askedonly::topics_until(&mut named, "board.item.created").await;
    assert!(!to_page.iter().any(|topic| topic.starts_with("otel.")), "{to_page:?}");
    assert!(to_named.iter().any(|topic| topic == "otel.spans.shop"), "{to_named:?}");

    // Who may hear it: records and blueprints both, and neither alone.
    let event = soon("the span's event", rig.event("otel.spans.shop", |_| true)).await;
    let app = &rig.node().app;
    for (scopes, hears) in [
        (&["records:read", "blueprints:read"][..], true),
        (&["records:read"][..], false),
        (&["blueprints:read"][..], false),
    ] {
        let who = app.studio.identity.authenticate(&key(&rig, &rig.token, scopes).await).await.unwrap();
        assert_eq!(app.may_hear(&who, &event), hears, "{scopes:?}");
    }
}

#[tokio::test]
async fn one_said_through_emit_on_an_otel_topic_is_held_as_one_received_and_is_not_decoded() {
    let (rig, _) = shop(Rig::new().await).await;
    let (status, _) = rig
        .call(Method::POST, "/api/emit/otel.spans.shop", Some(&rig.token), Some(json!({ "anything": 1 })))
        .await;
    assert_eq!(status, StatusCode::OK);
    let event = soon("the emitted event", rig.event("otel.spans.shop", |_| true)).await;
    assert_eq!(event.data, json!({ "anything": 1 }), "as it was said: not split or made into items");
    let app = &rig.node().app;
    let reads =
        app.studio.identity.authenticate(&key(&rig, &rig.token, &["blueprints:read"]).await).await.unwrap();
    assert!(!app.may_hear(&reads, &event), "records:read is taken as one received is");
    let both = key(&rig, &rig.token, &["records:read", "blueprints:read"]).await;
    assert!(app.may_hear(&app.studio.identity.authenticate(&both).await.unwrap(), &event));
}

#[tokio::test]
async fn a_requests_events_are_kept_in_one_write_of_the_journal_that_keeps_the_projects_events() {
    let (rig, token) = shop(Rig::new().await).await;
    // 2,500 spans: more than one event can carry.
    let all: Vec<Value> = (0..2_500u32)
        .map(|nth| {
            let id = format!("{:016x}", u64::from(nth) + 1);
            json!({ "traceId": format!("{id}{id}"), "spanId": id, "name": "GET /", "kind": 2 })
        })
        .collect();
    let taken = sent(&rig, Some(&token), "shop/v1/traces", JSON, None, spans(all)).await;
    assert_eq!(taken.status, StatusCode::OK, "{}", taken.message());
    let app = &rig.node().app;
    let journal = app.journal.rows_of("shop").unwrap_or_else(|| app.journal.clone());
    let query = journal::EventQuery { topics: "otel.spans.shop".into(), limit: 100, ..Default::default() };
    let events = journal.read(query).await.unwrap();
    // Split by bytes before by count: each event at most 1,000 items and 64 KiB, numbered, each saying how many.
    let of = events.len();
    assert!(of > 3, "{of}");
    let mut items = 0;
    for (at, event) in events.iter().enumerate() {
        let size = serde_json::to_string(&event.data).unwrap().len();
        let count = event.data["items"].as_array().unwrap().len();
        assert!(count <= 1_000 && size <= 64 * 1024, "part {at}: {count} items, {size} bytes");
        assert_eq!(
            (event.data["part"].as_u64(), event.data["of"].as_u64()),
            (Some(at as u64 + 1), Some(of as u64))
        );
        items += count;
    }
    assert_eq!(items, 2_500, "every span said");
    // One write: nothing else came between them in the journal that keeps them.
    let seqs: Vec<u64> = events.iter().map(|event| event.seq).collect();
    assert_eq!(seqs, (seqs[0]..seqs[0] + of as u64).collect::<Vec<_>>(), "{seqs:?}");
}

#[tokio::test]
async fn a_projects_setting_is_read_by_its_readers_set_by_its_writers_and_said() {
    let (rig, token) = shop(Rig::new().await).await;
    let setting = rig.read("/api/otlp/shop").await;
    // And what is redacted unless said (card 1122): every pattern on, every key kept, none hashed.
    let redaction = json!({
        "patterns": { "bearer": true, "headers": true, "private_keys": true, "cards": true, "emails": true },
        "allowed": null, "hashed": [],
    });
    // And nothing captured unless said (card 1120): off, a week, 64 MiB a day.
    let capture = json!({ "on": false, "days": 7, "bytes_per_day": 64 * 1024 * 1024 });
    let defaults = json!({
        "written_per_minute": 262_144, "received_per_minute": 8_388_608, "events_per_minute": 60, "level": null,
        "redaction": redaction, "capture": capture, "tables_per_signal": 5,
    });
    assert_eq!(setting["setting"], defaults, "{setting}");
    // The project says no level of its own unless said (card 1206): its logs tables do, and with none, WARN.
    assert_eq!(setting["floor"], "WARN", "{setting}");
    let (status, _) =
        rig.call(Method::PUT, "/api/otlp/shop", Some(&token), Some(json!({ "level": "info" }))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "the sender's key may not change what it is held to");
    let (status, refused) = rig
        .call(Method::PUT, "/api/otlp/shop", Some(&rig.token), Some(json!({ "written_per_minute": 10 })))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let (status, refused) =
        rig.call(Method::PUT, "/api/otlp/shop", Some(&rig.token), Some(json!({ "level": "loud" }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let (status, refused) = rig
        .call(Method::PUT, "/api/otlp/shop", Some(&rig.token), Some(json!({ "events_per_minute": 0 })))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let (status, set) = rig
        .call(
            Method::PUT,
            "/api/otlp/shop",
            Some(&rig.token),
            Some(json!({ "level": "info", "written_per_minute": 1_048_576 })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{set}");
    assert_eq!(rig.read("/api/otlp/shop").await["setting"]["level"], "INFO");
    let told = soon("otlp.set", rig.event("otlp.set", |_| true)).await;
    assert_eq!(
        (told.data["was"]["level"].as_str(), told.data["setting"]["written_per_minute"].as_u64()),
        (None, Some(1_048_576))
    );
    assert_eq!(rig.read("/api/otlp/shop").await["floor"], "INFO");
    // An INFO log is kept from now.
    let taken = sent(&rig, Some(&token), "shop/v1/logs", JSON, None, logs(&[9])).await;
    assert_eq!(taken.status, StatusCode::OK);
    assert_eq!(said(&rig, "otel.logs.shop").await[0]["items"].as_array().unwrap().len(), 1);
    let (status, _) = rig.call(Method::GET, "/api/otlp/nowhere", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
