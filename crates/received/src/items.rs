//! What a request is made into: the rules of the design's §3, decided from
//! each span, point and record alone, so that nothing is kept between
//! requests. Each item is a JSON object, ready to be said in an event;
//! what is left out is counted, by why ([`Left`]).
//!
//! Every text an item carries is held to a most length, cut with `…` and
//! counted where it is longer, and the items one request makes are held to
//! a most number, past which what would have been kept is only counted
//! (`over`). So what a request can make is bounded however it is sent: at
//! most `most_items` items, each at most some `5 × most_text + 2 ×
//! most_long` bytes of text with its ids. The resource and the scope are
//! each written and hashed once, as they come, and a point's stream is a
//! hash over those digests.
//!
//! Each item also carries its attributes as an object, `attributes` (card 1206, T4), so that a table's contract may make
//! a column of one by its key (`attributes.customer.tier`): at most [`MOST_ATTRIBUTES`] keys, the first sent, each key
//! and each text cut to `most_text`, a value that is no text, number or flag in its written form. They are what the
//! redaction left of them, as every text here is: a masked value is never a column's. A point keeps `attrs`, its
//! attributes written as one text, beside them, as what reads it now reads it.

use serde_json::{Map, Value, json};

use crate::model::{Data, Log, Metric, Number, Point, Resource, Scope, Sink, Span};
use crate::value::{Any, Writer, cut, digest, double_value, hex, said};
use crate::{Left, Limits};

/// The most attributes an item carries as `attributes`; past them they are cut, and counted so.
pub const MOST_ATTRIBUTES: usize = 64;

/// What the resource a group was sent under comes to: its digest, and the two of its attributes an item carries.
#[derive(Default)]
struct Context {
    digest: String,
    service: String,
    instance: String,
    /// Whether one of those had to be cut.
    cut: bool,
}

#[derive(Default)]
struct ScopeContext {
    digest: String,
    name: String,
    cut: bool,
}

/// Makes the items of one request, as a decoder reads it.
pub struct Builder<'a> {
    limits: &'a Limits,
    /// A log is kept at this severity number or above.
    level: i64,
    pub items: Vec<Value>,
    pub left: Left,
    /// The bytes of the items kept so far, as each is written: held to `most_bytes`.
    bytes: usize,
    resource: Context,
    scope: ScopeContext,
    metric: Metric,
}

impl<'a> Builder<'a> {
    pub fn new(limits: &'a Limits, level: i64) -> Self {
        Builder {
            limits,
            level,
            items: Vec::new(),
            left: Left::default(),
            bytes: 0,
            resource: Context::default(),
            scope: ScopeContext::default(),
            metric: Metric::default(),
        }
    }

    /// Whether the request has made all it may: `most_items` items, or `most_bytes` of them as written. Once it has,
    /// every item that would have been kept after is counted as `over`, a later small one too, so that what is kept is
    /// the request's first items in its order (O2).
    fn full(&self) -> bool {
        self.items.len() >= self.limits.most_items || self.bytes >= self.limits.most_bytes
    }

    /// A short text an item carries (a name, a service), cut to `most_text`.
    fn short(&self, text: &str, was_cut: &mut bool) -> String {
        let (kept, cut) = cut(text, self.limits.most_text);
        *was_cut |= cut;
        kept
    }

    /// Attributes in their written form, held to `most_long`.
    fn written(&self, attrs: &[(String, Any)]) -> (String, crate::value::Marks) {
        let mut writer = Writer::new(self.limits.most_text, self.limits.most_long);
        writer.attrs(attrs);
        (writer.out, writer.marks)
    }

    /// Attributes as an object, a key each (T4): held to [`MOST_ATTRIBUTES`] keys and to `most_text` a key and a text.
    fn object(&self, attrs: &[(String, Any)], was_cut: &mut bool) -> Value {
        let mut object = Map::new();
        *was_cut |= attrs.len() > MOST_ATTRIBUTES;
        for (key, value) in attrs.iter().take(MOST_ATTRIBUTES) {
            let key = self.short(key, was_cut);
            let value = match value {
                Any::Empty | Any::Deep => Value::Null,
                Any::Str(text) => Value::String(self.short(text, was_cut)),
                Any::Bool(flag) => Value::Bool(*flag),
                Any::Int(whole) => json!(whole),
                Any::Double(number) => double_value(*number),
                other => {
                    let mut writer = Writer::new(self.limits.most_text, self.limits.most_text);
                    writer.any(other);
                    *was_cut |= writer.marks.cut;
                    Value::String(self.short(&writer.out, was_cut))
                }
            };
            object.insert(key, value);
        }
        Value::Object(object)
    }

