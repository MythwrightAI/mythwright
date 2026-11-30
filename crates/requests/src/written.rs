//! What a saved request says, checked as it is kept and read as it is
//! sent: functions of plain values, with their cases in the suite's
//! `written.rs`.
//!
//! A request goes to this factory's own API and nowhere else: its path
//! begins `/api/`. Who it is sent as is said by whom it is sent as, never
//! by a token in it, so a header that would carry one is refused, kept or
//! sent.

use environments::filled::as_if_filled;
use kernel::{Error, Result};
use serde_json::Value;

/// The methods a request is sent with.
pub const METHODS: &[&str] = &["GET", "POST", "PUT", "PATCH", "DELETE"];

/// The headers a request may not say: who it is from is whom it is sent
/// as, and where it goes is this factory.
pub const NOT_SAID: &[&str] = &["authorization", "cookie", "proxy-authorization", "host", "content-length"];

/// Whether a method sends a body.
pub fn sends_body(method: &str) -> bool {
    method != "GET" && method != "DELETE"
}

/// Refuses a method that is none the API answers.
pub fn method(said: &str) -> Result<String> {
    let method = said.trim().to_ascii_uppercase();
    match METHODS.contains(&method.as_str()) {
        true => Ok(method),
        false => Err(Error::invalid(format!(
            "`{said}` is no method the API answers: one of {}",
            METHODS.join(", ")
        ))),
    }
}

/// Refuses a path that is not one of this factory's API, or that says
/// more than a path (a query, which is its own field, or an address).
pub fn path(said: &str) -> Result<()> {
    let wrong = |why: &str| {
        Error::invalid(format!(
            "`{said}` {why}: a saved request is sent to this factory's own API, by a path that begins `/api/`, \
             as `/api/records/{{{{card}}}}`"
        ))
    };
    if !said.starts_with("/api/") {
        return Err(wrong("is not a path of the API"));
    }
    if said.contains('?') || said.contains('#') {
        return Err(wrong("says a query or a fragment, and the query is a field of its own"));
    }
    if said.chars().any(|letter| letter.is_whitespace() || letter.is_control()) || said.contains("/../") {
        return Err(wrong("is not a path as it is sent"));
    }
    Ok(())
}

/// Each parameter of a query as it is kept, a line `name=value`: what
/// is not written as one is refused, a line of nothing is passed over.
pub fn query(said: &str) -> Result<Vec<(String, String)>> {
    let mut read = Vec::new();
    for line in said.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let (name, value) = line.split_once('=').unwrap_or((line, ""));
        if name.trim().is_empty() {
            return Err(Error::invalid(format!(
                "`{line}` is no parameter of a query: write one a line, as `status=ready`"
            )));
        }
        read.push((name.trim().to_string(), value.to_string()));
    }
    Ok(read)
}

/// Each header as it is kept, a line `Name: value`: what is not written
/// as one, and one that would say who it is from or where it goes, is
/// refused.
pub fn headers(said: &str) -> Result<Vec<(String, String)>> {
    let mut read = Vec::new();
    for line in said.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let Some((name, value)) = line.split_once(':') else {
            return Err(Error::invalid(format!(
                "`{line}` is no header: write one a line, as `Accept: text/plain`"
            )));
        };
        let name = name.trim();
        let token = !name.is_empty()
            && name
                .chars()
                .all(|letter| letter.is_ascii_alphanumeric() || "!#$%&'*+-.^_`|~".contains(letter));
        if !token {
            return Err(Error::invalid(format!("`{name}` cannot be a header's name")));
        }
        if NOT_SAID.contains(&name.to_ascii_lowercase().as_str()) {
            return Err(Error::invalid(format!(
                "a saved request says no `{name}`: it is sent as whoever sends it, or as a key of theirs by its \
                 id (`as`), and never with a token or a cookie in it"
            )));
        }
        read.push((name.to_string(), value.trim().to_string()));
    }
    Ok(read)
}

/// Refuses a body that is not JSON once each `{{name}}` in it is filled.
pub fn body(said: &str) -> Result<()> {
    if said.trim().is_empty() {
        return Ok(());
    }
    serde_json::from_str::<Value>(&as_if_filled(said)).map(|_| ()).map_err(|err| {
        Error::invalid(format!(
            "the body is not JSON once each `{{{{name}}}}` in it is filled ({err}): write it as `{{\"title\": \
             \"{{{{title}}}}\"}}`"
        ))
    })
}

/// A value written into a path as one is sent: each letter a path does
/// not take as it is, percent-encoded, and `/` kept, since a value may be
/// the rest of a path.
pub fn in_path(value: &str) -> String {
    encoded(value, |letter| letter == b'/')
}

/// A name or value of a query as one is sent, every letter but those a
/// query takes as they are percent-encoded.
pub fn in_query(value: &str) -> String {
    encoded(value, |_| false)
}

fn encoded(value: &str, kept: impl Fn(u8) -> bool) -> String {
    let mut written = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) || kept(byte) {
            written.push(byte as char);
        } else {
            written.push_str(&format!("%{byte:02X}"));
        }
    }
    written
}

/// What an answer is called: its status with its words, `200 OK`.
pub fn called(status: u16) -> String {
    let words = axum::http::StatusCode::from_u16(status).ok().and_then(|code| code.canonical_reason());
    match words {
        Some(words) => format!("{status} {words}"),
        None => status.to_string(),
    }
}

/// `text` cut to at most `most` bytes where a letter ends, and whether it was.
pub fn cut(text: &str, most: usize) -> (&str, bool) {
    if text.len() <= most {
        return (text, false);
    }
    let mut end = most;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    (&text[..end], true)
}
