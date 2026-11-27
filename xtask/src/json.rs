//! A JSON value read from text, for what the daemon's command line
//! answers when asked for `--json`: the tooling is the standard library
//! and nothing else, and reads only what it was handed back.
//!
//! It reads what the format allows and nothing more lenient; numbers are
//! kept as `f64`, which is all a count or an id here needs.

use std::collections::BTreeMap;

/// A value as the text said it.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

static NULL: Json = Json::Null;

impl Json {
    /// Reads a whole text as one value, with nothing but space after it.
    pub fn read(text: &str) -> Result<Json, String> {
        let mut at = Reader { text: text.as_bytes(), at: 0 };
        let value = at.value()?;
        at.space();
        if at.at != at.text.len() {
            return Err(format!("more after the value, at byte {}", at.at));
        }
        Ok(value)
    }

    /// What an object holds under `key`; null where it is no object or
    /// holds nothing there.
    pub fn get(&self, key: &str) -> &Json {
        match self {
            Json::Object(fields) => fields.get(key).unwrap_or(&NULL),
            _ => &NULL,
        }
    }

    pub fn text(&self) -> Option<&str> {
        if let Json::Text(text) = self { Some(text) } else { None }
    }

    pub fn number(&self) -> Option<f64> {
        if let Json::Number(number) = self { Some(*number) } else { None }
    }

    /// The values of a list; none where it is no list.
    pub fn list(&self) -> &[Json] {
        if let Json::List(values) = self { values } else { &[] }
    }
}

/// The value written back as JSON, as it was read.
impl std::fmt::Display for Json {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Json::Null => out.write_str("null"),
            Json::Bool(yes) => write!(out, "{yes}"),
            Json::Number(number) if number.is_finite() => write!(out, "{number}"),
            Json::Number(_) => out.write_str("null"),
            Json::Text(text) => out.write_str(&quoted(text)),
            Json::List(values) => {
                out.write_str("[")?;
                for (n, value) in values.iter().enumerate() {
                    if n > 0 {
                        out.write_str(",")?;
                    }
                    write!(out, "{value}")?;
                }
                out.write_str("]")
            }
            Json::Object(fields) => {
                out.write_str("{")?;
                for (n, (key, value)) in fields.iter().enumerate() {
                    if n > 0 {
                        out.write_str(",")?;
                    }
                    write!(out, "{}:{value}", quoted(key))?;
                }
                out.write_str("}")
            }
        }
    }
}

struct Reader<'a> {
    text: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn space(&mut self) {
        while self.text.get(self.at).is_some_and(|b| b.is_ascii_whitespace()) {
            self.at += 1;
        }
    }

    fn word(&mut self, word: &str, value: Json) -> Result<Json, String> {
        if self.text[self.at..].starts_with(word.as_bytes()) {
            self.at += word.len();
            Ok(value)
        } else {
            Err(format!("not a value at byte {}", self.at))
        }
    }

    fn value(&mut self) -> Result<Json, String> {
        self.space();
        match self.text.get(self.at) {
            None => Err("the text ended where a value was to be".to_string()),
            Some(b'n') => self.word("null", Json::Null),
            Some(b't') => self.word("true", Json::Bool(true)),
            Some(b'f') => self.word("false", Json::Bool(false)),
            Some(b'"') => self.string().map(Json::Text),
            Some(b'[') => {
                self.at += 1;
                let mut values = Vec::new();
                self.space();
                if self.text.get(self.at) == Some(&b']') {
                    self.at += 1;
                    return Ok(Json::List(values));
                }
                loop {
                    values.push(self.value()?);
                    self.space();
                    match self.text.get(self.at) {
                        Some(b',') => self.at += 1,
                        Some(b']') => {
                            self.at += 1;
                            return Ok(Json::List(values));
                        }
                        _ => return Err(format!("a list not closed, at byte {}", self.at)),
                    }
                }
            }
            Some(b'{') => {
                self.at += 1;
                let mut fields = BTreeMap::new();
                self.space();
                if self.text.get(self.at) == Some(&b'}') {
                    self.at += 1;
                    return Ok(Json::Object(fields));
                }
                loop {
                    self.space();
                    if self.text.get(self.at) != Some(&b'"') {
                        return Err(format!("a key that is not a string, at byte {}", self.at));
                    }
                    let key = self.string()?;
                    self.space();
                    if self.text.get(self.at) != Some(&b':') {
                        return Err(format!("a key with no `:` after it, at byte {}", self.at));
                    }
                    self.at += 1;
                    fields.insert(key, self.value()?);
                    self.space();
                    match self.text.get(self.at) {
                        Some(b',') => self.at += 1,
                        Some(b'}') => {
                            self.at += 1;
                            return Ok(Json::Object(fields));
                        }
                        _ => return Err(format!("an object not closed, at byte {}", self.at)),
                    }
                }
            }
            Some(_) => self.number(),
        }
    }

    fn number(&mut self) -> Result<Json, String> {
        let from = self.at;
        while self.text.get(self.at).is_some_and(|b| b.is_ascii_digit() || b"+-.eE".contains(b)) {
            self.at += 1;
        }
        let said = std::str::from_utf8(&self.text[from..self.at]).unwrap_or_default();
        said.parse().map(Json::Number).map_err(|_| format!("not a value at byte {from}"))
    }

    fn string(&mut self) -> Result<String, String> {
        self.at += 1;
        let mut out = Vec::new();
        loop {
            let Some(&byte) = self.text.get(self.at) else {
                return Err("a string not closed".to_string());
            };
            self.at += 1;
            match byte {
                b'"' => return String::from_utf8(out).map_err(|_| "a string that is not UTF-8".to_string()),
                b'\\' => {
                    let Some(&escaped) = self.text.get(self.at) else {
                        return Err("a string not closed".to_string());
                    };
                    self.at += 1;
                    let plain = match escaped {
                        b'n' => '\n',
                        b't' => '\t',
                        b'r' => '\r',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'u' => self.unicode()?,
                        other => char::from(other),
                    };
                    let mut buffer = [0; 4];
                    out.extend_from_slice(plain.encode_utf8(&mut buffer).as_bytes());
                }
                other => out.push(other),
            }
        }
    }

    /// Four hex digits.
    fn four(&mut self) -> Result<u32, String> {
        let hex = self.text.get(self.at..self.at + 4).ok_or("a `\\u` cut short")?;
        self.at += 4;
        u32::from_str_radix(std::str::from_utf8(hex).unwrap_or_default(), 16)
            .map_err(|_| "a `\\u` not hex".to_string())
    }

    /// The four hex digits after `\u`, and a second four where the first
    /// are half of a pair.
    fn unicode(&mut self) -> Result<char, String> {
        let first = self.four()?;
        if (0xd800..0xdc00).contains(&first) && self.text[self.at..].starts_with(b"\\u") {
            self.at += 2;
            let second = self.four()?;
            let joined = 0x10000 + ((first - 0xd800) << 10) + (second.wrapping_sub(0xdc00) & 0x3ff);
            return Ok(char::from_u32(joined).unwrap_or('\u{fffd}'));
        }
        Ok(char::from_u32(first).unwrap_or('\u{fffd}'))
    }
}

/// A text written as a JSON string, quotes and all.
pub fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for letter in text.chars() {
        match letter {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other if (other as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", other as u32)),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}
