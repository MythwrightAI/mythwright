//! An OTLP request in protobuf (`application/x-protobuf`), read into a
//! [`Sink`] by the field numbers of the pinned `.proto` files
//! (`proto/opentelemetry/proto/…/v1/*.proto`, named in `model.rs`).
//!
//! A message is read twice where what is in it needs what is beside it:
//! a `ResourceSpans` first for its `resource`, wherever in it that comes,
//! then for its scopes; a `Metric` first for its name, unit and kind, then
//! for its points. A message field sent twice is merged, as protobuf
//! merges it (spec): a repeated field's items added to those before, any
//! other the last one said. Only what is read is held; a field that is not
//! read is passed over by its wire type, packed or not.

use crate::Refused;
use crate::model::{Data, Log, Metric, Number, Point, Resource, Scope, Signal, Sink, Span};
use crate::value::{Any, Attrs, DEEPEST};
use crate::wire::{Field, Fields};

/// Reads a request of `signal`, handing each thing in it to `sink`.
pub fn read(body: &[u8], signal: Signal, sink: &mut dyn Sink) -> Result<(), Refused> {
    let mut request = Fields::of(body);
    while let Some((number, field)) = request.next_field()? {
        if number == 1 {
            under_resource(field.bytes(signal.resources())?, signal, sink)?;
        }
    }
    Ok(())
}

/// A `ResourceSpans`, `ResourceMetrics` or `ResourceLogs`: `resource` = 1, its scopes = 2.
fn under_resource(bytes: &[u8], signal: Signal, sink: &mut dyn Sink) -> Result<(), Refused> {
    let mut resource = Resource::default();
    let mut fields = Fields::of(bytes);
    while let Some((number, field)) = fields.next_field()? {
        if number == 1 {
            attrs_of(field.bytes("resource")?, 1, &mut resource.attrs)?;
        }
    }
    sink.resource(resource);
    let mut fields = Fields::of(bytes);
    while let Some((number, field)) = fields.next_field()? {
        if number == 2 {
            under_scope(field.bytes(signal.scopes())?, signal, sink)?;
        }
    }
    Ok(())
}

/// A `ScopeSpans`, `ScopeMetrics` or `ScopeLogs`: `scope` = 1, what is under it = 2.
fn under_scope(bytes: &[u8], signal: Signal, sink: &mut dyn Sink) -> Result<(), Refused> {
    let mut scope = Scope::default();
    let mut fields = Fields::of(bytes);
    while let Some((number, field)) = fields.next_field()? {
        if number == 1 {
            let mut parts = Fields::of(field.bytes("scope")?);
            while let Some((number, field)) = parts.next_field()? {
                match number {
                    1 => scope.name = field.text("scope.name")?,
                    2 => scope.version = field.text("scope.version")?,
                    3 => scope.attrs.push(key_value(field.bytes("scope.attributes")?, 1)?),
                    _ => {}
                }
            }
        }
    }
    sink.scope(scope);
    let mut fields = Fields::of(bytes);
    while let Some((number, field)) = fields.next_field()? {
        if number != 2 {
            continue;
        }
        let bytes = field.bytes(signal.under_scope())?;
        match signal {
            Signal::Traces => sink.span(span(bytes)?),
            Signal::Metrics => metric(bytes, sink)?,
            Signal::Logs => sink.log(log(bytes)?),
        }
    }
    Ok(())
}

/// The `attributes` (1) of a `Resource`, added to `attrs`.
fn attrs_of(bytes: &[u8], number: u32, attrs: &mut Attrs) -> Result<(), Refused> {
    let mut fields = Fields::of(bytes);
    while let Some((at, field)) = fields.next_field()? {
        if at == number {
            attrs.push(key_value(field.bytes("attributes")?, 1)?);
        }
    }
    Ok(())
}

/// A `KeyValue`: `key` = 1, `value` = 2, at `depth` (its value's). `key_strindex` (3) is the profiling signal's, and
/// is read as if it were not there (`common.proto`).
fn key_value(bytes: &[u8], depth: usize) -> Result<(String, Any), Refused> {
    let (mut key, mut value) = (String::new(), Any::Empty);
    let mut fields = Fields::of(bytes);
    while let Some((number, field)) = fields.next_field()? {
        match number {
            1 => key = field.text("key")?,
            2 => value = any(field.bytes("value")?, depth)?,
            _ => {}
        }
    }
    Ok((key, value))
}

