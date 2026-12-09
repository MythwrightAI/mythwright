//! A request as it is captured (card 1120, O6; `docs/design/otel.md` §11): what a decoder read of it, once redacted,
//! written again as the OTLP JSON request it came as (`Export…ServiceRequest`, the pinned specification's JSON
//! encoding), whichever encoding it was sent in.
//!
//! **Why what was decoded, and not the bytes that came.** What O8 redacts is what a decoder reads ([`Redacting`] is a
//! sink in front of the one that makes items), and what it does not read it never sees: a
//! span's events but its exception's message, its links, a histogram's buckets. The bytes that came hold all of that
//! unredacted. So what is kept is what [`Capturing`], behind the redaction, was handed, and nothing else: no secret a
//! project's rules mask is ever on disk, and what is kept is everything a row is made of, so that it is read again, here
//! or by another tool, to the same items. What the decoder passes over is not kept, and is said so.
//!
//! [`Redacting`]: crate::redact::Redacting

use base64::Engine;
use serde_json::{Map, Value, json};

use crate::model::{Data, Log, Metric, Number, Point, Resource, Scope, Signal, Sink, Span};
use crate::value::{Any, Attrs, double_value, hex};

/// A sink that writes down each thing it is handed as OTLP's JSON has it, and hands it on.
pub(crate) struct Capturing<'a> {
    pub inner: &'a mut dyn Sink,
    signal: Signal,
    groups: Vec<Value>,
    /// How many spans, points and records it was handed.
    pub things: usize,
}

impl<'a> Capturing<'a> {
    pub fn new(signal: Signal, inner: &'a mut dyn Sink) -> Capturing<'a> {
        Capturing { inner, signal, groups: Vec::new(), things: 0 }
    }

    /// The request, as OTLP's JSON says it.
    pub fn request(self) -> Value {
        json!({ self.signal.resources(): self.groups })
    }

    /// The list of what is under the last scope, a group and a scope made where the decoder said none.
    fn under(&mut self) -> &mut Vec<Value> {
        let (scopes, under) = (self.signal.scopes(), self.signal.under_scope());
        if self.groups.is_empty() {
            self.groups.push(json!({ "resource": {}, scopes: [] }));
        }
        let group = self.groups.last_mut().expect("a group");
        let listed = group[scopes].as_array_mut().expect("a list of scopes");
        if listed.is_empty() {
            listed.push(json!({ "scope": {}, under: [] }));
        }
        let scope = listed.last_mut().expect("a scope");
        scope[under].as_array_mut().expect("a list under the scope")
    }
}

impl Sink for Capturing<'_> {
    fn resource(&mut self, resource: Resource) {
        let said = json!({ "resource": { "attributes": attrs(&resource.attrs) }, self.signal.scopes(): [] });
        self.groups.push(said);
        self.inner.resource(resource);
    }

    fn scope(&mut self, scope: Scope) {
        let (scopes, under) = (self.signal.scopes(), self.signal.under_scope());
        let said = json!({
            "scope": { "name": scope.name, "version": scope.version, "attributes": attrs(&scope.attrs) },
            under: [],
        });
        if self.groups.is_empty() {
            self.groups.push(json!({ "resource": {}, scopes: [] }));
        }
        let group = self.groups.last_mut().expect("a group");
        group[scopes].as_array_mut().expect("a list of scopes").push(said);
        self.inner.scope(scope);
    }

    fn span(&mut self, span: Span) {
        self.things += 1;
        let said = span_said(&span);
        self.under().push(said);
        self.inner.span(span);
    }

    fn metric(&mut self, metric: Metric) {
        let said = metric_said(&metric);
        self.under().push(said);
        self.inner.metric(metric);
    }

    fn point(&mut self, point: Point) {
        self.things += 1;
        let said = point_said(&point);
        if let Some(metric) = self.under().last_mut().and_then(Value::as_object_mut) {
            let key = ["gauge", "sum", "histogram", "exponentialHistogram", "summary"]
                .into_iter()
                .find(|key| metric.contains_key(*key));
            if let Some(points) = key.and_then(|key| metric[key]["dataPoints"].as_array_mut()) {
                points.push(said);
            }
        }
        self.inner.point(point);
    }

    fn log(&mut self, log: Log) {
        self.things += 1;
        let said = log_said(&log);
        self.under().push(said);
        self.inner.log(log);
    }
}

