//! A decision over a list: what is done for each of its items, one after
//! another, as one step of the run whose items are recorded as they go.
//!
//! A run decides at most [`crate::MOST_DECIDED`] things, and a column of a
//! thousand cards, or an issue with a hundred things said on it, is more
//! than that one at a time. Decided as a list, it is one decision: its step
//! goes through the items in order, each recorded as it is done, so that
//! stopped anywhere it is taken up at the item it was at, with nothing done
//! twice and nothing passed over. That is what a text's `for_each` step was,
//! and the runner does it the same way, so it is played as that was.
//!
//! Two shapes:
//!
//! * An action and a list of mappings: `{ "key": "due", "do": "emit",
//!   "with": { "topic": "stage.due" }, "each": [{ "card": "a" }, { "card":
//!   "b" }] }`. The action is done once for each, with what the item says
//!   said over `with`. What it gave is the list of what each gave.
//! * `each`, and a list of lists of decisions: `{ "key": "hear", "do":
//!   "each", "each": [[{ "key": "said", "do": "record.comment", "with": {…}
//!   }, { "key": "kept", "do": "record.update", "with": {…} }], …] }`. For
//!   each item, its decisions are done one after another, as a text's task
//!   over a list did; a key an item leaves out is passed over for that
//!   item. A key is the same action in every item. What it gave is, for
//!   each item, what each of its decisions gave, by key.
//!
//! What is done for one item cannot start, call, wait, stop or fail: those
//! are decisions of the run's own, each once.

use serde_json::{Map, Value, json};

use crate::read::{Decision, decision};
use crate::{MOST_EACH, Meta};

/// What may not be decided for each of a list.
const NOT_IN_A_LIST: &[&str] = &["start", "call", "wait", "stop", "fail", "each"];

/// The list `decided` is done for, read from what it said (`given`), or
/// the sentence that refuses it. Nothing where it said none.
pub(crate) fn listed(
    meta: &Meta,
    decided: &Decision,
    given: Option<&Value>,
    said: &dyn Fn() -> String,
) -> Result<Option<Vec<Value>>, String> {
    let key = &decided.key;
    let items = match given {
        None | Some(Value::Null) if decided.does == "each" => {
            return Err(format!("{}, and `{key}` is to do `each` of a list, and says no list", said()));
        }
        None | Some(Value::Null) => return Ok(None),
        Some(Value::Array(items)) => items,
        Some(_) => return Err(format!("{}, and the `each` of `{key}` is a list", said())),
    };
    if NOT_IN_A_LIST.contains(&decided.does.as_str()) && decided.does != "each" {
        return Err(format!(
            "{}, and `{key}` is to `{}` for each of a list, which is done once: what is done for each is an \
             action, `emit`, `set`, `keep`, `drop`, `measure` or `log`",
            said(),
            decided.does
        ));
    }
    if decided.does != "each" {
        if items.len() > MOST_EACH {
            return Err(too_many(said, key, items.len()));
        }
        if let Some(at) = items.iter().position(|item| !item.is_object()) {
            return Err(format!(
                "{}, and item {at} of the `each` of `{key}` is not a mapping of what is said over its `with`",
                said()
            ));
        }
        return Ok(Some(items.clone()));
    }
    if !decided.with.is_empty()
        || decided.device.is_some()
        || !decided.env.is_empty()
        || !decided.watch.is_empty()
    {
        return Err(format!(
            "{}, and `{key}` does `each` of a list of decisions, which say their own `with`: it says no `with`, \
             `device`, `env` or `watch` of its own",
            said()
        ));
    }
    // What each key was decided as in the first item it is in.
    let mut parts: Vec<Decision> = Vec::new();
    let mut count = 0;
    let mut read = Vec::with_capacity(items.len());
    for (at, item) in items.iter().enumerate() {
        let Value::Array(decisions) = item else {
            return Err(format!(
                "{}, and item {at} of the `each` of `{key}` is not a list of decisions",
                said()
            ));
        };
        count += decisions.len();
        if count > MOST_EACH {
            return Err(too_many(said, key, count));
        }
        let mut keys = Vec::new();
        let mut written = Vec::with_capacity(decisions.len());
        for one in decisions {
            let part = decision(meta, one, said)?;
            let named = &part.key;
            if !named.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
                return Err(format!(
                    "{}, and `{named}`, done for each of `{key}`, is to be a word of letters, digits, `-` and `_`",
                    said()
                ));
            }
            if NOT_IN_A_LIST.contains(&part.does.as_str())
                || part.each.is_some()
                || part.device.is_some()
                || !part.env.is_empty()
                || !part.watch.is_empty()
            {
                return Err(format!(
                    "{}, and `{named}`, done for each of `{key}`, is an action with its `with`, `must` and \
                     `timeout`, and no more: no `each`, `device`, `env` or `watch`, and not `{}`",
                    said(),
                    part.does
                ));
            }
            if keys.contains(named) {
                return Err(format!("{}, and item {at} of `{key}` decides `{named}` twice", said()));
            }
            keys.push(named.clone());
            match parts.iter().find(|before| before.key == *named) {
                Some(before)
                    if (&before.does, before.must, &before.timeout)
                        != (&part.does, part.must, &part.timeout) =>
                {
                    return Err(format!(
                        "{}, and `{named}` is done for each of `{key}` as `{}` in one item and `{}` in another: a \
                         key is the same action, `must` and `timeout` in every item",
                        said(),
                        before.does,
                        part.does
                    ));
                }
                Some(_) => {}
                None => parts.push(Decision { with: Map::new(), ..part.clone() }),
            }
            written.push(serde_json::to_value(&part).unwrap_or(Value::Null));
        }
        read.push(Value::Array(written));
    }
    Ok(Some(read))
}

