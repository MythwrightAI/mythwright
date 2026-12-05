//! Requests written by hand, in protobuf and in JSON, for the cases. Every
//! field number used here is one of `pinned::FIELDS`, which a case holds
//! to the pinned `.proto` files: the cases encode what the release says,
//! not what anybody remembers of it.

use serde_json::{Value, json};

use crate::pinned::n;

/// A protobuf message, written field by field.
#[derive(Debug, Clone, Default)]
pub struct Pb(pub Vec<u8>);

pub fn put_varint(out: &mut Vec<u8>, mut value: u64) {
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

impl Pb {
    pub fn new() -> Self {
        Pb(Vec::new())
    }

    pub fn tag(mut self, number: u32, wire: u8) -> Self {
        put_varint(&mut self.0, u64::from(number) << 3 | u64::from(wire));
        self
    }

    pub fn varint(self, number: u32, value: u64) -> Self {
        let mut me = self.tag(number, 0);
        put_varint(&mut me.0, value);
        me
    }

    pub fn fixed64(self, number: u32, value: u64) -> Self {
        let mut me = self.tag(number, 1);
        me.0.extend_from_slice(&value.to_le_bytes());
        me
    }

    pub fn double(self, number: u32, value: f64) -> Self {
        self.fixed64(number, value.to_bits())
    }

    pub fn fixed32(self, number: u32, value: u32) -> Self {
        let mut me = self.tag(number, 5);
        me.0.extend_from_slice(&value.to_le_bytes());
        me
    }

    pub fn bytes(self, number: u32, bytes: &[u8]) -> Self {
        let mut me = self.tag(number, 2);
        put_varint(&mut me.0, bytes.len() as u64);
        me.0.extend_from_slice(bytes);
        me
    }

    pub fn text(self, number: u32, text: &str) -> Self {
        self.bytes(number, text.as_bytes())
    }

    pub fn msg(self, number: u32, message: Pb) -> Self {
        self.bytes(number, &message.0)
    }

    pub fn msgs(self, number: u32, messages: impl IntoIterator<Item = Pb>) -> Self {
        messages.into_iter().fold(self, |me, one| me.msg(number, one))
    }
}

/// A value of OTLP's `AnyValue`, written both ways.
#[derive(Debug, Clone)]
pub enum V {
    Str(&'static str),
    Owned(String),
    Bool(bool),
    Int(i64),
    Double(f64),
    Bytes(Vec<u8>),
    Array(Vec<V>),
    List(Vec<(&'static str, V)>),
}

impl V {
    pub fn pb(&self) -> Pb {
        let any = |field: &str| n("common", "AnyValue", field);
        match self {
            V::Str(text) => Pb::new().text(any("string_value"), text),
            V::Owned(text) => Pb::new().text(any("string_value"), text),
            V::Bool(yes) => Pb::new().varint(any("bool_value"), u64::from(*yes)),
            V::Int(number) => Pb::new().varint(any("int_value"), *number as u64),
            V::Double(number) => Pb::new().double(any("double_value"), *number),
            V::Bytes(bytes) => Pb::new().bytes(any("bytes_value"), bytes),
            V::Array(values) => Pb::new().msg(
                any("array_value"),
                Pb::new().msgs(n("common", "ArrayValue", "values"), values.iter().map(V::pb)),
            ),
            V::List(entries) => Pb::new().msg(
                any("kvlist_value"),
                Pb::new().msgs(
                    n("common", "KeyValueList", "values"),
                    entries.iter().map(|(key, value)| kv(key, value)),
                ),
            ),
        }
    }

    pub fn json(&self) -> Value {
        match self {
            V::Str(text) => json!({ "stringValue": text }),
            V::Owned(text) => json!({ "stringValue": text }),
            V::Bool(yes) => json!({ "boolValue": yes }),
            // A 64-bit integer as OTLP's JSON exporters send it: a decimal string.
            V::Int(number) => json!({ "intValue": number.to_string() }),
            V::Double(number) if number.is_nan() => json!({ "doubleValue": "NaN" }),
            V::Double(number) if number.is_infinite() => {
                json!({ "doubleValue": if *number > 0.0 { "Infinity" } else { "-Infinity" } })
            }
            V::Double(number) => json!({ "doubleValue": number }),
            V::Bytes(bytes) => {
                use base64::Engine;
                json!({ "bytesValue": base64::engine::general_purpose::STANDARD.encode(bytes) })
            }
            V::Array(values) => {
                json!({ "arrayValue": { "values": values.iter().map(V::json).collect::<Vec<_>>() } })
            }
            V::List(entries) => {
                json!({ "kvlistValue": { "values": entries.iter().map(|(key, value)| kv_json(key, value)).collect::<Vec<_>>() } })
            }
        }
    }
}

/// A `KeyValue`.
pub fn kv(key: &str, value: &V) -> Pb {
    Pb::new().text(n("common", "KeyValue", "key"), key).msg(n("common", "KeyValue", "value"), value.pb())
}

pub fn kv_json(key: &str, value: &V) -> Value {
    json!({ "key": key, "value": value.json() })
}

pub type Attrs = Vec<(&'static str, V)>;

pub fn attrs_pb(number: u32, attrs: &Attrs) -> Pb {
    Pb::new().msgs(number, attrs.iter().map(|(key, value)| kv(key, value)))
}

pub fn attrs_json(attrs: &Attrs) -> Value {
    Value::Array(attrs.iter().map(|(key, value)| kv_json(key, value)).collect())
}

/// What a request is sent under: a resource's attributes, and a scope's name, version and attributes.
#[derive(Debug, Clone, Default)]
pub struct Under {
    pub resource: Attrs,
    pub scope: &'static str,
    pub version: &'static str,
    pub scope_attrs: Attrs,
}

pub fn service(name: &'static str) -> Under {
    Under {
        resource: vec![("service.name", V::Str(name))],
        scope: "lib",
        version: "1.0",
        scope_attrs: vec![],
    }
}

impl Under {
    fn resource_pb(&self) -> Pb {
        attrs_pb(n("resource", "Resource", "attributes"), &self.resource)
    }

    fn scope_pb(&self) -> Pb {
        let scope = |field: &str| n("common", "InstrumentationScope", field);
        let message = Pb::new().text(scope("name"), self.scope).text(scope("version"), self.version);
        Pb([message.0, attrs_pb(scope("attributes"), &self.scope_attrs).0].concat())
    }

    fn resource_json(&self) -> Value {
        json!({ "attributes": attrs_json(&self.resource) })
    }

    fn scope_json(&self) -> Value {
        json!({ "name": self.scope, "version": self.version, "attributes": attrs_json(&self.scope_attrs) })
    }
}

/// A request of one resource and one scope, with `under` the messages under the scope: in protobuf.
pub fn request_pb(signal: &str, under: &Under, things: Vec<Pb>) -> Vec<u8> {
    let (file, request, resources, group, scopes, scoped, field) = names(signal);
    let scope_group =
        Pb::new().msg(n(file, scoped, "scope"), under.scope_pb()).msgs(n(file, scoped, field), things);
    let spans_of_resource = Pb::new()
        .msg(n(file, group, "resource"), under.resource_pb())
        .msg(n(file, group, scopes), scope_group);
    Pb::new().msg(n(&format!("collector/{file}"), request, resources), spans_of_resource).0
}

/// The same in JSON.
pub fn request_json(signal: &str, under: &Under, things: Vec<Value>) -> Vec<u8> {
    let (resources, scopes, field) = match signal {
        "traces" => ("resourceSpans", "scopeSpans", "spans"),
        "metrics" => ("resourceMetrics", "scopeMetrics", "metrics"),
        _ => ("resourceLogs", "scopeLogs", "logRecords"),
    };
    serde_json::to_vec(&json!({
        resources: [{ "resource": under.resource_json(), scopes: [{ "scope": under.scope_json(), field: things }] }]
    }))
    .unwrap()
}

/// What each signal's messages are called in its `.proto` file, by the field each is under.
fn names(
    signal: &str,
) -> (&'static str, &'static str, &'static str, &'static str, &'static str, &'static str, &'static str) {
    match signal {
        "traces" => (
            "trace",
            "ExportTraceServiceRequest",
            "resource_spans",
            "ResourceSpans",
            "scope_spans",
            "ScopeSpans",
            "spans",
        ),
        "metrics" => (
            "metrics",
            "ExportMetricsServiceRequest",
            "resource_metrics",
            "ResourceMetrics",
            "scope_metrics",
            "ScopeMetrics",
            "metrics",
        ),
        _ => (
            "logs",
            "ExportLogsServiceRequest",
            "resource_logs",
            "ResourceLogs",
            "scope_logs",
            "ScopeLogs",
            "log_records",
        ),
    }
}

/// Hex of bytes, for ids in JSON.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
