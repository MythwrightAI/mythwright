//! A field of what was sent in a request's body, as words.

use serde_json::Value;

use crate::Error;

/// The words of the field `key`, where it holds any: nothing for a field
/// that is missing, is not words, or is empty.
pub fn text<'a>(body: &'a Value, key: &str) -> Option<&'a str> {
    body.get(key).and_then(Value::as_str).filter(|text| !text.is_empty())
}

/// The same, where it must be there: a sentence naming it where it is not.
pub fn required<'a>(body: &'a Value, key: &str) -> Result<&'a str, Error> {
    text(body, key).ok_or_else(|| Error::invalid(format!("`{key}` is needed")))
}
