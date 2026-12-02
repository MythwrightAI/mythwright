//! What a decision may say beside its action, as a text's step could:
//! what is done as its step starts, goes well, fails, runs out of time
//! and ends (each a list of entries, `{ "do", "with", "when" }`), how it
//! is tried again where it fails (`retry`), the rules that watch it as it
//! runs, and the few words of its own (`again`, `when`, `measure`, `code`,
//! `description`, `holes`). And the same entries as a behaviour's meta
//! says them, done as a run of it goes well, fails or ends, as its
//! instance stops, and as it is carried over.
//!
//! Each is read here, or refused with a sentence. What an entry's `with`
//! and `when` say is filled and asked as it is done, by the runner, from
//! the step (`${self.error}`) and its run (`${params.x}`, `${state.n}`),
//! as a text's were: so an answer stays a decision of what to do, and
//! what it comes to is worked out where it is done.

use serde_json::{Map, Value};

use crate::Meta;

/// The lists of what is done around a decision's step, by name.
pub const AROUND: &[&str] = &["on_start", "on_success", "on_fail", "on_timeout", "on_finish"];

/// The words by which an entry done as a step fails, or runs out of time,
/// says what becomes of it: tried again, let fail, or failed.
pub const DECIDES: &[&str] = &["retry", "continue", "fail"];

/// Reads a list of entries called `list` (of the decision `key`, or of the
/// meta where `key` is empty): each a mapping of an action it may do,
/// what it is done with, and when. `decides` says one of [`DECIDES`] may
/// be one.
pub fn entries(
    meta: &Meta,
    list: &str,
    key: &str,
    given: Option<&Value>,
    decides: bool,
    said: &dyn Fn() -> String,
) -> Result<Vec<Value>, String> {
    let of = match key.is_empty() {
        true => format!("the meta's `{list}`"),
        false => format!("the `{list}` of `{key}`"),
    };
    let items = match given {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Array(items)) => items,
        Some(_) => return Err(format!("{}, and {of} is a list of what is done", said())),
    };
    items.iter().map(|item| entry(meta, &of, item, decides, said)).collect()
}

fn entry(
    meta: &Meta,
    of: &str,
    item: &Value,
    decides: bool,
    said: &dyn Fn() -> String,
) -> Result<Value, String> {
    let wrong = |why: &str| format!("{}, and each entry of {of} is {why}", said());
    let Value::Object(fields) = item else {
        return Err(wrong("a mapping of `do`, `with` and `when`"));
    };
    if let Some(other) = fields.keys().find(|key| !["do", "with", "when"].contains(&key.as_str())) {
        return Err(wrong(&format!("`do`, `with` and `when`, never `{other}`")));
    }
    let Some(Value::String(does)) = fields.get("do") else {
        return Err(wrong("an action to `do`"));
    };
    let decided = decides && DECIDES.contains(&does.as_str());
    if !decided && !crate::read::OWN.contains(&does.as_str()) && !meta.does.iter().any(|one| one == does) {
        return Err(wrong(&format!("one of what `{}` may decide, and `{does}` is not", meta.name)));
    }
    if !matches!(fields.get("with"), None | Some(Value::Null) | Some(Value::Object(_))) {
        return Err(wrong("done `with` a mapping"));
    }
    if !matches!(fields.get("when"), None | Some(Value::Null) | Some(Value::String(_))) {
        return Err(wrong("done `when` a condition holds, written as text"));
    }
    Ok(item.clone())
}

/// Reads how a decision's step is tried again where it fails: `{ "max":
/// 3, "backoff": "10s", "factor": 2, "max_backoff": "1m" }`, as a text's
/// `retry` was (how many more tries, how long before the first of them,
/// by how much each wait grows, and the longest wait).
pub fn retry(key: &str, given: Option<&Value>, said: &dyn Fn() -> String) -> Result<Option<Value>, String> {
    let wrong = || {
        format!(
            "{}, and the `retry` of `{key}` is `{{ \"max\": 3, \"backoff\": \"10s\", \"factor\": 2, \"max_backoff\": \"1m\" }}`: \
             how many more tries, the first wait, how much each wait grows, and the longest",
            said()
        )
    };
    let fields = match given {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::Object(fields)) => fields,
        Some(_) => return Err(wrong()),
    };
    let durations = ["backoff", "max_backoff"].iter().all(|name| match fields.get(*name) {
        None => true,
        Some(Value::String(took)) => crate::read::is_duration(took),
        Some(_) => false,
    });
    let numbers = fields.get("max").is_some_and(Value::is_u64)
        && fields.get("factor").is_none_or(|factor| factor.as_f64().is_some_and(|factor| factor >= 1.0));
    let known =
        fields.keys().all(|name| ["max", "backoff", "factor", "max_backoff"].contains(&name.as_str()));
    match durations && numbers && known {
        true => Ok(Some(Value::Object(fields.clone()))),
        false => Err(wrong()),
    }
}

