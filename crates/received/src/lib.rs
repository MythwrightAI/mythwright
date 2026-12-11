//! What the factory makes of OpenTelemetry it receives (OTLP over HTTP):
//! a request's spans, metric points and log records, in protobuf or in
//! JSON, made into items, each a JSON object ready to be said in an event,
//! with a count of what was left out and why. Card O1 of the design
//! `docs/design/otel.md` (card 951); the routes that receive (O2) and the
//! rows (O3) are built on it, and are not here.
//!
//! The field numbers and the JSON rules are those of a pinned release of
//! the OpenTelemetry protocol's `.proto` files and its specification,
//! kept unchanged under `proto/` (`proto/PINNED.txt`, Apache-2.0): what is
//! here is written against those, by hand, with no protobuf library.
//!
//! **What comes from outside is untrusted**, and a panic or a stack
//! overflow, or a request made into more than memory holds, would take the
//! daemon down for every project. So both decoders hold to these rules:
//!
//! - an `AnyValue` nests at most [`DEEPEST`] deep; past that it is written
//!   as `"…"` and counted (`deep`);
//! - every length is checked against the bytes left, and a varint is at
//!   most ten bytes (`wire.rs`);
//! - a field the decoder does not read is passed over by its wire type
//!   (varint, 64-bit, length, 32-bit), packed or not; a group (wire types
//!   3 and 4) and the wire types 6 and 7 are malformed; in JSON a key it
//!   does not know is ignored;
//! - invalid UTF-8 in a protobuf string is replaced by U+FFFD (spec);
//! - a malformed body is refused whole, with a sentence ([`Refused`]), and
//!   nothing panics;
//! - every text an item carries is cut to a most length, and a request
//!   makes at most so many items ([`Limits`]); what would have been kept
//!   past that is counted (`over`), for the receiver to report as refused.
//!
//! What each item holds, its `id`, and what is left out on purpose are
//! said where it is made (`items.rs`).

pub mod archived;
mod captured;
mod items;
mod json;
mod model;
mod proto;
pub mod redact;
pub mod setting;
mod value;
pub mod way;
mod wire;

pub use items::{MOST_ATTRIBUTES, keys_of, kind_of, severity_name, severity_of_text, status_of};
pub use redact::Redaction;
pub use value::{CUT, DEEPEST, double, hex};

use serde_json::Value;

/// How a request is encoded, by its `Content-Type` (spec).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    /// `application/x-protobuf`
    Protobuf,
    /// `application/json`
    Json,
}

/// How much one request may make, given by whoever receives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// The most items it is made into; what would have been kept past that is counted as `over`.
    pub most_items: usize,
    /// The most bytes of a short text an item carries (a name, a service, a key or a string in `attrs`).
    pub most_text: usize,
    /// The most bytes of a long one: a span's `error`, a log's `body`, a point's `attrs` as written.
    pub most_long: usize,
    /// The most bytes of items a request makes, each as written (O2): a small body copies its resource's and scope's
    /// texts into every item, so what it may make is held in what is written, not in what was sent.
    pub most_bytes: usize,
}

impl Default for Limits {
    /// At most 5,000 items a request, and at most 4 MiB of them as written, each at most some 25 KiB of text, so
    /// that each fits well inside the 64 KiB an event of them carries (O2).
    fn default() -> Self {
        Limits { most_items: 5_000, most_text: 1_024, most_long: 8_192, most_bytes: MOST_WRITTEN }
    }
}

/// What was left out of a request, or changed to fit, each by why.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Left {
    /// Left out on purpose: a span that has a parent and is neither a server's, a consumer's nor failed; a log record
    /// below the level asked for.
    pub not_kept: u64,
    /// A span whose ids are not as the spec has them: a trace id not 16 bytes or all zeroes, a span id not 8 bytes or
    /// all zeroes, a parent neither empty nor 8 bytes.
    pub bad_ids: u64,
    /// A point of an exponential histogram or a summary, or of a sum or histogram whose temporality is unspecified.
    pub unsupported: u64,
    /// A point flagged as having no recorded value, or a number point with no value.
    pub no_value: u64,
    /// A log record with no severity number and no text read as one.
    pub no_severity: u64,
    /// What would have been kept past `most_items`, or past `most_bytes` (the first item over it ends the request).
    pub over: u64,
    /// Items kept with a value past [`DEEPEST`], written as `"…"`, counting each resource and scope that had one too.
    pub deep: u64,
    /// Items kept with a text cut to its most length.
    pub cut: u64,
}

impl Left {
    /// What the server chose to leave out, and never reports to the sender as refused: a child span, a record below
    /// the level, a point flagged as having no value, a record with no severity.
    pub fn dropped(&self) -> u64 {
        self.not_kept + self.no_value + self.no_severity
    }

    /// What could not be taken, and is reported to the sender as rejected (`partial_success`, spec): bad ids, what is
    /// not supported, and what was past the request's limits.
    pub fn rejected(&self) -> u64 {
        self.bad_ids + self.unsupported + self.over
    }

