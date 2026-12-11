//! An OTLP request in JSON (`application/json`), read into a [`Sink`] by
//! the JSON rules of the pinned `docs/specification.md` (*JSON Protobuf
//! Encoding*): keys in lowerCamelCase, a key it does not know ignored;
//! `traceId`, `spanId` and `parentSpanId` as hex in either case, any other
//! bytes (`bytesValue`) as base64; an enum as an integer and never its
//! name; a 64-bit integer as a number or a decimal string; and, as
//! protobuf's JSON mapping has them, a double as a number or as the
//! strings `NaN`, `Infinity` and `-Infinity`, and `null` as a field not
//! set.
//!
//! `serde_json` reads the body first, and stops at 128 levels: a body
//! nested deeper is refused whole. `AnyValue`s nest at most `DEEPEST`
//! levels, past which, as in protobuf, a value is `"…"`; at that depth the
//! request is still well under 128 levels of JSON.

use base64::Engine;
use serde_json::{Map, Value};

use crate::Refused;
use crate::model::{Data, Log, Metric, Number, Point, Resource, Scope, Signal, Sink, Span, not_a};
use crate::value::{Any, Attrs, DEEPEST};

/// Reads a request of `signal`, handing each thing in it to `sink`.
pub fn read(body: &[u8], signal: Signal, sink: &mut dyn Sink) -> Result<(), Refused> {
    let request: Value = serde_json::from_slice(body)
        .map_err(|err| Refused::malformed(format!("the body is not JSON as OTLP sends it: {err}")))?;
    let request = object(&request, "the request")?;
    for group in list(request, signal.resources())? {
        let group = object(group, signal.resources())?;
        let mut resource = Resource::default();
        if let Some(said) = field(group, "resource") {
            resource.attrs = attrs(object(said, "resource")?, "attributes")?;
        }
        sink.resource(resource);
        for scoped in list(group, signal.scopes())? {
            let scoped = object(scoped, signal.scopes())?;
            let mut scope = Scope::default();
            if let Some(said) = field(scoped, "scope") {
                let said = object(said, "scope")?;
                scope.name = text(said, "name")?;
                scope.version = text(said, "version")?;
                scope.attrs = attrs(said, "attributes")?;
            }
            sink.scope(scope);
            for one in list(scoped, signal.under_scope())? {
                let one = object(one, signal.under_scope())?;
                match signal {
                    Signal::Traces => sink.span(span(one)?),
                    Signal::Metrics => metric(one, sink)?,
                    Signal::Logs => sink.log(log(one)?),
                }
            }
        }
    }
    Ok(())
}

/// A field that is set: `null` is a field not set.
fn field<'a>(object: &'a Map<String, Value>, key: &str) -> Option<&'a Value> {
    object.get(key).filter(|value| !value.is_null())
}

fn object<'a>(value: &'a Value, what: &str) -> Result<&'a Map<String, Value>, Refused> {
    value.as_object().ok_or_else(|| not_a(what, "an object"))
}

/// A repeated field: absent is empty.
fn list<'a>(object: &'a Map<String, Value>, key: &str) -> Result<&'a [Value], Refused> {
    match field(object, key) {
        None => Ok(&[]),
        Some(value) => value.as_array().map(Vec::as_slice).ok_or_else(|| not_a(key, "a list")),
    }
}

fn text(object: &Map<String, Value>, key: &str) -> Result<String, Refused> {
    match field(object, key) {
        None => Ok(String::new()),
        Some(value) => value.as_str().map(str::to_string).ok_or_else(|| not_a(key, "a string")),
    }
}

/// An unsigned 64-bit integer (`fixed64`, `uint32`): a number, or a decimal string.
fn unsigned(object: &Map<String, Value>, key: &str) -> Result<u64, Refused> {
    match field(object, key) {
        None => Ok(0),
        Some(Value::Number(number)) => number.as_u64().ok_or_else(|| not_a(key, "a whole number at least 0")),
        Some(Value::String(said)) => said.parse().map_err(|_| not_a(key, "a whole number at least 0")),
        Some(_) => Err(not_a(key, "a number")),
    }
}

/// A signed 64-bit integer (`int64`, `sfixed64`): a number, or a decimal string.
fn signed(value: &Value, what: &str) -> Result<i64, Refused> {
    match value {
        Value::Number(number) => number.as_i64().ok_or_else(|| not_a(what, "a whole number")),
        Value::String(said) => said.parse().map_err(|_| not_a(what, "a whole number")),
        _ => Err(not_a(what, "a number")),
    }
}