/// Reads a rule watched while a decision's step runs: when it fires (once
/// `after` so long, `every` so often, or as a line it prints matches
/// `log`), what it does (`emit` an event, or `do` an action `with`
/// something), `when` it does it, and whether it fails the step (`fail`).
pub fn rule(meta: &Meta, key: &str, rule: &Value, said: &dyn Fn() -> String) -> Result<Value, String> {
    let wrong = |why: &str| format!("{}, and each rule `{key}` watches {why}", said());
    let Value::Object(fields) = rule else {
        return Err(wrong("is a mapping, as `{ \"after\": \"20m\", \"emit\": { … } }`"));
    };
    let known = ["after", "every", "log", "emit", "do", "with", "when", "fail"];
    if let Some(other) = fields.keys().find(|name| !known.contains(&name.as_str())) {
        return Err(wrong(&format!("says `after`, `every` or `log`, and `emit` or `do`, never `{other}`")));
    }
    let timed = ["after", "every"].iter().filter(|name| fields.contains_key(**name)).count();
    let fires = timed + usize::from(fields.contains_key("log"));
    let text = |name: &str| fields.get(name).and_then(Value::as_str).filter(|said| !said.trim().is_empty());
    if fires != 1
        || (timed == 1 && text("after").or(text("every")).is_none())
        || (timed == 0 && text("log").is_none())
    {
        return Err(wrong(
            "fires one way: `after` so long, `every` so often, or on a line it prints (`log`)",
        ));
    }
    let emits = fields
        .get("emit")
        .and_then(Value::as_object)
        .filter(|emit| emit.get("topic").is_some_and(Value::is_string));
    let does = text("do");
    match (emits, does) {
        (Some(_), None) => {}
        (None, Some(does)) if crate::read::OWN.contains(&does) || meta.does.iter().any(|one| one == does) => {
        }
        _ => {
            return Err(wrong(
                "does one thing: `emit` an event with its `topic`, or `do` one of its actions",
            ));
        }
    }
    if !matches!(fields.get("fail"), None | Some(Value::Bool(_)))
        || !matches!(fields.get("when"), None | Some(Value::String(_)))
    {
        return Err(wrong("says `fail` as `true` or `false`, and `when` as a condition written as text"));
    }
    Ok(rule.clone())
}

/// A text one of a decision's words is, where it is said: nothing where it
/// is not, and a refusal where it is anything but text.
pub fn word(
    fields: &Map<String, Value>,
    name: &str,
    key: &str,
    said: &dyn Fn() -> String,
) -> Result<Option<String>, String> {
    match fields.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) if !text.is_empty() => Ok(Some(text.clone())),
        Some(_) => Err(format!("{}, and the `{name}` of `{key}` is text", said())),
    }
}

/// The same, of a flag.
pub fn flag(
    fields: &Map<String, Value>,
    name: &str,
    key: &str,
    said: &dyn Fn() -> String,
) -> Result<bool, String> {
    match fields.get(name) {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(flag)) => Ok(*flag),
        Some(_) => Err(format!("{}, and the `{name}` of `{key}` is `true` or `false`", said())),
    }
}

/// The same, of how many times: a whole number, none or more.
pub fn count(
    fields: &Map<String, Value>,
    name: &str,
    key: &str,
    said: &dyn Fn() -> String,
) -> Result<Option<u64>, String> {
    match fields.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(number)) if number.is_u64() => Ok(number.as_u64()),
        Some(_) => Err(format!("{}, and the `{name}` of `{key}` is a whole number, none or more", said())),
    }
}
