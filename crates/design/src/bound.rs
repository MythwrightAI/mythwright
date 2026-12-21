//! What a site draws from a project's tables. A node that says `repeat`
//! is drawn once for each record of a table, and a page whose `data` says
//! a table draws one record of it: the one its route's param names (by the
//! field `by`), or the first. Either may say a `filter` (each field the
//! value it is to be), a `sort` (a field, `-` first for the other way) and
//! a `limit`. Text, a picture's address and words, and a link, say a
//! field of the record they are drawn for as `{{title}}` ([`fill`]).
//!
//! Which records there are is never read here: whoever draws asks the
//! project's tables as the reader, as the API would, and hands over only
//! what they may read. Held to the client's (the classic client's `src/designbound.ts`) by
//! the cases of `designsitecases.json`.

use std::cmp::Ordering;

use serde_json::{Map, Value};

use crate::tokens::listed;

/// What `data` and `repeat` say.
pub const SAID: &[&str] = &["table", "filter", "sort", "limit", "by"];
/// The most records one node is repeated for.
pub const MOST: u64 = 1000;

/// What a node or a page draws from a table, as it says it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Data {
    pub table: String,
    pub filter: Map<String, Value>,
    /// The field sorted by, and whether the other way (`-`).
    pub sort: Option<(String, bool)>,
    pub limit: Option<u64>,
    /// The field the route's param is matched against.
    pub by: Option<String>,
}

/// Whether `text` names a field: letters, digits, `-` and `_`.
fn is_field(text: &str) -> bool {
    crate::values::is_name(text)
}

/// What `value` says of a table, said by `who` (`` `posts` `` or `The page
/// `/blog``) as its `key`, or the first reason it does not: `by` only where
/// `with_by` (a page's), since a repeated node has no route.
pub fn data_checked(who: &str, key: &str, value: &Value, with_by: bool) -> Result<Data, String> {
    let said = if with_by { SAID } else { &SAID[..4] };
    let wrong = || {
        format!(
            "{who}'s `{key}` is a mapping with the `table` it is drawn from, and its {}.",
            listed(&said[1..], "and")
        )
    };
    let map = value.as_object().ok_or_else(wrong)?;
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort();
    if let Some(other) = keys.iter().find(|one| !said.contains(&one.as_str())) {
        return Err(format!(
            "{who}'s `{key}` says `{other}`, which it does not: it says {}.",
            listed(said, "and")
        ));
    }
    let table = map.get("table").ok_or_else(wrong)?;
    let table = match table.as_str() {
        Some(table) if crate::component::is_name(table) => table.to_string(),
        _ => {
            return Err(format!(
                "{who} is drawn from `{}`, which is no table's name: a table is called by small letters, digits and `-`.",
                crate::values::shown(table)
            ));
        }
    };
    let mut data = Data { table, ..Data::default() };
    if let Some(filter) = map.get("filter") {
        let filter = filter
            .as_object()
            .ok_or_else(|| format!("{who}'s `filter` is a mapping of fields to the value each is to be."))?;
        let mut fields: Vec<&String> = filter.keys().collect();
        fields.sort();
        for field in fields {
            if !is_field(field) {
                return Err(format!("{who} is filtered by `{field}`, which is no field's name."));
            }
            if matches!(filter[field.as_str()], Value::Array(_) | Value::Object(_)) {
                return Err(format!(
                    "{who} is filtered by `{field}` being {}: a field is filtered by text, a number, `true` or `false`.",
                    crate::values::kind_of(&filter[field.as_str()])
                ));
            }
        }
        data.filter = filter.clone();
    }
    if let Some(sort) = map.get("sort") {
        let text = sort.as_str().unwrap_or_default();
        let (field, back) = match text.strip_prefix('-') {
            Some(field) => (field, true),
            None => (text, false),
        };
        if !is_field(field) {
            return Err(format!(
                "{who} is sorted by `{}`, which is no field: write a field's name, or `-` and its name to sort the other way.",
                crate::values::shown(sort)
            ));
        }
        data.sort = Some((field.to_string(), back));
    }
    if let Some(limit) = map.get("limit") {
        let fine = limit.as_u64().filter(|n| (1..=MOST).contains(n));
        data.limit =
            Some(fine.ok_or_else(|| format!("{who}'s `limit` is a whole number from 1 to {MOST}."))?);
    }
    if let Some(by) = map.get("by") {
        match by.as_str() {
            Some(by) if is_field(by) => data.by = Some(by.to_string()),
            _ => {
                return Err(format!(
                    "{who} picks its record by `{}`, which is no field's name.",
                    crate::values::shown(by)
                ));
            }
        }
    }
    Ok(data)
}