fn too_many(said: &dyn Fn() -> String, key: &str, count: usize) -> String {
    format!(
        "{}, and `{key}` would do {count} things for each of its list, and at most {MOST_EACH} are",
        said()
    )
}

/// What each item of `decided` is done with, in order: for an action, its
/// `with` with the item said over it; for `each`, each key the item
/// decides with `{ "with": … }`, and nothing for a key it leaves out.
/// Nothing, for a decision done once.
pub fn items(decided: &Decision) -> Option<Vec<Value>> {
    let each = decided.each.as_ref()?;
    if decided.does != "each" {
        let said_over = |item: &Value| {
            let mut with = decided.with.clone();
            if let Value::Object(item) = item {
                with.extend(item.clone());
            }
            Value::Object(with)
        };
        return Some(each.iter().map(said_over).collect());
    }
    let item = |decisions: &Value| {
        let mut by_key = Map::new();
        for one in decisions.as_array().into_iter().flatten() {
            let Some(key) = one.get("key").and_then(Value::as_str) else { continue };
            let with = one.get("with").cloned().unwrap_or(Value::Object(Map::new()));
            by_key.insert(key.to_string(), json!({ "with": with }));
        }
        Value::Object(by_key)
    };
    Some(each.iter().map(item).collect())
}

/// For `each`, the decisions done for an item, each key once in the order
/// they first come, as decided but for their `with` (each item's own).
/// Nothing, for an action done for each of a list.
pub fn parts(decided: &Decision) -> Vec<Decision> {
    if decided.does != "each" {
        return Vec::new();
    }
    let mut parts: Vec<Decision> = Vec::new();
    for one in decided.each.iter().flatten().flat_map(|item| item.as_array().into_iter().flatten()) {
        let Ok(part) = serde_json::from_value::<Decision>(one.clone()) else { continue };
        if !parts.iter().any(|before| before.key == part.key) {
            parts.push(Decision { with: Map::new(), ..part });
        }
    }
    parts
}
