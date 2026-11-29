//! What a value is as text: how one is said where words are put together
//! (`display`), a name made of somebody's words (`slug`), whether a value
//! counts as something (`truthy`), and a short stable name for a text's
//! exact words (`revision`).

use serde_json::Value;

/// How a value appears when spliced into text: a text as it is, nothing
/// as nothing, anything else as JSON.
pub fn display(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

/// Lowercase ASCII words joined by single dashes: `Corner Shop!` becomes
/// `corner-shop`.
pub fn slug(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

/// `null`, `false`, `0`, `""`, `[]` and `{}` are false; everything else is true.
pub fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|n| n != 0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
    }
}

/// A short, stable name for this exact text: two definitions with the same
/// revision are the same words.
pub fn revision(source: &str) -> String {
    // FNV-1a: tiny, dependency-free and stable across builds, which is all a
    // revision id needs. It is not a security boundary.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in source.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// What a run's instance is named by, without the version a behaviour's
/// instance is named with (`std/review@12` is `std/review`): what a person
/// knows it by.
pub fn unversioned(name: &str) -> &str {
    name.split_once('@').map_or(name, |(name, _)| name)
}
