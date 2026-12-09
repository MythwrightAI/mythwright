//! What either decoder reads a request into, one thing at a time: the
//! resource and the scope a group of spans, points or records was sent
//! under, and each span, point and record. A decoder hands each to a
//! [`Sink`] as it reads it and keeps none of them, so what a request costs
//! in memory is what it is made into, which the sink bounds, and not what
//! it says.
//!
//! Each field is named as `*.proto` names it, with its field number beside
//! it; what OTLP's JSON calls it is its name in lowerCamelCase (spec).

use crate::Refused;
use crate::value::Attrs;

/// `Resource` (`resource.proto`): `attributes` = 1. A resource sent twice in one message is merged, as protobuf merges
/// a message field: its attributes are added to those before (spec).
#[derive(Debug, Default, Clone)]
pub struct Resource {
    pub attrs: Attrs,
}

/// `InstrumentationScope` (`common.proto`): `name` = 1, `version` = 2, `attributes` = 3.
#[derive(Debug, Default, Clone)]
pub struct Scope {
    pub name: String,
    pub version: String,
    pub attrs: Attrs,
}

/// `Span` (`trace.proto`).
#[derive(Debug, Default, Clone)]
pub struct Span {
    /// `trace_id` = 1, `span_id` = 2, `parent_span_id` = 4: bytes (hex in JSON).
    pub trace: Vec<u8>,
    pub span: Vec<u8>,
    pub parent: Vec<u8>,
    /// `name` = 5.
    pub name: String,
    /// `kind` = 6, a `SpanKind`.
    pub kind: i64,
    /// `start_time_unix_nano` = 7, `end_time_unix_nano` = 8.
    pub start: u64,
    pub end: u64,
    /// `attributes` = 9.
    pub attrs: Attrs,
    /// `status` = 15: `message` = 2, `code` = 3 (a `StatusCode`).
    pub status_code: i64,
    pub status_message: String,
    /// The `exception.message` attribute of the first of `events` = 11 called `exception`.
    pub exception: Option<String>,
}

/// What a `Metric` (`metrics.proto`) is, beside its points: `name` = 1, `unit` = 3, and which of its data it holds.
#[derive(Debug, Default, Clone)]
pub struct Metric {
    pub name: String,
    pub unit: String,
    pub data: Data,
}

/// Which `data` a metric holds: `gauge` = 5, `sum` = 7, `histogram` = 9, `exponential_histogram` = 10, `summary` =
/// 11; with a sum's and a histogram's `aggregation_temporality` = 2 and a sum's `is_monotonic` = 3.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum Data {
    #[default]
    None,
    Gauge,
    Sum {
        temporality: i64,
        monotonic: bool,
    },
    Histogram {
        temporality: i64,
    },
    Exponential,
    Summary,
}

/// A point of a metric: a `NumberDataPoint` (`start_time_unix_nano` = 2, `time_unix_nano` = 3, `as_double` = 4,
/// `as_int` = 6, `attributes` = 7, `flags` = 8) or a `HistogramDataPoint` (`start_time_unix_nano` = 2,
/// `time_unix_nano` = 3, `count` = 4, `sum` = 5, `attributes` = 9, `flags` = 10). Of the others, only that there was
/// one is read.
#[derive(Debug, Default, Clone)]
pub struct Point {
    pub attrs: Attrs,
    pub start: u64,
    pub time: u64,
    pub value: Option<Number>,
    pub count: u64,
    pub sum: Option<f64>,
    pub flags: u32,
}

/// A number point's value: `as_int` or `as_double`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Number {
    Int(i64),
    Double(f64),
}

/// `LogRecord` (`logs.proto`).
#[derive(Debug, Default, Clone)]
pub struct Log {
    /// `time_unix_nano` = 1, `observed_time_unix_nano` = 11.
    pub time: u64,
    pub observed: u64,
    /// `severity_number` = 2, `severity_text` = 3.
    pub severity: i64,
    pub severity_text: String,
    /// `body` = 5.
    pub body: Option<crate::value::Any>,
    /// `trace_id` = 9, `span_id` = 10.
    pub trace: Vec<u8>,
    pub span: Vec<u8>,
    /// `attributes` = 6 (card 1206, T4: read so a table may keep one as a column).
    pub attrs: Attrs,
}

/// What a decoder hands each thing it reads to, in the order it is sent: a resource, then a scope under it, then what
/// is under the scope.
pub trait Sink {
    fn resource(&mut self, resource: Resource);
    fn scope(&mut self, scope: Scope);
    fn span(&mut self, span: Span);
    /// A metric's head, before its points.
    fn metric(&mut self, metric: Metric);
    fn point(&mut self, point: Point);
    fn log(&mut self, log: Log);
}

/// The three signals, each a request of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    Traces,
    Metrics,
    Logs,
}

impl Signal {
    /// What the request's one field is called: `resource_spans` (`ExportTraceServiceRequest`), `resource_metrics`,
    /// `resource_logs`, each numbered 1 (`collector/*/v1/*_service.proto`).
    pub fn resources(self) -> &'static str {
        match self {
            Signal::Traces => "resourceSpans",
            Signal::Metrics => "resourceMetrics",
            Signal::Logs => "resourceLogs",
        }
    }

    /// What a resource's scopes are called (field 2 of each `Resource*`), and what is under a scope (field 2 of each
    /// `Scope*`).
    pub fn scopes(self) -> &'static str {
        match self {
            Signal::Traces => "scopeSpans",
            Signal::Metrics => "scopeMetrics",
            Signal::Logs => "scopeLogs",
        }
    }

    pub fn under_scope(self) -> &'static str {
        match self {
            Signal::Traces => "spans",
            Signal::Metrics => "metrics",
            Signal::Logs => "logRecords",
        }
    }
}

/// What every decoder's refusal of a value of the wrong kind says.
pub fn not_a(what: &str, kind: &str) -> Refused {
    Refused::malformed(format!("`{what}` is not {kind}"))
}