    /// An item kept, or counted as over the most where it would have been.
    fn keep(&mut self, item: impl FnOnce(&mut Self) -> (Map<String, Value>, bool, bool)) {
        if self.full() {
            self.left.over += 1;
            return;
        }
        let (item, was_cut, deep) = item(self);
        // An item's size is known only once it is made: the one that passes the cap ends the request, counted as over.
        let size = serde_json::to_string(&item).map_or(0, |text| text.len());
        if self.bytes + size > self.limits.most_bytes {
            self.bytes = self.limits.most_bytes;
            self.left.over += 1;
            return;
        }
        self.bytes += size;
        self.left.cut += u64::from(was_cut);
        self.left.deep += u64::from(deep);
        self.items.push(Value::Object(item));
    }
}

impl Sink for Builder<'_> {
    fn resource(&mut self, resource: Resource) {
        let (written, marks) = self.written(&resource.attrs);
        let mut was_cut = marks.cut;
        let text = |key: &str| said(&resource.attrs, key).map(crate::proto::text_of).unwrap_or_default();
        let service = self.short(&text("service.name"), &mut was_cut);
        let instance = self.short(&text("service.instance.id"), &mut was_cut);
        self.left.deep += u64::from(marks.deep);
        self.resource = Context { digest: digest(&[written.as_bytes()]), service, instance, cut: was_cut };
    }

    fn scope(&mut self, scope: Scope) {
        // The scope whole, as the spec counts it: its name, its version and its attributes.
        let (written, marks) = self.written(&scope.attrs);
        let mut was_cut = marks.cut;
        let name = self.short(&scope.name, &mut was_cut);
        self.left.deep += u64::from(marks.deep);
        self.scope = ScopeContext {
            digest: digest(&[scope.name.as_bytes(), scope.version.as_bytes(), written.as_bytes()]),
            name,
            cut: was_cut,
        };
    }

    fn span(&mut self, span: Span) {
        // Ids as the spec has them: a trace 16 bytes and a span 8, neither all zeroes; a parent none, or 8 bytes.
        let valid = |id: &[u8], length: usize| id.len() == length && id.iter().any(|byte| *byte != 0);
        if !valid(&span.trace, 16)
            || !valid(&span.span, 8)
            || !(span.parent.is_empty() || valid(&span.parent, 8))
        {
            self.left.bad_ids += 1;
            return;
        }
        // Kept where it has no parent, is a server's or a consumer's, or failed (spec: SpanKind 2 and 5, StatusCode 2).
        let kept = span.parent.is_empty() || span.kind == 2 || span.kind == 5 || span.status_code == 2;
        if !kept {
            self.left.not_kept += 1;
            return;
        }
        self.keep(|me| {
            let mut was_cut = me.resource.cut;
            let error = if span.status_message.is_empty() {
                span.exception.clone().unwrap_or_default()
            } else {
                span.status_message.clone()
            };
            let (error, error_cut) = cut(&error, me.limits.most_long);
            was_cut |= error_cut;
            let route = said(&span.attrs, "http.route").map(crate::proto::text_of).unwrap_or_default();
            let (trace, id) = (hex(&span.trace), hex(&span.span));
            let item = json!({
                "id": digest(&[trace.as_bytes(), id.as_bytes()]),
                "trace": trace,
                "span": id,
                "parent": hex(&span.parent),
                "service": me.resource.service,
                "instance": me.resource.instance,
                "name": me.short(&span.name, &mut was_cut),
                "kind": kind_of(span.kind),
                "status": status_of(span.status_code),
                "start": span.start / 1_000_000,
                // To the microsecond, rounded: what a person reads of milliseconds (card 1183, `24.440453` was shown).
                "ms": (span.end.saturating_sub(span.start) as f64 / 1_000.0).round() / 1_000.0,
                "error": error,
                "route": me.short(&route, &mut was_cut),
            });
            let mut item = into_map(item);
            item.insert("attributes".into(), me.object(&span.attrs, &mut was_cut));
            (item, was_cut, false)
        });
    }

    fn metric(&mut self, metric: Metric) {
        self.metric = metric;
    }

    fn point(&mut self, point: Point) {
        let data = self.metric.data;
        let temporality = match data {
            Data::Sum { temporality, .. } | Data::Histogram { temporality } => temporality,
            _ => 0,
        };
        // Exponential histograms, summaries, and a sum or histogram whose temporality is unspecified (or not one
        // there is): left out (spec: AGGREGATION_TEMPORALITY_DELTA 1, _CUMULATIVE 2).
        let supported = match data {
            Data::Gauge => true,
            Data::Sum { .. } | Data::Histogram { .. } => temporality == 1 || temporality == 2,
            _ => false,
        };
        if !supported {
            self.left.unsupported += 1;
            return;
        }
        // A point flagged as having no recorded value (DATA_POINT_FLAGS_NO_RECORDED_VALUE_MASK), or a number point
        // with no value, is not a value of 0.
        let number = matches!(data, Data::Gauge | Data::Sum { .. });
        if point.flags & 1 == 1 || (number && point.value.is_none()) {
            self.left.no_value += 1;
            return;
        }
        self.keep(|me| {
            let mut was_cut = me.resource.cut || me.scope.cut;
            let (attrs, marks) = me.written(&point.attrs);
            was_cut |= marks.cut;
            let (kind, monotonic) = match data {
                Data::Gauge => ("gauge", Value::Null),
                Data::Sum { monotonic, .. } => ("sum", Value::Bool(monotonic)),
                _ => ("histogram", Value::Null),
            };
            let name = me.short(&me.metric.name.clone(), &mut was_cut);
            let unit = me.short(&me.metric.unit.clone(), &mut was_cut);
            let stream = digest(&[
                me.resource.digest.as_bytes(),
                me.scope.digest.as_bytes(),
                kind.as_bytes(),
                me.metric.unit.as_bytes(),
                me.metric.name.as_bytes(),
                attrs.as_bytes(),
            ]);
            let minute = (point.time / 60_000_000_000).to_string();
            let id = match (data, temporality) {
                (Data::Gauge, _) => digest(&[stream.as_bytes(), minute.as_bytes()]),
                (_, 2) => digest(&[stream.as_bytes(), point.start.to_string().as_bytes(), minute.as_bytes()]),
                _ => digest(&[stream.as_bytes(), point.time.to_string().as_bytes()]),
            };
            let mut item = into_map(json!({
                "id": id,
                "stream": stream,
                "service": me.resource.service,
                "instance": me.resource.instance,
                "scope": me.scope.name,
                "name": name,
                "unit": unit,
                "kind": kind,
                "monotonic": monotonic,
                "temporality": match temporality { 1 => json!("delta"), 2 => json!("cumulative"), _ => Value::Null },
                "start": point.start / 1_000_000,
                "time": point.time / 1_000_000,
                "attrs": attrs,
            }));
            item.insert("attributes".into(), me.object(&point.attrs, &mut was_cut));
            if number {
                let value = match point.value {
                    Some(Number::Int(value)) => json!(value),
                    Some(Number::Double(value)) => double_value(value),
                    None => Value::Null,
                };
                item.insert("value".into(), value);
            } else {
                item.insert("count".into(), json!(point.count));
                item.insert("sum".into(), point.sum.map(double_value).unwrap_or(Value::Null));
            }
            (item, was_cut, marks.deep)
        });
    }

    fn log(&mut self, log: Log) {
        // Read by its number; where that is unspecified, by its text; with neither, left out.
        let severity =
            if log.severity > 0 { Some(log.severity) } else { severity_of_text(&log.severity_text) };
        let Some(severity) = severity else {
            self.left.no_severity += 1;
            return;
        };
        if severity < self.level {
            self.left.not_kept += 1;
            return;
        }
        self.keep(|me| {
            let mut was_cut = me.resource.cut;
            let mut deep = false;
            // A string body as it is; any other in the written form.
            let body = match &log.body {
                None => String::new(),
                Some(Any::Str(text)) => {
                    let (kept, cut) = cut(text, me.limits.most_long);
                    was_cut |= cut;
                    kept
                }
                Some(other) => {
                    let mut writer = Writer::new(me.limits.most_text, me.limits.most_long);
                    writer.any(other);
                    was_cut |= writer.marks.cut;
                    deep = writer.marks.deep;
                    writer.out
                }
            };
            // The record's own time, or where that is 0 the time it was observed (spec).
            let time = if log.time == 0 { log.observed } else { log.time };
            // Ids that are not valid are as if not said (spec: the record is then of no trace or span).
            let valid = |id: &[u8], length: usize| id.len() == length && id.iter().any(|byte| *byte != 0);
            let trace = if valid(&log.trace, 16) { hex(&log.trace) } else { String::new() };
            let span = if valid(&log.span, 8) { hex(&log.span) } else { String::new() };
            let id = digest(&[
                time.to_string().as_bytes(),
                me.resource.digest.as_bytes(),
                body.as_bytes(),
                trace.as_bytes(),
                span.as_bytes(),
            ]);
            let item = json!({
                "id": id,
                "service": me.resource.service,
                "instance": me.resource.instance,
                "time": time / 1_000_000,
                "severity": severity_name(severity),
                "body": body,
                "trace": trace,
                "span": span,
            });
            let mut item = into_map(item);
            item.insert("attributes".into(), me.object(&log.attrs, &mut was_cut));
            (item, was_cut, deep)
        });
    }
}

