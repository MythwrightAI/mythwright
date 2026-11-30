//! `{{name}}` written in something to be sent (a saved request's path,
//! query, headers and body), filled from one of a project's environments
//! as it is sent.
//!
//! A name is a variable of the environment where it has one of that name,
//! and else its secret of that name; one that is neither is not filled,
//! and the whole is refused naming it, so that nothing is sent with a hole
//! in it. Whoever fills says what each name is ([`Filling`]): this knows
//! nothing of who may be handed what.
//!
//! **A secret's value is in what is sent and nowhere else.** What is
//! filled comes back twice: as it is sent, and as it is to be shown or
//! kept, where each secret is still written `{{name}}` ([`Filled::shown`]).
//! What came back from sending it is shown with each secret's value
//! written as its name in the same way ([`hidden`]), so that an answer
//! that says it again does not show it either.

use std::collections::BTreeSet;

use serde_json::Value;

/// What a name written as `{{name}}` is filled with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Filling {
    /// A variable's value, as text: shown as it is.
    Plain(String),
    /// A secret's value: sent, and never shown.
    Secret(String),
}

/// What was filled: as it is sent, and as it is shown.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filled {
    pub sent: String,
    /// The same with each secret still written as `{{name}}`.
    pub shown: String,
}

/// Each name written as `{{name}}` in `text`, once each, in the order
/// they first come.
pub fn names(text: &str) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut found = Vec::new();
    for (_, name, _) in each(text) {
        if seen.insert(name.to_string()) {
            found.push(name.to_string());
        }
    }
    found
}

/// What a variable's value is written as: text as it is, anything else as JSON writes it.
pub fn plain(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// `text` with each `{{name}}` filled with what `of` says the name is,
/// each value written as `written` writes it (percent-encoded in a path,
/// as it is in a body); or the names `of` says nothing of, in order.
pub fn fill(
    text: &str,
    of: &dyn Fn(&str) -> Option<Filling>,
    written: &dyn Fn(&str) -> String,
) -> Result<Filled, Vec<String>> {
    let mut filled = Filled::default();
    let mut missing: Vec<String> = Vec::new();
    let mut at = 0;
    for (start, name, end) in each(text) {
        let before = &text[at..start];
        filled.sent.push_str(before);
        filled.shown.push_str(before);
        match of(name) {
            Some(Filling::Plain(value)) => {
                let value = written(&value);
                filled.sent.push_str(&value);
                filled.shown.push_str(&value);
            }
            Some(Filling::Secret(value)) => {
                filled.sent.push_str(&written(&value));
                filled.shown.push_str(&format!("{{{{{name}}}}}"));
            }
            None => {
                if !missing.iter().any(|one| one == name) {
                    missing.push(name.to_string());
                }
            }
        }
        at = end;
    }
    filled.sent.push_str(&text[at..]);
    filled.shown.push_str(&text[at..]);
    match missing.is_empty() {
        true => Ok(filled),
        false => Err(missing),
    }
}

/// `text` with each `{{name}}` taken as `0`: what a body that is JSON
/// once it is filled is as JSON is read, to be checked before it is kept.
pub fn as_if_filled(text: &str) -> String {
    let filled = fill(text, &|_| Some(Filling::Plain("0".to_string())), &|value| value.to_string());
    filled.map(|filled| filled.sent).unwrap_or_default()
}

/// `text` with the value of each secret in `secrets` (by name) written as
/// `{{name}}`, the longest first so that one that holds another is
/// written whole. A secret with no value hides nothing.
pub fn hidden(text: &str, secrets: &[(String, String)]) -> String {
    let mut by_length: Vec<&(String, String)> =
        secrets.iter().filter(|(_, value)| !value.is_empty()).collect();
    by_length.sort_by_key(|(_, value)| std::cmp::Reverse(value.len()));
    let mut shown = text.to_string();
    for (name, value) in by_length {
        shown = shown.replace(value.as_str(), &format!("{{{{{name}}}}}"));
    }
    shown
}

/// Why what `missing` names cannot be filled from `environment`
/// (nothing, where none is chosen), in a sentence that says what to do.
pub fn unfilled(missing: &[String], environment: Option<&str>) -> String {
    let named = missing.iter().map(|name| format!("`{{{{{name}}}}}`")).collect::<Vec<_>>().join(", ");
    match environment {
        None => format!(
            "this request says {named}, which is filled from one of the project's environments as it is sent: \
             choose one to send it under"
        ),
        Some(environment) => format!(
            "this request says {named}, and the environment `{environment}` has no variable or secret of that \
             name that may be handed to whoever sends it: give it one, or send it under another"
        ),
    }
}

/// Where each `{{name}}` of `text` is: where it begins, the name, and
/// where it ends. A name is letters, digits, `_`, `-` and `.`, with room
/// beside it allowed; anything else between braces is left as it is.
fn each(text: &str) -> Vec<(usize, &str, usize)> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(open) = text[from..].find("{{").map(|at| at + from) {
        let Some(close) = text[open + 2..].find("}}").map(|at| at + open + 2) else { break };
        let name = text[open + 2..close].trim();
        let worded = !name.is_empty()
            && name.chars().all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '_' | '-' | '.'));
        if worded {
            found.push((open, name, close + 2));
            from = close + 2;
        } else {
            from = open + 1;
        }
    }
    found
}