/// A 64-bit integer as OTLP's JSON sends one: a decimal string.
fn long(number: impl ToString) -> Value {
    Value::String(number.to_string())
}

/// An `AnyValue`; what was past the depth read as the text it is written as.
fn any(value: &Any) -> Value {
    match value {
        Any::Empty => json!({}),
        Any::Str(text) => json!({ "stringValue": text }),
        Any::Bool(yes) => json!({ "boolValue": yes }),
        Any::Int(number) => json!({ "intValue": long(number) }),
        Any::Double(number) => json!({ "doubleValue": double_value(*number) }),
        Any::Bytes(bytes) => json!({ "bytesValue": base64::engine::general_purpose::STANDARD.encode(bytes) }),
        Any::Array(values) => {
            json!({ "arrayValue": { "values": values.iter().map(any).collect::<Vec<_>>() } })
        }
        Any::List(listed) => json!({ "kvlistValue": { "values": attrs(listed) } }),
        Any::Deep => json!({ "stringValue": crate::CUT }),
    }
}

fn attrs(attrs: &Attrs) -> Value {
    Value::Array(attrs.iter().map(|(key, value)| json!({ "key": key, "value": any(value) })).collect())
}

fn span_said(span: &Span) -> Value {
    let mut said = Map::new();
    said.insert("traceId".into(), json!(hex(&span.trace)));
    said.insert("spanId".into(), json!(hex(&span.span)));
    if !span.parent.is_empty() {
        said.insert("parentSpanId".into(), json!(hex(&span.parent)));
    }
    said.insert("name".into(), json!(span.name));
    said.insert("kind".into(), json!(span.kind));
    said.insert("startTimeUnixNano".into(), long(span.start));
    said.insert("endTimeUnixNano".into(), long(span.end));
    said.insert("attributes".into(), attrs(&span.attrs));
    if let Some(message) = &span.exception {
        let event = json!({ "name": "exception", "attributes": [
            { "key": "exception.message", "value": { "stringValue": message } },
        ] });
        said.insert("events".into(), json!([event]));
    }
    if span.status_code != 0 || !span.status_message.is_empty() {
        said.insert("status".into(), json!({ "code": span.status_code, "message": span.status_message }));
    }
    Value::Object(said)
}

fn metric_said(metric: &Metric) -> Value {
    let mut said = json!({ "name": metric.name, "unit": metric.unit });
    let points = json!([]);
    let data = match metric.data {
        Data::None => return said,
        Data::Gauge => ("gauge", json!({ "dataPoints": points })),
        Data::Sum { temporality, monotonic } => (
            "sum",
            json!({ "aggregationTemporality": temporality, "isMonotonic": monotonic, "dataPoints": points }),
        ),
        Data::Histogram { temporality } => {
            ("histogram", json!({ "aggregationTemporality": temporality, "dataPoints": points }))
        }
        Data::Exponential => ("exponentialHistogram", json!({ "dataPoints": points })),
        Data::Summary => ("summary", json!({ "dataPoints": points })),
    };
    said[data.0] = data.1;
    said
}

/// A point as the metric's data has it: a number's value, or a histogram's count and sum; of the others what was read.
fn point_said(point: &Point) -> Value {
    let mut said = json!({
        "attributes": attrs(&point.attrs),
        "startTimeUnixNano": long(point.start),
        "timeUnixNano": long(point.time),
    });
    if point.flags != 0 {
        said["flags"] = json!(point.flags);
    }
    match point.value {
        Some(Number::Int(number)) => said["asInt"] = long(number),
        Some(Number::Double(number)) => said["asDouble"] = double_value(number),
        None => {}
    }
    // Only a histogram's point is read with a count and a sum; both are written where either is there.
    if point.count != 0 || point.sum.is_some() {
        said["count"] = long(point.count);
    }
    if let Some(sum) = point.sum {
        said["sum"] = double_value(sum);
    }
    said
}

fn log_said(log: &Log) -> Value {
    let mut said = json!({
        "timeUnixNano": long(log.time),
        "observedTimeUnixNano": long(log.observed),
        "severityNumber": log.severity,
        "severityText": log.severity_text,
        "traceId": hex(&log.trace),
        "spanId": hex(&log.span),
    });
    if !log.attrs.is_empty() {
        said["attributes"] = attrs(&log.attrs);
    }
    if let Some(body) = &log.body {
        said["body"] = any(body);
    }
    said
}
