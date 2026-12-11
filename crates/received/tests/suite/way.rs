//! The way in (O2): topics and scopes, a request's items split into events, the answers, gzip inflated no further
//! than a request may be, and the two buckets.

use std::io::Write;

use flate2::Compression;
use flate2::write::GzEncoder;
use received::Left;
use received::way::{self, Held, Inflated, Rates, Said, Signal, Wait};
use serde_json::{Value, json};

#[test]
fn each_signal_is_said_on_a_topic_of_its_project_and_a_key_for_them_says_nothing_else() {
    let cases = [("traces", "otel.spans.shop"), ("metrics", "otel.metrics.shop"), ("logs", "otel.logs.shop")];
    for (path, topic) in cases {
        let signal = Signal::of_path(path).expect(path);
        assert_eq!(way::topic(signal, "shop"), topic, "{path}");
        assert!(way::of_family(topic), "{topic}");
    }
    assert_eq!(Signal::of_path("spans"), None, "the path says traces, as the spec has it");
    assert_eq!(
        way::scopes("shop"),
        vec!["emit:otel.spans.shop", "emit:otel.metrics.shop", "emit:otel.logs.shop"]
    );
    for topic in ["otelx.spans.shop", "device.sample", "shop.otel"] {
        assert!(!way::of_family(topic), "{topic}");
    }
}

fn item(nth: usize, size: usize) -> Value {
    json!({ "id": format!("i{nth}"), "text": "x".repeat(size) })
}

#[test]
fn a_requests_items_are_split_into_events_by_count_and_by_bytes_in_order() {
    let mut left = Left { not_kept: 2, ..Left::default() };
    let events = way::split("shop", (0..2_500).map(|nth| item(nth, 1)).collect(), 1_000, &mut left);
    let counts: Vec<usize> = events.iter().map(|event| event["items"].as_array().unwrap().len()).collect();
    assert_eq!(counts, vec![1_000, 1_000, 500]);
    for (at, event) in events.iter().enumerate() {
        assert_eq!(
            (event["project"].as_str(), event["part"].as_u64(), event["of"].as_u64()),
            (Some("shop"), Some(at as u64 + 1), Some(3))
        );
    }
    assert_eq!(events[0]["left"]["not_kept"], 2, "the first part says what was left out");
    assert!(events[1].get("left").is_none() && events[2].get("left").is_none());
    assert_eq!(events[2]["items"][499]["id"], "i2499", "in the request's order");

    // By bytes: items of some 20 KiB go three to an event, each event under 64 KiB as written.
    let mut left = Left::default();
    let events = way::split("shop", (0..7).map(|nth| item(nth, 20_000)).collect(), 1_000, &mut left);
    assert_eq!(events.len(), 3);
    for event in &events {
        assert!(
            serde_json::to_string(event).unwrap().len() <= way::EVENT_BYTES,
            "an event is at most 64 KiB"
        );
    }
    assert_eq!(left.over, 0);
}

#[test]
fn an_item_alone_over_an_event_is_counted_over_and_never_said_and_no_items_say_no_event() {
    let mut left = Left::default();
    let events = way::split("shop", vec![item(0, 10), item(1, 70_000), item(2, 10)], 1_000, &mut left);
    assert_eq!(left.over, 1);
    assert_eq!(events.len(), 1);
    let ids: Vec<&str> =
        events[0]["items"].as_array().unwrap().iter().map(|one| one["id"].as_str().unwrap()).collect();
    assert_eq!(ids, vec!["i0", "i2"]);
    assert_eq!(events[0]["left"]["over"], 1, "what the first part says counts it");

    assert!(way::split("shop", Vec::new(), 1_000, &mut Left::default()).is_empty());
}

#[test]
fn what_was_dropped_is_not_reported_and_what_was_rejected_is_in_both_encodings() {
    let quiet = Left { not_kept: 3, no_value: 1, no_severity: 1, ..Left::default() };
    assert_eq!(quiet.dropped(), 5);
    assert_eq!(way::answer(Signal::Spans, Said::Protobuf, &quiet), Vec::<u8>::new(), "the empty response");
    assert_eq!(way::answer(Signal::Spans, Said::Json, &quiet), b"{}".to_vec());

    let refused = Left { bad_ids: 2, over: 3, ..Left::default() };
    assert_eq!(refused.rejected(), 5);
    let said: Value = serde_json::from_slice(&way::answer(Signal::Logs, Said::Json, &refused)).unwrap();
    assert_eq!(said["partialSuccess"]["rejectedLogRecords"], "5", "an int64 is a decimal string");
    let message = said["partialSuccess"]["errorMessage"].as_str().unwrap();
    assert!(
        message.contains("2 with ids") && message.contains("3 past what one request may write"),
        "{message}"
    );
    let points: Value = serde_json::from_slice(&way::answer(Signal::Metrics, Said::Json, &refused)).unwrap();
    assert_eq!(points["partialSuccess"]["rejectedDataPoints"], "5");
    let spans: Value = serde_json::from_slice(&way::answer(Signal::Spans, Said::Json, &refused)).unwrap();
    assert_eq!(spans["partialSuccess"]["rejectedSpans"], "5");

    // Protobuf: field 1 (partial_success), holding field 1 (the count) and field 2 (the message), lengths as varints.
    let pb = way::answer(Signal::Spans, Said::Protobuf, &refused);
    let text = refused.rejected_said();
    let mut inner = vec![0x08, 5, 0x12];
    varint(&mut inner, text.len());
    inner.extend_from_slice(text.as_bytes());
    let mut whole = vec![0x0a];
    varint(&mut whole, inner.len());
    whole.extend_from_slice(&inner);
    assert_eq!(pb, whole);
}

