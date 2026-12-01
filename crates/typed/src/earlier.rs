//! The earlier text of a record's long fields, as a wiki's page keeps
//! its revisions: what a change of a field of words (`text`, `document`)
//! held before it, kept in the write of the change, under the number of
//! the event that said it (`studio::earlier`), which is the number of the
//! line of the record's history that says the change. So a line that says
//! only that the body changed is a press away from what it said before,
//! and from what it said after: the earlier text the next change of the
//! field kept, or the text it holds now where nothing changed it since.
//!
//! Which fields are kept, and what a field held at a line, are functions
//! of plain values, with their cases (`earlier.rs` in the studio suite).

use serde_json::{Map, Value, json};

use crate::fields::Field;

/// What an event of a change says of the fields whose earlier text was
/// kept with it, by name.
pub const KEY: &str = "earlier";

/// The kinds of field whose earlier values are kept: words.
pub const KINDS: &[&str] = &["text", "document"];

/// A field's value as the words it is kept as: nothing for no value.
pub fn words(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(text)) => text.clone(),
        Some(other) => other.to_string(),
    }
}

/// The fields of a table (`fields`) among `changed` whose earlier text a change
/// from `before` to `after` keeps, each with what it held before: a field
/// of words that is not kept for itself (`quiet`) and now says something
/// else. Nothing for a record made, which had nothing before.
pub fn kept(
    fields: &[Field],
    changed: &[&str],
    before: Option<&Map<String, Value>>,
    after: &Map<String, Value>,
) -> Vec<(String, String)> {
    let Some(before) = before else { return Vec::new() };
    let mut kept = Vec::new();
    for name in changed {
        let Some(field) = fields.iter().find(|field| field.name == *name) else { continue };
        if field.quiet || !KINDS.contains(&field.kind.as_str()) {
            continue;
        }
        let (was, now) = (words(before.get(*name)), words(after.get(*name)));
        if was != now && !kept.iter().any(|(one, _): &(String, String)| one == name) {
            kept.push((name.to_string(), was));
        }
    }
    kept
}

/// What a field said before and after the change kept at `seq`, from
/// what was kept of it (`kept`: each change's number and what the field
/// held before it, in any order) and what it holds `now`: after is what
/// the next change kept as before, or what it holds now. Nothing where
/// nothing was kept at `seq`.
pub fn then(kept: &[(u64, String)], seq: u64, now: &str) -> Option<(String, String)> {
    let was = kept.iter().find(|(at, _)| *at == seq)?.1.clone();
    let next = kept.iter().filter(|(at, _)| *at > seq).min_by_key(|(at, _)| *at);
    Some((was, next.map_or_else(|| now.to_string(), |(_, text)| text.clone())))
}

/// The fields a change's event says it changed, by name.
pub fn changed(data: &Value) -> Vec<&str> {
    data.get("changed").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect()
}

/// What each field whose earlier text was kept at `seq` said before and
/// after that change, `{ field, was, now }` in the order of their names,
/// from everything kept of the record (`kept`: field, number, what it
/// held before) and what it holds `now`.
pub fn at(kept: &[(String, u64, String)], seq: u64, now: &Map<String, Value>) -> Vec<Value> {
    let mut fields: Vec<&str> =
        kept.iter().filter(|(_, at, _)| *at == seq).map(|(field, ..)| field.as_str()).collect();
    fields.sort_unstable();
    fields.dedup();
    fields
        .into_iter()
        .filter_map(|field| {
            let of: Vec<(u64, String)> =
                kept.iter().filter(|(one, ..)| one == field).map(|(_, at, was)| (*at, was.clone())).collect();
            let (was, after) = then(&of, seq, &words(now.get(field)))?;
            Some(json!({ "field": field, "was": was, "now": after }))
        })
        .collect()
}
