//! What the behaviours that stand in for a text's steps share: each
//! decides the text's steps one after another, under the steps' names, as
//! the text would have run them, and goes no further than the first that
//! has not ended yet.
//!
//! A step whose `when` does not hold is not decided, and reads as a step
//! that was passed over: neither gone well nor failed, and giving nothing.
//! A step the text lets fail is read as it came out; one it does not fails
//! the run with what the text's run would have said (`step `x` failed:
//! …`), after what the text does as it fails (its `on_fail`), where it
//! does anything.

use behaviour::{DoneStatus, Setting, View};
use serde_json::{Map, Value, json};

/// What a step came to, as a text's later steps read it.
#[derive(Clone, Debug, Default)]
pub struct Did {
    pub ok: bool,
    pub failed: bool,
    /// What it gave: for one that failed, what came with its failure.
    pub out: Value,
    pub error: Option<String>,
}

impl Did {
    /// A step that was not decided, its `when` not holding.
    pub fn skipped() -> Did {
        Did::default()
    }

    /// Whether it ran at all.
    pub fn ran(&self) -> bool {
        self.ok || self.failed
    }

    /// What it gave at `path` (`/more/after`); nothing where it gave
    /// nothing there.
    pub fn at(&self, path: &str) -> &Value {
        self.out.pointer(path).unwrap_or(&Value::Null)
    }

    /// What it gave at `path`, or `or` where that is nothing, as the
    /// language's `??` reads it.
    pub fn or(&self, path: &str, or: Value) -> Value {
        match self.at(path) {
            Value::Null => or,
            given => given.clone(),
        }
    }

    /// The text it gave at `path`, or `or`.
    pub fn text_or(&self, path: &str, or: &str) -> String {
        shown(&self.or(path, json!(or)))
    }

    /// What it gave at `path` as the language takes a value in `when`.
    pub fn holds(&self, path: &str) -> bool {
        truthy(self.at(path))
    }

    /// Why it failed, or `or`.
    pub fn error_or(&self, or: &str) -> String {
        self.error.clone().unwrap_or_else(|| or.to_string())
    }
}

/// The steps of one run, decided one after another.
pub struct Steps<'a> {
    pub view: &'a View,
    decided: Vec<Value>,
    failing: Option<String>,
}

