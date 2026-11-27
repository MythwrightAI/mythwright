//! What an answer is read as, or the sentence that refuses it.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{MOST_DECIDED, MOST_IN_HAND, Meta, View};

/// What the runner does of its own that a behaviour may decide beside the
/// actions its meta names: say an event, set, keep and drop what its
/// instance keeps, wait for an event or a time, start or call something
/// by name, stop an instance, and measure, write a line, or fail the run
/// with a sentence.
pub const OWN: &[&str] =
    &["emit", "set", "keep", "drop", "wait", "start", "call", "stop", "measure", "log", "fail"];

/// At most so many characters in a decision's key.
const LONGEST_KEY: usize = 80;

/// What an answer is read as.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    /// What is to be done, everything the behaviour wants so far: only
    /// what is not yet in the view is begun. None, to wait for what is in
    /// hand.
    Do(Vec<Decision>),
    /// The run ends with `outcome` (one its meta `ends` with), and `said`
    /// is what it gives.
    End { outcome: String, said: Value },
}

/// One thing a behaviour decided: an action and its arguments, under a key
/// unique in the run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Decision {
    pub key: String,
    #[serde(rename = "do")]
    pub does: String,
    #[serde(default)]
    pub with: Map<String, Value>,
    /// The device it is done on, by its name (`local`, or one linked to
    /// this factory); nothing for here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
}

/// Reads what `meta`'s behaviour answered for `view`: what is to be done,
/// or how the run ends; or the sentence that says why it cannot be read.
pub fn read(meta: &Meta, view: &View, answer: &Value) -> Result<Answer, String> {
    let said = || format!("it answered {}", shown(answer));
    let Value::Object(fields) = answer else {
        return Err(format!("{}, and an answer is a mapping: `do`, `wait` or `end`", said()));
    };
    if let Some(other) = fields.keys().find(|key| !["do", "wait", "end", "said"].contains(&key.as_str())) {
        return Err(format!("{}, and an answer says `do`, `wait` or `end`, never `{other}`", said()));
    }
    let ends = fields.contains_key("end");
    if ends && (fields.contains_key("do") || fields.contains_key("wait")) {
        return Err(format!("{}, and an answer either ends or says what to do, not both", said()));
    }
    if fields.contains_key("said") && !ends {
        return Err(format!("{}, and only an answer that ends says `said`", said()));
    }
    if ends {
        return ending(meta, fields, &said);
    }
    let decisions = match (fields.get("do"), fields.get("wait")) {
        (Some(_), Some(_)) => return Err(format!("{}, and an answer says `do` or `wait`, not both", said())),
        (None, Some(Value::Bool(true))) => Vec::new(),
        (None, Some(_)) => return Err(format!("{}, and `wait` is `true` where it says anything", said())),
        (Some(Value::Array(items)), None) => {
            items.iter().map(|item| decision(meta, item, &said)).collect::<Result<Vec<_>, _>>()?
        }
        (Some(_), None) => return Err(format!("{}, and `do` is a list of decisions", said())),
        (None, None) => return Err(format!("{}, and an answer says `do`, `wait` or `end`", said())),
    };
    let mut keys = BTreeSet::new();
    let mut fresh = 0;
    for one in &decisions {
        if !keys.insert(one.key.as_str()) {
            return Err(format!("{}, and it decided `{}` twice: a key is one decision", said(), one.key));
        }
        match view.done(&one.key) {
            Some(done) if done.does != one.does => {
                return Err(format!(
                    "{}, and `{}` was decided as `{}` before and is `{}` now: a key is one decision, and the same \
                     view gives the same answer",
                    said(),
                    one.key,
                    done.does,
                    one.does
                ));
            }
            Some(_) => {}
            None => fresh += 1,
        }
    }
    if fresh == 0 && view.in_hand() == 0 {
        return Err(format!("{}: it waits, and nothing it asked is in hand: it would wait for ever", said()));
    }
    if view.in_hand() + fresh > MOST_IN_HAND {
        return Err(format!(
            "{}, which would have {} decisions in hand at once, and at most {MOST_IN_HAND} are",
            said(),
            view.in_hand() + fresh
        ));
    }
    if view.done.len() + fresh > MOST_DECIDED {
        return Err(format!(
            "{}, which would make {} decisions in one run, and at most {MOST_DECIDED} are made",
            said(),
            view.done.len() + fresh
        ));
    }
    Ok(Answer::Do(decisions))
}