/// The keys of the attributes `items` carry, each once, in the order first seen, at most [`MOST_ATTRIBUTES`]: what a
/// table's Telemetry offers as columns (card 1206), kept as a signal's last request is. Keys only, never a value.
pub fn keys_of(items: &[Value]) -> Vec<String> {
    let mut keys: Vec<String> = Vec::new();
    for key in items.iter().filter_map(|item| item["attributes"].as_object()).flat_map(Map::keys) {
        if keys.len() == MOST_ATTRIBUTES {
            break;
        }
        if !keys.contains(key) {
            keys.push(key.clone());
        }
    }
    keys
}

fn into_map(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => Map::new(),
    }
}

/// A `SpanKind` as an item says it; one there is not, as its number.
pub fn kind_of(kind: i64) -> String {
    match kind {
        0 => "unspecified".into(),
        1 => "internal".into(),
        2 => "server".into(),
        3 => "client".into(),
        4 => "producer".into(),
        5 => "consumer".into(),
        other => other.to_string(),
    }
}

/// A `StatusCode` as an item says it; one there is not, as its number.
pub fn status_of(code: i64) -> String {
    match code {
        0 => "unset".into(),
        1 => "ok".into(),
        2 => "error".into(),
        other => other.to_string(),
    }
}

/// A severity number's short name (`logs.proto`, `SeverityNumber`): 1–4 TRACE, 5–8 DEBUG, 9–12 INFO, 13–16 WARN,
/// 17–20 ERROR, 21–24 FATAL; past 24, FATAL.
pub fn severity_name(number: i64) -> &'static str {
    match number {
        ..=0 => "UNSPECIFIED",
        1..=4 => "TRACE",
        5..=8 => "DEBUG",
        9..=12 => "INFO",
        13..=16 => "WARN",
        17..=20 => "ERROR",
        _ => "FATAL",
    }
}

/// A `severity_text` read as a number, where the record's number is unspecified: its short name in any case (`WARN`,
/// `warn`), with the digit of a finer level after it (`ERROR2`), and the words loggers use for the same (`warning`,
/// `err`, `critical`, …); none for anything else.
pub fn severity_of_text(text: &str) -> Option<i64> {
    let text = text.trim().to_ascii_lowercase();
    let (word, finer) = match text.as_bytes().last() {
        Some(digit @ b'1'..=b'4') if text.len() > 1 => (&text[..text.len() - 1], i64::from(digit - b'1')),
        _ => (text.as_str(), 0),
    };
    let base = match word {
        "trace" => 1,
        "debug" => 5,
        "info" | "information" | "informational" | "notice" => 9,
        "warn" | "warning" => 13,
        "error" | "err" => 17,
        "fatal" | "critical" | "crit" | "alert" | "emergency" | "emerg" | "panic" => 21,
        _ => return None,
    };
    Some(base + finer)
}