/// An `AnyValue` at `depth`: past `DEEPEST` it is passed over by its length, unread. Of its `oneof`, the last said
/// holds; `string_value_strindex` (8) is the profiling signal's and reads as nothing set (`common.proto`).
fn any(bytes: &[u8], depth: usize) -> Result<Any, Refused> {
    if depth > DEEPEST {
        return Ok(Any::Deep);
    }
    let mut value = Any::Empty;
    let mut fields = Fields::of(bytes);
    while let Some((number, field)) = fields.next_field()? {
        value = match number {
            1 => Any::Str(field.text("stringValue")?),
            2 => Any::Bool(field.varint("boolValue")? != 0),
            3 => Any::Int(field.varint("intValue")? as i64),
            4 => Any::Double(field.double("doubleValue")?),
            5 => {
                let mut values = match value {
                    Any::Array(values) => values,
                    _ => Vec::new(),
                };
                let mut items = Fields::of(field.bytes("arrayValue")?);
                while let Some((number, item)) = items.next_field()? {
                    if number == 1 {
                        values.push(any(item.bytes("arrayValue.values")?, depth + 1)?);
                    }
                }
                Any::Array(values)
            }
            6 => {
                let mut list = match value {
                    Any::List(list) => list,
                    _ => Vec::new(),
                };
                let mut items = Fields::of(field.bytes("kvlistValue")?);
                while let Some((number, item)) = items.next_field()? {
                    if number == 1 {
                        list.push(key_value(item.bytes("kvlistValue.values")?, depth + 1)?);
                    }
                }
                Any::List(list)
            }
            7 => Any::Bytes(field.bytes("bytesValue")?.to_vec()),
            8 => Any::Empty,
            _ => value,
        };
    }
    Ok(value)
}

