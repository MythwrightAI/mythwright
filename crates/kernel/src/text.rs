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

/// Of bytes read out of a longer text, the part `(from, upto)` that is
/// whole: it ends where a letter of UTF-8 ends, so that what is read on
/// from there begins with a whole one; and, where the bytes begin with
/// one read from before the part (`before`), it begins after the first
/// line's end among them, a line whole where one begins in it, else after
/// that byte. It never begins inside a letter.
pub fn whole_part(bytes: &[u8], before: bool) -> (usize, usize) {
    let follows = |byte: u8| (0x80..0xC0).contains(&byte);
    let mut from = match (before, bytes.iter().position(|byte| *byte == b'\n')) {
        (false, _) => 0,
        (true, Some(end)) => end + 1,
        (true, None) => 1.min(bytes.len()),
    };
    let begun = from;
    while from < bytes.len() && from - begun < 3 && follows(bytes[from]) {
        from += 1;
    }
    let mut upto = bytes.len();
    // The last letter's first byte, at most three bytes back, and how many it says it is.
    let mut at = bytes.len();
    while at > from && bytes.len() - at < 3 && follows(bytes[at - 1]) {
        at -= 1;
    }
    if at > from {
        let width = match bytes[at - 1] {
            lead if lead >= 0xF0 => 4,
            lead if lead >= 0xE0 => 3,
            lead if lead >= 0xC0 => 2,
            _ => 1,
        };
        if bytes.len() - (at - 1) < width {
            upto = at - 1;
        }
    }
    (from, upto.max(from))
}

/// The first line of `text` that says anything, without the marks a Markdown line begins with (`#`, `-`, `*`, `>`),
/// cut to `most` letters with `…` where it is longer: what a list says a long text is about. Nothing where it says
/// nothing.
pub fn first_line(text: &str, most: usize) -> Option<String> {
    let line = text
        .lines()
        .map(|line| {
            line.trim_start_matches(|c: char| c.is_whitespace() || matches!(c, '#' | '-' | '*' | '>')).trim()
        })
        .find(|line| !line.is_empty())?;
    if line.chars().count() <= most {
        return Some(line.to_string());
    }
    let cut: String = line.chars().take(most.saturating_sub(1)).collect();
    Some(format!("{}…", cut.trim_end()))
}

/// A list written as a field assignment. Plain record ids still go to
/// the daemon as one line, where it splits and checks them.
pub fn field_list(name: &str, value: &str, kind: &str, literal: bool) -> Result<Value, String> {
    if literal {
        return Ok(Value::Array(vec![Value::from(value)]));
    }
    if let Some(rest) = value.trim_start().strip_prefix('[') {
        // A bracketed word like [draft] is still a word. Once the first
        // item looks like JSON, never fall back to splitting broken JSON.
        let rest = rest.trim_start();
        let first = rest.split([',', ']', ' ', '\t', '\r', '\n']).next().unwrap_or_default();
        if rest.is_empty()
            || rest.starts_with(['"', '[', '{', ']', ','])
            || matches!(first, "true" | "false" | "null")
            || (first.starts_with(|c: char| c.is_ascii_digit() || c == '-') && first.parse::<f64>().is_ok())
        {
            if let Ok(items) = serde_json::from_str::<Vec<Value>>(value.trim())
                && items.iter().all(|item| !item.is_array() && !item.is_object())
            {
                return Ok(Value::Array(items));
            }
            return Err(format!(
                "Give `{name}` as words between commas or a JSON array of plain values, as in `{name}=/a,/b` or `{name}=[\"/a\",\"/b\"]`."
            ));
        }
    }
    if kind == "records" {
        return Ok(Value::from(value));
    }
    Ok(Value::Array(
        value.split(',').map(str::trim).filter(|item| !item.is_empty()).map(Value::from).collect(),
    ))
}
