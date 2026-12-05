//! What a decision passes on from what a step gave, without the behaviour
//! carrying it.
//!
//! A behaviour is shown what every step of its run gave, and is asked
//! again after each one ends. Where it hands something a step gave to
//! another action whole (an agent's answer to what checks it, the files
//! one action made to what keeps them), it need not write it into its
//! answer: it names it, `{ "$output": "<key>", "at": "<path>" }`, and the
//! runner puts what that step gave there before the action is done. A
//! behaviour written as JavaScript pays for every byte it writes, every
//! time it is asked (an answer a site long, carried through `std/design`
//! once a call, ran it out of fuel: 2 December 2026); one named is
//! nothing to it.
//!
//! `at` is a path of names (and places in a list, by number) joined by
//! dots: `reply`, `data.files`, `files.0.after`. Without `at` it is what
//! the step gave whole. A name of a step that has not ended, or a path to
//! nothing, refuses the answer with a sentence: what is passed on is what
//! is there.

use serde_json::{Map, Value};

use crate::View;

/// The word that names a step whose output is passed on.
pub const OUTPUT: &str = "$output";
/// Where in that output.
pub const AT: &str = "at";

/// `value` with every naming of a step's output in it ([`OUTPUT`])
/// replaced by what that step gave, from `view`; or the sentence that
/// says which named nothing.
pub fn filled(value: &mut Value, view: &View) -> Result<(), String> {
    if let Some((key, at)) = naming(value) {
        *value = given(view, &key, at.as_deref())?;
        return Ok(());
    }
    match value {
        Value::Array(items) => items.iter_mut().try_for_each(|item| filled(item, view)),
        Value::Object(fields) => fields.values_mut().try_for_each(|item| filled(item, view)),
        _ => Ok(()),
    }
}

/// The same, for a decision's arguments.
pub fn filled_with(with: &mut Map<String, Value>, view: &View) -> Result<(), String> {
    with.values_mut().try_for_each(|value| filled(value, view))
}

/// The step and the path `value` names, where it is a naming: a mapping
/// of [`OUTPUT`] (a word) and, at most, [`AT`] (a word).
fn naming(value: &Value) -> Option<(String, Option<String>)> {
    let fields = value.as_object()?;
    let key = fields.get(OUTPUT)?.as_str()?;
    let at = match fields.get(AT) {
        None => None,
        Some(Value::String(at)) => Some(at.clone()),
        Some(_) => return None,
    };
    let only = fields.keys().all(|name| name == OUTPUT || name == AT);
    only.then(|| (key.to_string(), at))
}

fn given(view: &View, key: &str, at: Option<&str>) -> Result<Value, String> {
    let named = match at {
        Some(at) => format!("`{at}` of what `{key}` gave"),
        None => format!("what `{key}` gave"),
    };
    let Some(done) = view.done(key) else {
        return Err(format!("it passes on {named}, and it decided nothing called `{key}`"));
    };
    let Some(output) = done.ended() else {
        return Err(format!("it passes on {named}, and `{key}` has not ended"));
    };
    let mut found = output;
    for part in at.into_iter().flat_map(|at| at.split('.')) {
        let next = match found {
            Value::Object(fields) => fields.get(part),
            Value::Array(items) => part.parse::<usize>().ok().and_then(|at| items.get(at)),
            _ => None,
        };
        found = next.ok_or_else(|| format!("it passes on {named}, and it gave nothing at `{part}`"))?;
    }
    Ok(found.clone())
}