    /// The sentence a partial success says of what was rejected: each kind with its count.
    pub fn rejected_said(&self) -> String {
        let kinds = [
            (self.bad_ids, "with ids not as the spec has them"),
            (self.unsupported, "of a kind not kept here (exponential histograms, summaries, no temporality)"),
            (self.over, "past what one request may write, 4 MiB of items: send them in smaller requests"),
        ];
        let said: Vec<String> = kinds
            .iter()
            .filter(|(count, _)| *count > 0)
            .map(|(count, why)| format!("{count} {why}"))
            .collect();
        format!("Not taken: {}.", said.join("; "))
    }
}

/// What a request was made into.
#[derive(Debug, Clone, PartialEq)]
pub struct Batch {
    pub items: Vec<Value>,
    pub left: Left,
}

/// Why a request was refused whole: a sentence for whoever sent it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused(pub String);

impl Refused {
    pub(crate) fn malformed(why: impl Into<String>) -> Self {
        Refused(format!(
            "The request is not OTLP as the pinned release has it, and nothing of it was kept: {}.",
            why.into()
        ))
    }
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The spans of an `ExportTraceServiceRequest`: those with no parent, a server's or a consumer's, and those that
/// failed.
pub fn spans(body: &[u8], encoding: Encoding, limits: &Limits) -> Result<Batch, Refused> {
    made(body, encoding, model::Signal::Traces, (limits, 0), &mut Redaction::none(), false)
        .map(|(batch, _)| batch)
}

/// The points of an `ExportMetricsServiceRequest`: of gauges, sums and histograms (without their buckets).
pub fn metrics(body: &[u8], encoding: Encoding, limits: &Limits) -> Result<Batch, Refused> {
    made(body, encoding, model::Signal::Metrics, (limits, 0), &mut Redaction::none(), false)
        .map(|(batch, _)| batch)
}

/// The records of an `ExportLogsServiceRequest` at `level` or above, a severity number (`WARN` is 13).
pub fn logs(body: &[u8], encoding: Encoding, limits: &Limits, level: i64) -> Result<Batch, Refused> {
    made(body, encoding, model::Signal::Logs, (limits, level), &mut Redaction::none(), false)
        .map(|(batch, _)| batch)
}

/// What a request of `signal` is made into once `redaction` has redacted everything of it a decoder reads, before any
/// item is made of it (O8): what a project's route receives. Logs are kept at `level` or above; what was redacted is
/// counted in `redaction.counts`.
pub fn redacted(
    body: &[u8],
    encoding: Encoding,
    signal: way::Signal,
    (limits, level): (&Limits, i64),
    redaction: &mut Redaction,
) -> Result<Batch, Refused> {
    made(body, encoding, model_of(signal), (limits, level), redaction, false).map(|(batch, _)| batch)
}

/// As [`redacted`], and the request as it is captured (O6, `captured`): what was decoded and redacted, written again
/// as OTLP's JSON request, one line; none where nothing was read of it.
pub fn redacted_captured(
    body: &[u8],
    encoding: Encoding,
    signal: way::Signal,
    (limits, level): (&Limits, i64),
    redaction: &mut Redaction,
) -> Result<(Batch, Option<Vec<u8>>), Refused> {
    made(body, encoding, model_of(signal), (limits, level), redaction, true)
}

fn model_of(signal: way::Signal) -> model::Signal {
    match signal {
        way::Signal::Spans => model::Signal::Traces,
        way::Signal::Metrics => model::Signal::Metrics,
        way::Signal::Logs => model::Signal::Logs,
    }
}

/// The severity number a log record is kept at or above where nothing else is said: `WARN`.
pub const WARN: i64 = 13;

/// The most bytes of items one request may make, as written (O2).
pub const MOST_WRITTEN: usize = 4 * 1024 * 1024;

fn made(
    body: &[u8],
    encoding: Encoding,
    signal: model::Signal,
    (limits, level): (&Limits, i64),
    redaction: &mut Redaction,
    capture: bool,
) -> Result<(Batch, Option<Vec<u8>>), Refused> {
    let mut builder = items::Builder::new(limits, level);
    let line = match capture {
        false => {
            read(body, encoding, signal, &mut redact::Redacting { redaction, inner: &mut builder })?;
            None
        }
        true => {
            let mut capturing = captured::Capturing::new(signal, &mut builder);
            read(body, encoding, signal, &mut redact::Redacting { redaction, inner: &mut capturing })?;
            (capturing.things > 0).then(|| {
                let mut line = serde_json::to_vec(&capturing.request()).unwrap_or_default();
                line.push(b'\n');
                line
            })
        }
    };
    Ok((Batch { items: builder.items, left: builder.left }, line))
}

fn read(
    body: &[u8],
    encoding: Encoding,
    signal: model::Signal,
    sink: &mut dyn model::Sink,
) -> Result<(), Refused> {
    match encoding {
        Encoding::Protobuf => proto::read(body, signal, sink),
        Encoding::Json => json::read(body, signal, sink),
    }
}
