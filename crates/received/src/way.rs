//! The way in, as plain values (card 951, O2; `docs/design/otel.md` §1 to §4): which topic a signal of a project is
//! said on and what a key needs to say it; a request's items split into events; what the sender is answered, in
//! protobuf or in JSON; a body sent with gzip, inflated no further than a request may be; and the two buckets a
//! project's signal is held to, one charged in bytes received and one in bytes written. All of it is a function of
//! what it is handed, with tables of cases; the routes that use it are `api`'s.

use std::io::Read;

use serde_json::{Map, Value, json};

use crate::Left;

/// The three signals, as their paths (`/v1/traces`, …) and their topics name them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signal {
    Spans,
    Metrics,
    Logs,
}

impl Signal {
    /// The signal a request's path ends in: `traces`, `metrics` or `logs` (spec).
    pub fn of_path(path: &str) -> Option<Signal> {
        match path {
            "traces" => Some(Signal::Spans),
            "metrics" => Some(Signal::Metrics),
            "logs" => Some(Signal::Logs),
            _ => None,
        }
    }

    /// Its word in a topic: `spans`, `metrics`, `logs`.
    pub fn word(self) -> &'static str {
        match self {
            Signal::Spans => "spans",
            Signal::Metrics => "metrics",
            Signal::Logs => "logs",
        }
    }

    /// What `partial_success` counts of it, in JSON (spec: `rejectedSpans`, `rejectedDataPoints`, `rejectedLogRecords`).
    fn rejected_key(self) -> &'static str {
        match self {
            Signal::Spans => "rejectedSpans",
            Signal::Metrics => "rejectedDataPoints",
            Signal::Logs => "rejectedLogRecords",
        }
    }

    pub const ALL: [Signal; 3] = [Signal::Spans, Signal::Metrics, Signal::Logs];
}

/// The family every topic of what is received is said under, which only a follower who names it is handed.
pub const FAMILY: &str = "otel";

/// The topic `signal` of `project` is said on, the project last: `otel.spans.shop`.
pub fn topic(signal: Signal, project: &str) -> String {
    format!("{FAMILY}.{}.{project}", signal.word())
}

/// What a key holds to say every signal of `project`, and nothing else: `emit:otel.spans.shop` and its two siblings.
pub fn scopes(project: &str) -> Vec<String> {
    Signal::ALL.iter().map(|signal| format!("emit:{}", topic(*signal, project))).collect()
}

/// Whether `topic` is of the family, however it goes on.
pub fn of_family(topic: &str) -> bool {
    topic.split('.').next() == Some(FAMILY)
}

/// The most bytes one event carries as written: under the 256 KiB an event said from outside may, and small, so that
/// the journal's newest 50,000 events are at most some 3 GiB.
pub const EVENT_BYTES: usize = 64 * 1024;

/// A request's items split into the data of its events, in order: each at most `most_items` items (the route
/// gives `typed::contract::MOST_ITEMS`, one window of a write, so that O3 writes an event as one) and
/// [`EVENT_BYTES`] bytes as written, each saying its project, its part and how many parts there are, the first also
/// `left`. An item that alone is over the bytes is counted in `over` and never said. No items, no events.
pub fn split(project: &str, items: Vec<Value>, most_items: usize, left: &mut Left) -> Vec<Value> {
    let most_items = most_items.max(1);
    let room = EVENT_BYTES - 512;
    let mut parts: Vec<Vec<Value>> = Vec::new();
    let mut part: Vec<Value> = Vec::new();
    let mut bytes = 0;
    for item in items {
        let size = serde_json::to_string(&item).map_or(0, |text| text.len()) + 1;
        if size > room {
            left.over += 1;
            continue;
        }
        if part.len() == most_items || bytes + size > room {
            parts.push(std::mem::take(&mut part));
            bytes = 0;
        }
        bytes += size;
        part.push(item);
    }
    if !part.is_empty() {
        parts.push(part);
    }
    let of = parts.len();
    parts
        .into_iter()
        .enumerate()
        .map(|(at, items)| {
            let mut data = json!({ "project": project, "items": items, "part": at + 1, "of": of });
            if at == 0 {
                data["left"] = left_said(left);
            }
            data
        })
        .collect()
}