/// An enum: an integer, never its name (spec).
fn enumerated(object: &Map<String, Value>, key: &str) -> Result<i64, Refused> {
    match field(object, key) {
        None => Ok(0),
        Some(Value::Number(number)) => number
            .as_i64()
            .and_then(|n| i32::try_from(n).ok())
            .map(i64::from)
            .ok_or_else(|| not_a(key, "an enum's number")),
        Some(_) => Err(not_a(key, "an enum's number, which OTLP's JSON sends in place of its name")),
    }
}

/// A double: a number, or a string that is one, or `NaN`, `Infinity`, `-Infinity`.
fn double(value: &Value, what: &str) -> Result<f64, Refused> {
    match value {
        Value::Number(number) => number.as_f64().ok_or_else(|| not_a(what, "a number")),
        Value::String(said) => match said.as_str() {
            "NaN" => Ok(f64::NAN),
            "Infinity" => Ok(f64::INFINITY),
            "-Infinity" => Ok(f64::NEG_INFINITY),
            other => {
                other.parse::<f64>().ok().filter(|n| n.is_finite()).ok_or_else(|| not_a(what, "a number"))
            }
        },
        _ => Err(not_a(what, "a number")),
    }
}

fn boolean(value: &Value, what: &str) -> Result<bool, Refused> {
    value.as_bool().ok_or_else(|| not_a(what, "true or false"))
}

/// An id: hex in either case (spec); empty is no id.
fn hex(object: &Map<String, Value>, key: &str) -> Result<Vec<u8>, Refused> {
    let said = text(object, key)?;
    if said.len() % 2 != 0 || !said.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(not_a(key, "hex"));
    }
    let digit = |byte: u8| (byte as char).to_digit(16).unwrap_or(0) as u8;
    Ok(said.as_bytes().chunks(2).map(|pair| digit(pair[0]) << 4 | digit(pair[1])).collect())
}

/// Other bytes: base64, standard or URL-safe, padded or not (protobuf's JSON mapping).
fn base64(value: &Value, what: &str) -> Result<Vec<u8>, Refused> {
    use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};
    let said = value.as_str().ok_or_else(|| not_a(what, "a string"))?;
    let either = GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent);
    GeneralPurpose::new(&base64::alphabet::STANDARD, either)
        .decode(said)
        .or_else(|_| GeneralPurpose::new(&base64::alphabet::URL_SAFE, either).decode(said))
        .map_err(|_| not_a(what, "base64"))
}

/// A list of `KeyValue`s: `{ "key": …, "value": AnyValue }`, at `depth` 1.
fn attrs(object: &Map<String, Value>, key: &str) -> Result<Attrs, Refused> {
    key_values(list(object, key)?, 1)
}

fn key_values(values: &[Value], depth: usize) -> Result<Attrs, Refused> {
    let mut attrs = Vec::with_capacity(values.len());
    for one in values {
        let one = object(one, "a key and its value")?;
        let value = match field(one, "value") {
            None => Any::Empty,
            Some(value) => any(value, depth)?,
        };
        attrs.push((text(one, "key")?, value));
    }
    Ok(attrs)
}

/// An `AnyValue` at `depth`: one of its kinds, or none; two at once is malformed. Past `DEEPEST`, unread.
fn any(value: &Value, depth: usize) -> Result<Any, Refused> {
    if depth > DEEPEST {
        return Ok(Any::Deep);
    }
    let value = object(value, "a value")?;
    let set: Vec<(&String, &Value)> = value.iter().filter(|(_, one)| !one.is_null()).collect();
    let mut read = Any::Empty;
    let mut kinds = 0;
    for (key, one) in set {
        read = match key.as_str() {
            "stringValue" => {
                Any::Str(one.as_str().ok_or_else(|| not_a("stringValue", "a string"))?.to_string())
            }
            "boolValue" => Any::Bool(boolean(one, "boolValue")?),
            "intValue" => Any::Int(signed(one, "intValue")?),
            "doubleValue" => Any::Double(double(one, "doubleValue")?),
            "bytesValue" => Any::Bytes(base64(one, "bytesValue")?),
            "arrayValue" => {
                let values = list(object(one, "arrayValue")?, "values")?;
                Any::Array(values.iter().map(|one| any(one, depth + 1)).collect::<Result<_, _>>()?)
            }
            "kvlistValue" => Any::List(key_values(list(object(one, "kvlistValue")?, "values")?, depth + 1)?),
            // The profiling signal's (`common.proto`): read as nothing set.
            "stringValueStrindex" => Any::Empty,
            _ => continue,
        };
        kinds += 1;
    }
    if kinds > 1 {
        return Err(Refused::malformed("a value says more than one kind of value"));
    }
    Ok(read)
}