fn ending(meta: &Meta, fields: &Map<String, Value>, said: &dyn Fn() -> String) -> Result<Answer, String> {
    let Some(Value::String(outcome)) = fields.get("end") else {
        return Err(format!("{}, and `end` is the outcome it ends with, as a word", said()));
    };
    if !meta.ends.iter().any(|one| one == outcome) {
        let may = match meta.ends.is_empty() {
            true => "it says no outcome it may end with".to_string(),
            false => format!("it may end with: {}", meta.ends.join(", ")),
        };
        return Err(format!("{}, and `{outcome}` is no outcome of `{}`; {may}", said(), meta.name));
    }
    let given = fields.get("said").cloned().unwrap_or(Value::Object(Map::new()));
    if !given.is_object() {
        return Err(format!("{}, and `said` is a mapping of what it gives", said()));
    }
    Ok(Answer::End { outcome: outcome.clone(), said: given })
}

fn decision(meta: &Meta, item: &Value, said: &dyn Fn() -> String) -> Result<Decision, String> {
    let Value::Object(fields) = item else {
        return Err(format!("{}, and each decision is a mapping of `key`, `do` and `with`", said()));
    };
    if let Some(other) = fields.keys().find(|key| !["key", "do", "with", "device"].contains(&key.as_str())) {
        return Err(format!(
            "{}, and a decision says `key`, `do`, `with` and `device`, never `{other}`",
            said()
        ));
    }
    let Some(Value::String(key)) = fields.get("key") else {
        return Err(format!("{}, and each decision has a `key`, a word unique in its run", said()));
    };
    if key.is_empty() || key.chars().count() > LONGEST_KEY {
        return Err(format!("{}, and a key is 1 to {LONGEST_KEY} characters, `{key}` is not", said()));
    }
    // A step's name with a dot in it is a step inside a task, and a
    // decision's key is the name of the step it is done as.
    if key.contains('.') || key.chars().any(char::is_whitespace) {
        return Err(format!("{}, and a key has no dot and no space in it, `{key}` has", said()));
    }
    let Some(Value::String(does)) = fields.get("do") else {
        return Err(format!("{}, and the decision `{key}` says no action to `do`", said()));
    };
    if !OWN.contains(&does.as_str()) && !meta.does.iter().any(|one| one == does) {
        let mut may: Vec<&str> = meta.does.iter().map(String::as_str).collect();
        may.extend(OWN);
        return Err(format!(
            "{}, and `{does}` is no action `{}` may decide; it may decide: {}",
            said(),
            meta.name,
            may.join(", ")
        ));
    }
    let with = match fields.get("with") {
        None | Some(Value::Null) => Map::new(),
        Some(Value::Object(with)) => with.clone(),
        Some(_) => return Err(format!("{}, and the `with` of `{key}` is a mapping", said())),
    };
    let device = match fields.get("device") {
        None | Some(Value::Null) => None,
        Some(Value::String(device)) if !device.is_empty() => Some(device.clone()),
        Some(_) => return Err(format!("{}, and the `device` of `{key}` is a device's name", said())),
    };
    Ok(Decision { key: key.clone(), does: does.clone(), with, device })
}

/// An answer as a sentence shows it: whole where it is short.
fn shown(answer: &Value) -> String {
    let text = answer.to_string();
    match text.chars().count() > 200 {
        true => format!("`{}…`", text.chars().take(200).collect::<String>()),
        false => format!("`{text}`"),
    }
}