/// What was left out, by why, as an event says it.
fn left_said(left: &Left) -> Value {
    json!({
        "not_kept": left.not_kept, "bad_ids": left.bad_ids, "unsupported": left.unsupported,
        "no_value": left.no_value, "no_severity": left.no_severity, "over": left.over,
        "deep": left.deep, "cut": left.cut,
    })
}

/// How a request was sent, and so how it is answered (spec: the answer has the request's `Content-Type`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Said {
    Protobuf,
    Json,
}

impl Said {
    /// What its answer's `Content-Type` is.
    pub fn content_type(self) -> &'static str {
        match self {
            Said::Protobuf => "application/x-protobuf",
            Said::Json => "application/json",
        }
    }
}

fn varint(out: &mut Vec<u8>, mut value: u64) {
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        if value == 0 {
            out.push(byte);
            return;
        }
        out.push(byte | 0x80);
    }
}

fn length_field(out: &mut Vec<u8>, field: u64, bytes: &[u8]) {
    varint(out, field << 3 | 2);
    varint(out, bytes.len() as u64);
    out.extend_from_slice(bytes);
}

/// The answer to a request taken: the empty `Export…ServiceResponse` where nothing was rejected, else one whose
/// `partial_success` (field 1) says how many were rejected (field 1) and why (field 2) (`collector/*/v1/*.proto`).
pub fn answer(signal: Signal, said: Said, left: &Left) -> Vec<u8> {
    let rejected = left.rejected();
    match said {
        Said::Protobuf if rejected == 0 => Vec::new(),
        Said::Protobuf => {
            let mut partial = Vec::new();
            varint(&mut partial, 1 << 3);
            varint(&mut partial, rejected);
            length_field(&mut partial, 2, left.rejected_said().as_bytes());
            let mut out = Vec::new();
            length_field(&mut out, 1, &partial);
            out
        }
        Said::Json if rejected == 0 => b"{}".to_vec(),
        Said::Json => {
            let mut partial = Map::new();
            // An int64 is written as a decimal string in OTLP's JSON (spec).
            partial.insert(signal.rejected_key().into(), json!(rejected.to_string()));
            partial.insert("errorMessage".into(), json!(left.rejected_said()));
            serde_json::to_vec(&json!({ "partialSuccess": partial })).unwrap_or_default()
        }
    }
}

/// A refusal's body: a `Status` holding only its `message` (field 2; spec: every 4xx and 5xx), in protobuf where the
/// request was, in JSON otherwise.
pub fn status(said: Said, message: &str) -> Vec<u8> {
    match said {
        Said::Protobuf => {
            let mut out = Vec::new();
            length_field(&mut out, 2, message.as_bytes());
            out
        }
        Said::Json => serde_json::to_vec(&json!({ "message": message })).unwrap_or_default(),
    }
}

/// Why a gzip body was not inflated.
#[derive(Debug, PartialEq, Eq)]
pub enum Inflated {
    /// It inflates past `most` bytes: answered 413, and nothing past the most was ever held.
    TooLarge,
    /// It is not gzip, or it ends before its end.
    Malformed(String),
}

/// A body sent with `Content-Encoding: gzip`, inflated a piece at a time and never past `most` bytes: a small body
/// that would inflate to more is stopped where it passes, so a bomb costs `most` bytes and no more.
pub fn inflate(body: &[u8], most: usize) -> Result<Vec<u8>, Inflated> {
    let mut out = Vec::new();
    let mut reading = flate2::read::GzDecoder::new(body).take(most as u64 + 1);
    match reading.read_to_end(&mut out) {
        Ok(_) if out.len() > most => Err(Inflated::TooLarge),
        Ok(_) => Ok(out),
        Err(err) => Err(Inflated::Malformed(err.to_string())),
    }
}

/// A bucket that fills at `rate` a minute up to `holds` (bytes, or events), from which a request takes. It may go below
/// nothing, in debt, and a request is let in only while it is not empty or in debt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bucket {
    /// What it holds now; below nought is debt.
    pub level: f64,
    /// When it was last filled, in milliseconds.
    pub at: i64,
}

impl Bucket {
    /// A bucket full at `now`.
    pub fn full(holds: u64, now: i64) -> Bucket {
        Bucket { level: holds as f64, at: now }
    }

