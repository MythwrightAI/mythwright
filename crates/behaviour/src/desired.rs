//! The state a step is meant to reach (card 904, M1): what a behaviour
//! says of one of its decisions (`desired`), beside what it does, so that
//! a run's page can say a step is on track or stuck, and that a step that
//! ended reached what it was meant to, and not only that it ended. The
//! runner does nothing with it: it is kept with the step (`decided`) and
//! read where a run is shown (`runs::track`).

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The most characters `says` may have: a sentence, never what a run heard whole.
pub const LONGEST_SAYS: usize = 300;

/// What a step is meant to reach.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Desired {
    /// The state, in words: "a row of build-times keyed abcdef01".
    pub says: String,
    /// A path of its output that is there once the state is reached
    /// (`id`, `rows.0.id`): where it says one, a step that ended without
    /// it did not reach it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub check: String,
    /// By when, from its beginning, as how long (`90s`, `2m`): past it, a
    /// step still running is stuck.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// It waits for a person or for something to be said: never stuck for
    /// how long that takes.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub waits: bool,
}

/// Reads a decision's `desired`, or the sentence that says what is wrong
/// with it.
pub fn read(given: Option<&Value>, key: &str) -> Result<Option<Desired>, String> {
    let Some(given) = given.filter(|given| !given.is_null()) else { return Ok(None) };
    let said = || {
        format!(
            "the `desired` of `{key}` is a mapping of `says` (the state it is meant to reach, in at most \
             {LONGEST_SAYS} characters), and as may be `check` (a path of its output, as `id`), `by` (how long, \
             as `2m`) and `waits` (`true` for one that waits for a person or an event)"
        )
    };
    let Value::Object(fields) = given else { return Err(said()) };
    if fields.keys().any(|name| !["says", "check", "by", "waits"].contains(&name.as_str())) {
        return Err(said());
    }
    let says = fields.get("says").and_then(Value::as_str).unwrap_or_default();
    if says.trim().is_empty() || says.chars().count() > LONGEST_SAYS {
        return Err(said());
    }
    let check = match fields.get("check") {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(path)) if is_path(path) => path.clone(),
        Some(_) => return Err(said()),
    };
    let by = match fields.get("by") {
        None | Some(Value::Null) => None,
        Some(Value::String(took)) if crate::read::is_duration(took) => Some(took.clone()),
        Some(_) => return Err(said()),
    };
    let waits = match fields.get("waits") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(waits)) => *waits,
        Some(_) => return Err(said()),
    };
    Ok(Some(Desired { says: says.to_string(), check, by, waits }))
}

/// Whether `path` is words and numbers joined by dots: `id`, `rows.0.id`.
pub fn is_path(path: &str) -> bool {
    !path.is_empty()
        && path.split('.').all(|part| {
            !part.is_empty() && part.chars().all(|one| one.is_alphanumeric() || one == '_' || one == '-')
        })
}

/// What is at `path` in `output`, where anything is.
pub fn at<'a>(output: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.')
        .try_fold(output, |here, part| match here {
            Value::Array(list) => part.parse::<usize>().ok().and_then(|nth| list.get(nth)),
            _ => here.get(part),
        })
        .filter(|found| !found.is_null())
}