#[test]
fn a_refusal_is_a_status_holding_its_message_in_the_requests_encoding() {
    assert_eq!(way::status(Said::Protobuf, "no"), vec![0x12, 2, b'n', b'o']);
    let said: Value = serde_json::from_slice(&way::status(Said::Json, "no")).unwrap();
    assert_eq!(said, json!({ "message": "no" }));
    assert_eq!(Said::Protobuf.content_type(), "application/x-protobuf");
    assert_eq!(Said::Json.content_type(), "application/json");
}

fn varint(out: &mut Vec<u8>, mut value: usize) {
    while value >= 0x80 {
        out.push((value as u8) | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

fn gzipped(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(bytes).unwrap();
    encoder.finish().unwrap()
}

#[test]
fn a_gzip_body_is_inflated_whole_and_a_bomb_is_stopped_where_it_passes_the_most() {
    let body = br#"{"resourceSpans":[]}"#;
    assert_eq!(way::inflate(&gzipped(body), 4 * 1024 * 1024), Ok(body.to_vec()));
    assert_eq!(way::inflate(&gzipped(&[]), 16), Ok(Vec::new()));

    // A bomb: 64 MiB of nothing in some 64 KiB, held to 4 MiB; and a body exactly at the most is let through.
    let bomb = gzipped(&vec![0u8; 64 * 1024 * 1024]);
    assert!(bomb.len() < 128 * 1024, "{}", bomb.len());
    assert_eq!(way::inflate(&bomb, 4 * 1024 * 1024), Err(Inflated::TooLarge));
    assert_eq!(way::inflate(&gzipped(&[7; 1000]), 1000), Ok(vec![7; 1000]));
    assert_eq!(way::inflate(&gzipped(&[7; 1001]), 1000), Err(Inflated::TooLarge));
}

#[test]
fn a_gzip_body_that_ends_early_or_is_not_gzip_is_malformed() {
    let whole = gzipped(&[1u8; 10_000]);
    for cut in [whole.len() / 2, whole.len() - 4, 5] {
        assert!(matches!(way::inflate(&whole[..cut], 1 << 20), Err(Inflated::Malformed(_))), "cut at {cut}");
    }
    assert!(matches!(way::inflate(b"{\"resourceSpans\":[]}", 1 << 20), Err(Inflated::Malformed(_))));
}

const MIB: u64 = 1024 * 1024;

#[test]
fn the_defaults_hold_one_whole_request_written_and_two_received() {
    let rates = Rates::default();
    assert_eq!(rates.written, (256 * 1024, 4 * MIB));
    assert_eq!(rates.received, (8 * MIB, 8 * MIB));
    assert_eq!(rates.events, (60, 60), "one event a second, holding a minute's");
}

#[test]
fn a_signal_says_at_most_its_events_a_minute_however_small_each_is() {
    let rates = Rates::default();
    let mut held = Held::full(&rates, 0);
    // A request of one small item is one event: the bytes let sixty in at once, and the events hold the next back.
    for _ in 0..60 {
        held.admit(&rates, 100, 4 * MIB, 0).unwrap();
        held.settle(4 * MIB, (600, 1));
    }
    assert!(held.events_spent());
    let Err(Wait(wait)) = held.admit(&rates, 100, 4 * MIB, 0) else { panic!("let in past its events") };
    assert!((1_000..=1_001).contains(&wait), "one event comes back in a second at sixty a minute: {wait}");
    held.admit(&rates, 100, 4 * MIB, wait).unwrap();
    // One request that says many is let in while any are left, and is counted whole: the bucket is in debt.
    held.settle(4 * MIB, (600, 61));
    let Err(Wait(owed)) = held.admit(&rates, 100, 4 * MIB, wait) else { panic!("let in in debt") };
    assert!((60_999..=61_001).contains(&owed), "a minute and a second to pay back: {owed}");
}

#[test]
fn a_request_reserves_the_most_it_may_write_and_is_given_back_what_it_did_not() {
    let rates = Rates::default();
    let mut held = Held::full(&rates, 0);
    held.admit(&rates, 1_000, 4 * MIB, 0).unwrap();
    assert_eq!(held.written.level, 0.0, "4 MiB held back as it is let in");
    assert_eq!(held.received.level, (8 * MIB - 1_000) as f64);
    // Another at the same moment waits: what is held back is not there to write.
    let Err(Wait(wait)) = held.admit(&rates, 1_000, 4 * MIB, 0) else { panic!("let in past the bucket") };
    assert!(wait >= 1, "{wait}");
    held.settle(4 * MIB, (10_000, 0));
    assert_eq!(held.written.level, (4 * MIB - 10_000) as f64, "what it did not write is given back");
    held.admit(&rates, 1_000, 4 * MIB, 0).unwrap();
}

#[test]
fn a_request_that_wrote_its_whole_most_holds_its_signal_back_for_some_sixteen_minutes() {
    let rates = Rates::default();
    let mut held = Held::full(&rates, 0);
    held.admit(&rates, 1_000, 4 * MIB, 0).unwrap();
    held.settle(4 * MIB, (4 * MIB, 0));
    let Err(Wait(wait)) = held.admit(&rates, 1_000, 4 * MIB, 0) else {
        panic!("let in with nothing written")
    };
    assert!(wait <= 1_000, "a byte comes back within a second at 256 KiB a minute: {wait}");
    // What came back in a second lets one more in, and once it has written its whole 4 MiB the bucket is in debt.
    held.admit(&rates, 1_000, 4 * MIB, 1_000).unwrap();
    held.settle(4 * MIB, (4 * MIB, 0));
    let Err(Wait(wait)) = held.admit(&rates, 1_000, 4 * MIB, 1_000) else { panic!("let in in debt") };
    let minutes = wait as f64 / 60_000.0;
    assert!((15.0..=16.1).contains(&minutes), "{minutes}");
    held.admit(&rates, 1_000, 4 * MIB, 1_000 + wait).unwrap();
}

#[test]
fn many_requests_at_once_write_no_more_than_the_bucket_held_and_one_request() {
    let rates = Rates::default();
    let mut held = Held::full(&rates, 0);
    let mut let_in = 0;
    for _ in 0..16 {
        if held.admit(&rates, 1_000, 4 * MIB, 0).is_ok() {
            let_in += 1;
        }
    }
    assert_eq!(let_in, 1, "the reserve is taken in the same step as the bucket is read");
    // At a rate that holds four requests, four are let in at once and the fifth waits.
    let roomy = Rates { written: (MIB, 16 * MIB), received: (64 * MIB, 64 * MIB), ..Rates::default() };
    let mut held = Held::full(&roomy, 0);
    let let_in = (0..16).filter(|_| held.admit(&roomy, 1_000, 4 * MIB, 0).is_ok()).count();
    assert_eq!(let_in, 4);
    for _ in 0..4 {
        held.settle(4 * MIB, (4 * MIB, 0));
    }
    assert_eq!(held.written.level, 0.0, "what they wrote is what the bucket held");
}

#[test]
fn bytes_received_are_charged_before_decoding_and_refuse_once_spent() {
    let rates = Rates { received: (MIB, 2 * MIB), written: (4 * MIB, 64 * MIB), ..Rates::default() };
    let mut held = Held::full(&rates, 0);
    held.admit(&rates, 2 * MIB, 0, 0).unwrap();
    held.settle(0, (0, 0));
    let Err(Wait(wait)) = held.admit(&rates, MIB, 0, 0) else { panic!("let in with nothing received left") };
    assert!((59_000..=61_000).contains(&wait), "a MiB at a MiB a minute: {wait}");
    held.admit(&rates, MIB, 0, wait).unwrap();
}

#[test]
fn a_bucket_fills_with_time_to_what_it_holds_and_never_back_in_time() {
    let mut bucket = way::Bucket { level: -100.0, at: 60_000 };
    bucket.fill((600, 1_000), 120_000);
    assert_eq!(bucket.level, 500.0);
    bucket.fill((600, 1_000), 60_000);
    assert_eq!((bucket.level, bucket.at), (500.0, 120_000), "a clock that went back fills nothing");
    bucket.fill((600, 1_000), 600_000);
    assert_eq!(bucket.level, 1_000.0, "never past what it holds");
    assert_eq!(bucket.until(400, 600), 0);
    assert_eq!(way::Bucket { level: 0.0, at: 0 }.until(600, 600), 60_000);
}