impl<'a> Steps<'a> {
    pub fn new(view: &'a View) -> Steps<'a> {
        Steps { view, decided: Vec::new(), failing: None }
    }

    /// What the run was started with, by name.
    pub fn about(&self, name: &str) -> Value {
        self.view.about.get(name).cloned().unwrap_or(Value::Null)
    }

    pub fn text(&self, name: &str) -> String {
        shown(&self.about(name))
    }

    pub fn flag(&self, name: &str) -> bool {
        truthy(&self.about(name))
    }

    pub fn int(&self, name: &str) -> i64 {
        number(&self.about(name))
    }

    /// Decides `key` (again, where it was), and gives what it came to
    /// where it has ended.
    pub fn step(&mut self, key: &str, does: &str, with: Value) -> Option<Did> {
        self.decide(json!({ "key": key, "do": does, "with": with }))
    }

    /// The same, with what its step's environment holds and what is
    /// watched while it runs.
    pub fn step_with(&mut self, key: &str, does: &str, with: Value, env: Value, watch: Value) -> Option<Did> {
        let mut decision = json!({ "key": key, "do": does, "with": with });
        if env.as_object().is_some_and(|env| !env.is_empty()) {
            decision["env"] = env;
        }
        if watch.as_array().is_some_and(|watch| !watch.is_empty()) {
            decision["watch"] = watch;
        }
        self.decide(decision)
    }

    fn decide(&mut self, decision: Value) -> Option<Did> {
        let key = decision["key"].as_str().unwrap_or_default().to_string();
        self.decided.push(decision);
        let done = self.view.done(&key)?;
        match done.status {
            DoneStatus::InHand => None,
            DoneStatus::Ended => Some(Did { ok: true, failed: false, out: done.output.clone(), error: None }),
            DoneStatus::Failed => {
                Some(Did { ok: false, failed: true, out: done.output.clone(), error: done.why.clone() })
            }
        }
    }

    /// A step the text does not let fail: one that failed fails the run.
    pub fn must(&mut self, key: &str, does: &str, with: Value) -> Option<Did> {
        let did = self.step(key, does, with)?;
        self.held(key, did)
    }

    /// The same, with an environment and a watch.
    pub fn must_with(&mut self, key: &str, does: &str, with: Value, env: Value, watch: Value) -> Option<Did> {
        let did = self.step_with(key, does, with, env, watch)?;
        self.held(key, did)
    }

    fn held(&mut self, key: &str, did: Did) -> Option<Did> {
        if did.failed {
            self.failing = Some(within(key, &did.error_or("")));
            return None;
        }
        Some(did)
    }

    /// Fails the run with `why`, as a text's step that fails it does.
    pub fn fail(&mut self, why: String) -> Option<Did> {
        self.failing = Some(why);
        None
    }

    /// Why the run is failing, where it is.
    pub fn failing(&self) -> Option<&str> {
        self.failing.as_deref()
    }

    /// What is answered where the run does not end: what was decided so
    /// far; and where the run fails, what the text does as it fails
    /// (`on_fail`, given the run's error) and then the failing.
    pub fn answer(mut self, on_fail: impl Fn(&str) -> Option<(String, Value)>) -> Value {
        if let Some(why) = self.failing.take() {
            let hooked = match on_fail(&why) {
                Some((does, with)) => self.step("on_fail", &does, with).is_some(),
                None => true,
            };
            if !hooked {
                return json!({ "do": self.decided });
            }
            self.decided.push(json!({ "key": "failed", "do": "fail", "with": { "message": why } }));
        }
        json!({ "do": self.decided })
    }
}

/// What a run that `step` failed says of itself, as the runner says it.
pub fn within(step: &str, error: &str) -> String {
    format!("step `{step}` failed: {error}")
}

/// Whether a value holds, as the language takes one in `when` and `!`:
/// not nothing, not false, not zero, not empty.
pub fn truthy(value: &Value) -> bool {
    match value {
        Value::Null | Value::Bool(false) => false,
        Value::String(text) => !text.is_empty(),
        Value::Array(all) => !all.is_empty(),
        Value::Object(all) => !all.is_empty(),
        Value::Number(number) => number.as_f64() != Some(0.0),
        Value::Bool(true) => true,
    }
}

/// A value as a hole in a text shows it.
pub fn shown(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// A value as a whole number.
pub fn number(value: &Value) -> i64 {
    match value {
        Value::Number(number) => number.as_i64().or_else(|| number.as_f64().map(|n| n as i64)).unwrap_or(0),
        Value::String(text) => text.trim().parse().unwrap_or(0),
        _ => 0,
    }
}

/// `base` with each of `over` set on it.
pub fn beside(base: &Map<String, Value>, over: Value) -> Value {
    let mut all = base.clone();
    if let Value::Object(over) = over {
        all.extend(over);
    }
    Value::Object(all)
}

/// One of a behaviour's settings, as its text's param says it.
pub fn setting(name: &str, kind: &str, default: Option<Value>, sentence: &str) -> Setting {
    Setting { name: name.into(), kind: kind.into(), default, sentence: sentence.into() }
}

/// Reads the view `next` is handed.
pub fn view_of(view: &Value) -> Result<View, behaviour::Failed> {
    serde_json::from_value(view.clone())
        .map_err(|err| behaviour::Failed(format!("its `next` failed: the view could not be read: {err}")))
}

/// What a behaviour that stands in for a text says of itself: its name and
/// version, the text's params as its settings, and the actions its steps
/// do. Each ends `on`, having done what the text does; what the text gives
/// is what it says as it ends.
pub fn meta(name: &str, version: &str, takes: Vec<Setting>, does: &[&str]) -> behaviour::Meta {
    behaviour::Meta {
        name: name.into(),
        version: version.into(),
        takes,
        does: does.iter().map(|one| one.to_string()).collect(),
        ends: vec!["on".into()],
        // As its text, it keeps nothing as it goes: an agent's turn cannot
        // be taken up half way, so whatever called it calls it again where
        // the daemon was stopped in the middle of it.
        keeps_nothing: true,
        ..behaviour::Meta::default()
    }
}

/// Settings written as a text's params are: `(name, kind, default,
/// sentence)`, no default where one must be said.
pub fn takes(all: &[(&str, &str, Option<Value>, &str)]) -> Vec<Setting> {
    all.iter().map(|(name, kind, default, sentence)| setting(name, kind, default.clone(), sentence)).collect()
}

/// What `next` answers for a run that ends having done all it was to do.
pub fn ended(said: Value) -> Value {
    json!({ "end": "on", "said": said })
}

/// A behaviour that stands in for a text, by its meta and its `next`.
pub struct Stands {
    pub meta: behaviour::Meta,
    pub next: fn(&View) -> Value,
}

impl behaviour::Behaviour for Stands {
    fn meta(&self) -> &behaviour::Meta {
        &self.meta
    }

    fn next(&self, view: &Value) -> Result<Value, behaviour::Failed> {
        Ok((self.next)(&view_of(view)?))
    }
}