/// A field's value as text, as it is drawn: text as it is, a number as it
/// is written, `true` and `false`, a list its items joined by `, `, and
/// nothing for what is not there.
pub fn text_of(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(text)) => text.clone(),
        Some(Value::Array(items)) => {
            items.iter().map(|item| text_of(Some(item))).collect::<Vec<_>>().join(", ")
        }
        Some(Value::Object(map)) => {
            // An attachment, a link or a person: what it is called.
            ["name", "title", "path", "url"]
                .iter()
                .find_map(|key| map.get(*key)?.as_str())
                .unwrap_or("")
                .to_string()
        }
        Some(other) => other.to_string(),
    }
}

/// `text` with each `{{field}}` in it the field of `record`, as text:
/// unchanged where there is no record, since then it is a design being drawn.
pub fn fill(text: &str, record: Option<&Map<String, Value>>) -> String {
    let Some(record) = record else { return text.to_string() };
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        match after.find("}}") {
            Some(end) if is_field(after[..end].trim()) => {
                out.push_str(&text_of(record.get(after[..end].trim())));
                rest = &after[end + 2..];
            }
            _ => {
                out.push_str("{{");
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Whether a record's field is what a filter asks it to be: as itself, or as text.
fn equal(value: Option<&Value>, wanted: &Value) -> bool {
    value == Some(wanted) || (wanted.is_string() && text_of(value) == text_of(Some(wanted)))
}

/// How two values of a field are ordered: numbers as numbers, the rest as
/// their text; what is not there last.
fn ordered(a: Option<&Value>, b: Option<&Value>) -> Ordering {
    let missing = |value: Option<&Value>| value.is_none_or(Value::is_null);
    match (missing(a), missing(b)) {
        (true, true) => return Ordering::Equal,
        (true, false) => return Ordering::Greater,
        (false, true) => return Ordering::Less,
        _ => {}
    }
    match (a.and_then(Value::as_f64), b.and_then(Value::as_f64)) {
        (Some(a), Some(b)) => a.partial_cmp(&b).unwrap_or(Ordering::Equal),
        _ => text_of(a).cmp(&text_of(b)),
    }
}

/// The records `data` draws of `records` (those of its table, in the order
/// they were made): filtered, sorted (two that are the same kept in their
/// order) and cut to its limit.
pub fn chosen<'a>(data: &Data, records: &'a [Map<String, Value>]) -> Vec<&'a Map<String, Value>> {
    let mut kept: Vec<&Map<String, Value>> = records
        .iter()
        .filter(|record| data.filter.iter().all(|(field, wanted)| equal(record.get(field), wanted)))
        .collect();
    if let Some((field, back)) = &data.sort {
        kept.sort_by(|a, b| {
            let order = ordered(a.get(field), b.get(field));
            // What is not there stays last whichever way.
            let missing = a.get(field).is_none_or(Value::is_null) || b.get(field).is_none_or(Value::is_null);
            if *back && !missing { order.reverse() } else { order }
        });
    }
    if let Some(limit) = data.limit {
        kept.truncate(limit as usize);
    }
    kept
}

/// The record a page draws: of those it draws, the one whose `by` field is
/// `param` where it is picked by one, else the first.
pub fn picked<'a>(
    data: &Data,
    records: &'a [Map<String, Value>],
    param: Option<&str>,
) -> Option<&'a Map<String, Value>> {
    let chosen = chosen(&Data { limit: None, ..data.clone() }, records);
    match (&data.by, param) {
        (Some(by), Some(param)) => chosen.into_iter().find(|record| text_of(record.get(by)) == param),
        _ => chosen.into_iter().next(),
    }
}