fn span(one: &Map<String, Value>) -> Result<Span, Refused> {
    let mut span = Span {
        trace: hex(one, "traceId")?,
        span: hex(one, "spanId")?,
        parent: hex(one, "parentSpanId")?,
        name: text(one, "name")?,
        kind: enumerated(one, "kind")?,
        start: unsigned(one, "startTimeUnixNano")?,
        end: unsigned(one, "endTimeUnixNano")?,
        attrs: attrs(one, "attributes")?,
        ..Span::default()
    };
    for event in list(one, "events")? {
        let event = object(event, "events")?;
        let (name, attrs) = (text(event, "name")?, attrs(event, "attributes")?);
        if span.exception.is_none() && name == "exception" {
            span.exception = crate::value::said(&attrs, "exception.message").map(crate::proto::text_of);
        }
    }
    if let Some(status) = field(one, "status") {
        let status = object(status, "status")?;
        span.status_message = text(status, "message")?;
        span.status_code = enumerated(status, "code")?;
    }
    Ok(span)
}

/// A `Metric`: its head to the sink, then each of its points. Two kinds of data at once is malformed.
fn metric(one: &Map<String, Value>, sink: &mut dyn Sink) -> Result<(), Refused> {
    let mut metric = Metric { name: text(one, "name")?, unit: text(one, "unit")?, data: Data::None };
    let mut points: &[Value] = &[];
    let mut kinds = 0;
    for key in ["gauge", "sum", "histogram", "exponentialHistogram", "summary"] {
        let Some(data) = field(one, key) else { continue };
        let data = object(data, key)?;
        kinds += 1;
        points = list(data, "dataPoints")?;
        metric.data = match key {
            "gauge" => Data::Gauge,
            "sum" => Data::Sum {
                temporality: enumerated(data, "aggregationTemporality")?,
                monotonic: field(data, "isMonotonic")
                    .map(|said| boolean(said, "isMonotonic"))
                    .transpose()?
                    .unwrap_or(false),
            },
            "histogram" => Data::Histogram { temporality: enumerated(data, "aggregationTemporality")? },
            "exponentialHistogram" => Data::Exponential,
            _ => Data::Summary,
        };
    }
    if kinds > 1 {
        return Err(Refused::malformed(format!(
            "the metric `{}` says more than one kind of data",
            metric.name
        )));
    }
    let data = metric.data;
    sink.metric(metric);
    for point in points {
        let point = object(point, "dataPoints")?;
        let mut read = Point {
            attrs: attrs(point, "attributes")?,
            start: unsigned(point, "startTimeUnixNano")?,
            time: unsigned(point, "timeUnixNano")?,
            flags: u32::try_from(unsigned(point, "flags")?).map_err(|_| not_a("flags", "a 32-bit number"))?,
            ..Point::default()
        };
        match data {
            Data::Gauge | Data::Sum { .. } => {
                read.value = match (field(point, "asInt"), field(point, "asDouble")) {
                    (Some(_), Some(_)) => {
                        return Err(Refused::malformed("a point says both `asInt` and `asDouble`"));
                    }
                    (Some(said), None) => Some(Number::Int(signed(said, "asInt")?)),
                    (None, Some(said)) => Some(Number::Double(double(said, "asDouble")?)),
                    (None, None) => None,
                };
            }
            Data::Histogram { .. } => {
                read.count = unsigned(point, "count")?;
                read.sum = field(point, "sum").map(|said| double(said, "sum")).transpose()?;
            }
            _ => {}
        }
        sink.point(read);
    }
    Ok(())
}

fn log(one: &Map<String, Value>) -> Result<Log, Refused> {
    Ok(Log {
        time: unsigned(one, "timeUnixNano")?,
        observed: unsigned(one, "observedTimeUnixNano")?,
        severity: enumerated(one, "severityNumber")?,
        severity_text: text(one, "severityText")?,
        body: field(one, "body").map(|body| any(body, 1)).transpose()?,
        trace: hex(one, "traceId")?,
        span: hex(one, "spanId")?,
        attrs: attrs(one, "attributes")?,
    })
}
