//! What a behaviour that goes a step at a time has decided so far in one
//! asking: each decision made only once the one before it has settled, as
//! a text's steps go one after another, so that what it decides next can
//! rest on what each came to.

use behaviour::{Done, DoneStatus, View};
use serde_json::{Value, json};

pub(crate) struct Plan<'a> {
    pub view: &'a View,
    decided: Vec<Value>,
    /// The sentence the run fails with, where a decision it cannot go on
    /// without failed.
    failing: Option<String>,
}

impl<'a> Plan<'a> {
    pub fn new(view: &'a View) -> Plan<'a> {
        Plan { view, decided: Vec::new(), failing: None }
    }

    pub fn about(&self, name: &str) -> &'a Value {
        self.view.about.get(name).unwrap_or(&Value::Null)
    }

    pub fn text(&self, name: &str) -> &'a str {
        self.about(name).as_str().unwrap_or_default()
    }

    pub fn flag(&self, name: &str) -> bool {
        self.about(name).as_bool().unwrap_or(false)
    }

    /// Whether it was called for a card a person passed by hand: with
    /// `std/pass-by-hand`'s params, which say `from` and no `here`.
    /// Whatever fills every param it can (`std/segments`) says both.
    pub fn by_hand(&self) -> bool {
        !self.text("from").is_empty() && self.text("here").is_empty()
    }

    /// The column the card is merged from and the one it goes on to:
    /// `here` and `pass`, or, for a card a person passed, `from` and `to`.
    pub fn columns(&self) -> (String, String) {
        match self.by_hand() {
            false => (self.text("here").to_string(), self.text("pass").to_string()),
            true => (self.text("from").to_string(), self.text("to").to_string()),
        }
    }

    pub fn kept(&self, name: &str) -> &'a Value {
        self.view.kept.get(name).unwrap_or(&Value::Null)
    }

    /// Decides `key` (again, where it was), and what it came to where it
    /// has settled: ended or failed.
    pub fn decide(&mut self, key: &str, does: &str, with: Value) -> Option<&'a Done> {
        self.decided.push(json!({ "key": key, "do": does, "with": with }));
        self.view.done(key).filter(|done| done.status != DoneStatus::InHand)
    }

    /// The same, for what may fail: what it gave where it ended, or
    /// nothing where it failed; `None` while it is in hand.
    pub fn tried(&mut self, key: &str, does: &str, with: Value) -> Option<Result<&'a Value, String>> {
        let done = self.decide(key, does, with)?;
        Some(match done.ended() {
            Some(output) => Ok(output),
            None => Err(done.why.clone().unwrap_or_default()),
        })
    }

    /// The same, for a decision the run cannot go on without: one that
    /// failed fails the run with what it said.
    pub fn needed(&mut self, key: &str, does: &str, with: Value) -> Option<&'a Value> {
        match self.tried(key, does, with)? {
            Ok(output) => Some(output),
            Err(why) => {
                self.failing = Some(format!("step `{key}` failed: {why}"));
                None
            }
        }
    }

    /// Each of `decisions` at once, all in hand together: whether every
    /// one has settled.
    pub fn all(&mut self, decisions: Vec<(String, &str, Value)>) -> bool {
        let mut settled = true;
        for (key, does, with) in decisions {
            settled &= self.decide(&key, does, with).is_some();
        }
        settled
    }

    /// What it answers where it does not end: what it decided so far, with
    /// the run failed where something it needed failed.
    pub fn answer(mut self) -> Value {
        if let Some(why) = self.failing.take() {
            self.decided.push(json!({ "key": "failed-for", "do": "fail", "with": { "message": why } }));
        }
        json!({ "do": self.decided })
    }
}

/// An answer that ends the run with `outcome`, saying `said`.
pub(crate) fn end(outcome: &str, said: Value) -> Value {
    json!({ "end": outcome, "said": said })
}

/// The view as a behaviour reads it, or the sentence that says why not.
pub(crate) fn view_of(view: &Value) -> Result<View, behaviour::Failed> {
    serde_json::from_value(view.clone())
        .map_err(|err| behaviour::Failed(format!("its `next` failed: the view could not be read: {err}")))
}

/// One of a behaviour's settings.
pub(crate) fn setting(name: &str, kind: &str, default: Option<Value>, sentence: &str) -> behaviour::Setting {
    behaviour::Setting {
        name: name.into(),
        kind: kind.into(),
        default,
        sentence: sentence.into(),
        label: String::new(),
        choices: Vec::new(),
        optional: false,
    }
}

/// A text of `value` at `pointer`, or nothing.
pub(crate) fn text_at<'v>(value: &'v Value, pointer: &str) -> &'v str {
    value.pointer(pointer).and_then(Value::as_str).unwrap_or_default()
}