    /// Filled for the time since it last was, at `rate` a minute, up to `holds`.
    pub fn fill(&mut self, (rate, holds): (u64, u64), now: i64) {
        let minutes = (now - self.at).max(0) as f64 / 60_000.0;
        self.level = (self.level + minutes * rate as f64).min(holds as f64);
        self.at = now.max(self.at);
    }

    /// Whether it lets a request in: more than nothing in it.
    pub fn open(&self) -> bool {
        self.level > 0.0
    }

    /// The milliseconds until it holds `bytes`, at `rate` a minute, from where it is: what `Retry-After` is made of.
    pub fn until(&self, bytes: u64, rate: u64) -> i64 {
        let short = bytes as f64 - self.level;
        if short <= 0.0 || rate == 0 {
            return 0;
        }
        (short / rate as f64 * 60_000.0).ceil() as i64
    }
}

/// What a project's signal is held to: each bucket's rate a minute and what it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rates {
    /// Bytes received, before anything is decoded: what parsing costs.
    pub received: (u64, u64),
    /// Bytes written: what the journal keeps.
    pub written: (u64, u64),
    /// Events said: each is a round of the project's pipelines that hear it, and a run kept, whatever its size, so
    /// that what the bytes alone leave unbounded (a request of one small item is one event) is bounded too.
    pub events: (u64, u64),
}

impl Default for Rates {
    /// 8 MiB received a minute, holding two full requests; 256 KiB written a minute, holding one request's 4 MiB;
    /// 60 events a minute, holding a minute's: one a second, the rate the runs kept are reckoned at.
    fn default() -> Rates {
        Rates {
            received: (8 * MIB, 8 * MIB),
            written: (256 * 1024, crate::MOST_WRITTEN as u64),
            events: Rates::events(EVENTS_PER_MINUTE),
        }
    }
}

/// The events a signal may say a minute unless its project says otherwise.
pub const EVENTS_PER_MINUTE: u64 = 60;

impl Rates {
    /// The events bucket at `rate` a minute: it holds a minute's.
    pub fn events(rate: u64) -> (u64, u64) {
        (rate, rate)
    }
}

const MIB: u64 = 1024 * 1024;

/// One project's signal's three buckets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    pub received: Bucket,
    pub written: Bucket,
    pub events: Bucket,
}

/// Why a request was not let in: the milliseconds until it would be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wait(pub i64);

impl Held {
    pub fn full(rates: &Rates, now: i64) -> Held {
        Held {
            received: Bucket::full(rates.received.1, now),
            written: Bucket::full(rates.written.1, now),
            events: Bucket::full(rates.events.1, now),
        }
    }

    /// Lets a request of `body` bytes in, or says how long until it would be: every bucket filled to `now` and open,
    /// then the body taken from the one and `reserve` (a request's most, `MOST_WRITTEN`) from the other, in one step,
    /// so that requests in flight at once can write no more than what the bucket held and one request. Its events are
    /// counted once they are said ([`Held::settle`]): a request is let in while any are left, so those in flight at
    /// once say no more than the bucket held and what they each said, which the written bucket bounds.
    pub fn admit(&mut self, rates: &Rates, body: u64, reserve: u64, now: i64) -> Result<(), Wait> {
        self.received.fill(rates.received, now);
        self.written.fill(rates.written, now);
        self.events.fill(rates.events, now);
        if !self.received.open() || !self.written.open() || !self.events.open() {
            let received = self.received.until(body.min(rates.received.1).max(1), rates.received.0);
            let written = self.written.until(1, rates.written.0);
            let events = self.events.until(1, rates.events.0);
            return Err(Wait(received.max(written).max(events).max(1)));
        }
        self.received.level -= body as f64;
        self.written.level -= reserve as f64;
        Ok(())
    }

    /// Settles a request let in: the `reserve` it took from the written bucket given back, and what it `wrote` taken
    /// (nothing, where it wrote nothing), and the `events` it said counted.
    pub fn settle(&mut self, reserve: u64, (wrote, events): (u64, u64)) {
        self.written.level += reserve as f64 - wrote as f64;
        self.events.level -= events as f64;
    }

    /// Whether what holds a request back is its events: the bucket of those empty, whatever the bytes'.
    pub fn events_spent(&self) -> bool {
        !self.events.open()
    }
}
