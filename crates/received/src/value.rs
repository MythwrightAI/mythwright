//! A value as OTLP sends it (`AnyValue`, `KeyValue`; `common.proto`), as
//! either decoder reads it, and its one written form: JSON with an
//! object's keys sorted, the last of a key said twice kept, and each kind
//! of value written one way, so that what is sent as protobuf and as JSON
//! is the same text. And the digests the items' ids are made of.

use base64::Engine;
use sha2::{Digest, Sha256};

/// How deep an `AnyValue` nests before what is under it is written as `"…"`: 24, so that a list nested so deep with
/// the request's own wrappers (some four levels of JSON for each level of a list) is still under the 128 levels
/// `serde_json` reads, and the two encodings write it the same.
pub const DEEPEST: usize = 24;

/// What stands in for what is cut or is past `DEEPEST`.
pub const CUT: &str = "…";

/// An `AnyValue`, as read.
#[derive(Debug, Clone, PartialEq)]
pub enum Any {
    /// Nothing set: written `null`.
    Empty,
    Str(String),
    Bool(bool),
    Int(i64),
    Double(f64),
    Bytes(Vec<u8>),
    Array(Vec<Any>),
    List(Attrs),
    /// Past `DEEPEST`, passed over and not read.
    Deep,
}

/// Attributes, or a `kvlistValue`, in the order they were sent.
pub type Attrs = Vec<(String, Any)>;

/// What writing a value came to beyond its text: whether something was cut to fit, or was too deep to read.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Marks {
    pub cut: bool,
    pub deep: bool,
}

/// Writes values in the one written form, a text at most `most_text` long and the whole at most `most_long`.
pub struct Writer {
    most_text: usize,
    most_long: usize,
    pub out: String,
    pub marks: Marks,
}

impl Writer {
    pub fn new(most_text: usize, most_long: usize) -> Self {
        Writer { most_text, most_long, out: String::new(), marks: Marks::default() }
    }

    fn full(&self) -> bool {
        self.out.len() >= self.most_long
    }

    /// A text as a JSON string, cut to what is left of either bound.
    fn text(&mut self, text: &str) {
        let room = self.most_text.min(self.most_long.saturating_sub(self.out.len()));
        let (kept, cut) = cut(text, room);
        self.marks.cut |= cut;
        self.out.push_str(&serde_json::to_string(&kept).unwrap_or_default());
    }

    /// One value. Past the whole's bound it is `"…"`, and so is all that would come after it in its list.
    pub fn any(&mut self, value: &Any) {
        if self.full() {
            self.marks.cut = true;
            self.out.push_str("\"…\"");
            return;
        }
        match value {
            Any::Empty => self.out.push_str("null"),
            Any::Str(text) => self.text(text),
            Any::Bool(yes) => self.out.push_str(if *yes { "true" } else { "false" }),
            Any::Int(number) => self.out.push_str(&number.to_string()),
            Any::Double(number) => self.out.push_str(&double(*number)),
            Any::Bytes(bytes) => self.text(&base64::engine::general_purpose::STANDARD.encode(bytes)),
            Any::Array(values) => {
                self.out.push('[');
                for (nth, one) in values.iter().enumerate() {
                    if self.full() {
                        self.marks.cut = true;
                        break;
                    }
                    if nth > 0 {
                        self.out.push(',');
                    }
                    self.any(one);
                }
                self.out.push(']');
            }
            Any::List(attrs) => self.attrs(attrs),
            Any::Deep => {
                self.marks.deep = true;
                self.out.push_str("\"…\"");
            }
        }
    }

    /// Attributes as an object: keys sorted, and of a key said twice the last (both decoders keep the order sent).
    pub fn attrs(&mut self, attrs: &[(String, Any)]) {
        let mut sorted: std::collections::BTreeMap<&str, &Any> = std::collections::BTreeMap::new();
        for (key, value) in attrs {
            sorted.insert(key, value);
        }
        self.out.push('{');
        for (nth, (key, value)) in sorted.into_iter().enumerate() {
            if self.full() {
                self.marks.cut = true;
                break;
            }
            if nth > 0 {
                self.out.push(',');
            }
            self.text(key);
            self.out.push(':');
            self.any(value);
        }
        self.out.push('}');
    }
}

/// A double as written: as `serde_json` writes a finite one (shortest that reads back the same, `1.0` for one,
/// so never as an integer is), and NaN and the infinities as the strings OTLP's JSON sends them as.
pub fn double(number: f64) -> String {
    if number.is_nan() {
        "\"NaN\"".into()
    } else if number.is_infinite() {
        if number > 0.0 { "\"Infinity\"".into() } else { "\"-Infinity\"".into() }
    } else {
        serde_json::to_string(&number).unwrap_or_default()
    }
}

/// A double as an item carries it: a JSON number where it is finite, else the text it is written as.
pub fn double_value(number: f64) -> serde_json::Value {
    if number.is_finite() {
        serde_json::json!(number)
    } else {
        serde_json::Value::String(double(number).trim_matches('"').to_string())
    }
}

/// `text` cut to at most `most` bytes at a character's edge, with `…` after it where it was cut.
pub fn cut(text: &str, most: usize) -> (String, bool) {
    if text.len() <= most {
        return (text.to_string(), false);
    }
    let mut end = most.saturating_sub(CUT.len());
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    (format!("{}{CUT}", &text[..end]), true)
}

/// The SHA-256 of `parts`, each after its length (eight bytes, little-endian), as hex: no part's bytes can be read
/// as another's, and no separator is needed.
pub fn digest(parts: &[&[u8]]) -> String {
    let mut hasher = Sha256::new();
    for part in parts {
        hasher.update((part.len() as u64).to_le_bytes());
        hasher.update(part);
    }
    hex(&hasher.finalize())
}

/// Bytes as lower-case hex.
pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(char::from(DIGITS[usize::from(byte >> 4)]));
        out.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    out
}

/// The text value of an attribute named `key`, the last said: a string as it is, any other value as it is written.
pub fn said<'a>(attrs: &'a [(String, Any)], key: &str) -> Option<&'a Any> {
    attrs.iter().rev().find(|(name, _)| name == key).map(|(_, value)| value)
}