/// A `Span`.
fn span(bytes: &[u8]) -> Result<Span, Refused> {
    let mut span = Span::default();
    let mut fields = Fields::of(bytes);
    while let Some((number, field)) = fields.next_field()? {
        match number {
            1 => span.trace = field.bytes("traceId")?.to_vec(),
            2 => span.span = field.bytes("spanId")?.to_vec(),
            4 => span.parent = field.bytes("parentSpanId")?.to_vec(),
            5 => span.name = field.text("name")?,
            6 => span.kind = enumerated(field, "kind")?,
            7 => span.start = field.fixed64("startTimeUnixNano")?,
            8 => span.end = field.fixed64("endTimeUnixNano")?,
            9 => span.attrs.push(key_value(field.bytes("attributes")?, 1)?),
            11 => {
                let (name, attrs) = event(field.bytes("events")?)?;
                if span.exception.is_none() && name == "exception" {
                    span.exception = crate::value::said(&attrs, "exception.message").map(text_of);
                }
            }
            15 => {
                let mut parts = Fields::of(field.bytes("status")?);
                while let Some((number, field)) = parts.next_field()? {
                    match number {
                        2 => span.status_message = field.text("status.message")?,
                        3 => span.status_code = enumerated(field, "status.code")?,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    Ok(span)
}

/// A span's `Event`: `name` = 2, `attributes` = 3.
fn event(bytes: &[u8]) -> Result<(String, Attrs), Refused> {
    let (mut name, mut attrs) = (String::new(), Vec::new());
    let mut fields = Fields::of(bytes);
    while let Some((number, field)) = fields.next_field()? {
        match number {
            2 => name = field.text("events.name")?,
            3 => attrs.push(key_value(field.bytes("events.attributes")?, 1)?),
            _ => {}
        }
    }
    Ok((name, attrs))
}

/// An enum's value: an `int32` sent as a varint, a negative one in ten bytes.
fn enumerated(field: Field<'_>, what: &str) -> Result<i64, Refused> {
    Ok(i64::from(field.varint(what)? as i32))
}

/// A text as an item carries what an attribute said: a string as it is, anything else in its written form.
pub fn text_of(value: &Any) -> String {
    match value {
        Any::Str(text) => text.clone(),
        other => {
            let mut writer = crate::value::Writer::new(usize::MAX, usize::MAX);
            writer.any(other);
            writer.out
        }
    }
}

/// A `Metric`: its head to the sink, then each of its points.
fn metric(bytes: &[u8], sink: &mut dyn Sink) -> Result<(), Refused> {
    let mut metric = Metric::default();
    let mut fields = Fields::of(bytes);
    while let Some((number, field)) = fields.next_field()? {
        match number {
            1 => metric.name = field.text("name")?,
            3 => metric.unit = field.text("unit")?,
            5 => metric.data = Data::Gauge,
            7 | 9 => {
                // Merged into what was said of the same kind before: what this one does not say stays as it was.
                let (mut temporality, mut monotonic) = match metric.data {
                    Data::Sum { temporality, monotonic } if number == 7 => (temporality, monotonic),
                    Data::Histogram { temporality } if number == 9 => (temporality, false),
                    _ => (0, false),
                };
                let mut parts = Fields::of(field.bytes("data")?);
                while let Some((at, part)) = parts.next_field()? {
                    match at {
                        2 => temporality = enumerated(part, "aggregationTemporality")?,
                        3 if number == 7 => monotonic = part.varint("isMonotonic")? != 0,
                        _ => {}
                    }
                }
                metric.data = if number == 7 {
                    Data::Sum { temporality, monotonic }
                } else {
                    Data::Histogram { temporality }
                };
            }
            10 => metric.data = Data::Exponential,
            11 => metric.data = Data::Summary,
            _ => {}
        }
    }
    let data = metric.data;
    sink.metric(metric);
    // The points are those of the field the metric's data is: of each time it was said, as a message is merged.
    let of = match data {
        Data::None => return Ok(()),
        Data::Gauge => 5,
        Data::Sum { .. } => 7,
        Data::Histogram { .. } => 9,
        Data::Exponential => 10,
        Data::Summary => 11,
    };
    let mut fields = Fields::of(bytes);
    while let Some((number, field)) = fields.next_field()? {
        if number != of {
            continue;
        }
        let mut points = Fields::of(field.bytes("data")?);
        while let Some((at, point)) = points.next_field()? {
            if at != 1 {
                continue;
            }
            let bytes = point.bytes("dataPoints")?;
            let point = match data {
                Data::Histogram { .. } => histogram_point(bytes)?,
                Data::Gauge | Data::Sum { .. } => number_point(bytes)?,
                // Left out, and counted: whether it is well made is still read.
                _ => {
                    let mut fields = Fields::of(bytes);
                    while fields.next_field()?.is_some() {}
                    Point::default()
                }
            };
            sink.point(point);
        }
    }
    Ok(())
}

/// A `NumberDataPoint`.
fn number_point(bytes: &[u8]) -> Result<Point, Refused> {
    let mut point = Point::default();
    let mut fields = Fields::of(bytes);
    while let Some((number, field)) = fields.next_field()? {
        match number {
            2 => point.start = field.fixed64("startTimeUnixNano")?,
            3 => point.time = field.fixed64("timeUnixNano")?,
            4 => point.value = Some(Number::Double(field.double("asDouble")?)),
            6 => point.value = Some(Number::Int(field.fixed64("asInt")? as i64)),
            7 => point.attrs.push(key_value(field.bytes("attributes")?, 1)?),
            8 => point.flags = field.varint("flags")? as u32,
            _ => {}
        }
    }
    Ok(point)
}

/// A `HistogramDataPoint`: its buckets are not read (`bucket_counts` = 6, `explicit_bounds` = 7, packed or not).
fn histogram_point(bytes: &[u8]) -> Result<Point, Refused> {
    let mut point = Point::default();
    let mut fields = Fields::of(bytes);
    while let Some((number, field)) = fields.next_field()? {
        match number {
            2 => point.start = field.fixed64("startTimeUnixNano")?,
            3 => point.time = field.fixed64("timeUnixNano")?,
            4 => point.count = field.fixed64("count")?,
            5 => point.sum = Some(field.double("sum")?),
            9 => point.attrs.push(key_value(field.bytes("attributes")?, 1)?),
            10 => point.flags = field.varint("flags")? as u32,
            _ => {}
        }
    }
    Ok(point)
}

/// A `LogRecord`.
fn log(bytes: &[u8]) -> Result<Log, Refused> {
    let mut log = Log::default();
    let mut fields = Fields::of(bytes);
    while let Some((number, field)) = fields.next_field()? {
        match number {
            1 => log.time = field.fixed64("timeUnixNano")?,
            11 => log.observed = field.fixed64("observedTimeUnixNano")?,
            2 => log.severity = enumerated(field, "severityNumber")?,
            3 => log.severity_text = field.text("severityText")?,
            5 => log.body = Some(any(field.bytes("body")?, 1)?),
            6 => log.attrs.push(key_value(field.bytes("attributes")?, 1)?),
            9 => log.trace = field.bytes("traceId")?.to_vec(),
            10 => log.span = field.bytes("spanId")?.to_vec(),
            _ => {}
        }
    }
    Ok(log)
}
