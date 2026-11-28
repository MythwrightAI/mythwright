//! A behaviour of a suite's own that decides a list of steps one after
//! another, for suites that test actions through a run (`#[path]`-included
//! by them; nothing of it ships).
//!
//! Each step is a key, an action and what it is done with, whose holes
//! (`${params.x}`, `${steps.<key>.out.y}`) are filled from what the run has
//! done when it is decided ([`runs::holes`]); the run ends with `outputs`
//! filled the same way. A step that fails fails the run, as a decision
//! that `must` not fail does, unless it is let fail. What the steps are is
//! said once, as the behaviour is made ([`plan`]), and its meta says the
//! actions they decide and the settings the holes read, so that what it
//! may do is checked as any behaviour's is.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use behaviour::{Behaviour, Behaviours, DoneStatus, Failed, Meta, Setting, View};
use serde_json::{Map, Value, json};

/// One step: its key, its action, and what it is done with.
pub struct Step {
    pub key: &'static str,
    pub does: &'static str,
    pub with: Value,
    /// Its failing does not fail the run: what became of it is in what
    /// comes after, as `steps.<key>.status`.
    pub may_fail: bool,
    /// What the program it runs has in its environment beside what its
    /// action is handed, a secret by name (`{ "secret": "<name>" }`).
    pub env: Value,
    /// How long it may take.
    pub timeout: Option<&'static str>,
}

/// A step that fails the run where it fails.
pub fn step(key: &'static str, does: &'static str, with: Value) -> Step {
    Step { key, does, with, may_fail: false, env: json!({}), timeout: None }
}

/// A step whose failing does not fail the run.
pub fn tolerated(key: &'static str, does: &'static str, with: Value) -> Step {
    Step { may_fail: true, ..step(key, does, with) }
}

impl Step {
    /// The same, with `env` in its program's environment.
    pub fn env(self, env: Value) -> Step {
        Step { env, ..self }
    }

    /// The same, given `timeout` to take.
    pub fn timeout(self, timeout: &'static str) -> Step {
        Step { timeout: Some(timeout), ..self }
    }
}

/// The behaviour.
pub struct Plan {
    meta: Meta,
    steps: Vec<Step>,
    outputs: Value,
}

/// A behaviour called `name` (`test/<name>`, version 1) that takes the
/// settings `takes` (each anything, nothing unless said) and decides
/// `steps` one after another, ending with `outputs`.
pub fn plan(name: &str, takes: &[&str], steps: Vec<Step>, outputs: Value) -> Arc<Plan> {
    let mut does: Vec<String> = steps.iter().map(|one| one.does.to_string()).collect();
    does.retain(|one| !behaviour::OWN.contains(&one.as_str()));
    does.sort();
    does.dedup();
    let takes = takes
        .iter()
        .map(|one| Setting {
            name: one.to_string(),
            kind: "any".into(),
            default: Some(Value::Null),
            sentence: String::new(),
            choices: Vec::new(),
        })
        .collect();
    // A step that hands its program a secret holds what that takes.
    let secret =
        |env: &Value| env.as_object().is_some_and(|env| env.values().any(|one| one.get("secret").is_some()));
    let holds = match steps.iter().any(|one| secret(&one.env)) {
        true => vec!["secrets:use".to_string()],
        false => Vec::new(),
    };
    let meta = Meta {
        name: format!("test/{name}"),
        version: "1".into(),
        takes,
        does,
        holds,
        ends: vec!["ok".into()],
        ..Meta::default()
    };
    Arc::new(Plan { meta, steps, outputs })
}

impl Plan {
    /// What an instance of it keeps as its source.
    pub fn source(&self) -> String {
        format!("{}{}", behaviour::SOURCE, self.meta.named())
    }

    /// What it is applied by.
    pub fn named(&self) -> String {
        self.meta.named()
    }
}

impl Behaviour for Plan {
    fn meta(&self) -> &Meta {
        &self.meta
    }

    fn next(&self, view: &Value) -> Result<Value, Failed> {
        let view: View = serde_json::from_value(view.clone()).map_err(|err| Failed(err.to_string()))?;
        let mut steps = Map::new();
        let scope = |steps: &Map<String, Value>| {
            let scope = json!({
                "params": view.about, "state": view.kept, "event": view.heard,
                "instance": view.instance, "steps": steps,
            });
            scope.as_object().cloned().unwrap_or_default()
        };
        for one in &self.steps {
            match view.done(one.key) {
                Some(done) if done.status == DoneStatus::InHand => return Ok(json!({ "do": [] })),
                Some(done) => {
                    let failed = done.status == DoneStatus::Failed;
                    if failed && !one.may_fail {
                        let why = done.why.clone().unwrap_or_default();
                        let fail = json!({ "key": "failed", "do": "fail", "with": { "message": why } });
                        return Ok(json!({ "do": [fail] }));
                    }
                    let status = if failed { "failed" } else { "ok" };
                    let said = json!({ "out": done.output, "status": status, "error": done.why });
                    steps.insert(one.key.to_string(), said);
                }
                None => {
                    let with = runs::holes::render(&one.with, &scope(&steps)).map_err(Failed)?;
                    let env = runs::holes::render(&one.env, &scope(&steps)).map_err(Failed)?;
                    let mut decision = json!({ "key": one.key, "do": one.does, "with": with, "must": !one.may_fail, "env": env });
                    if let Some(timeout) = one.timeout {
                        decision["timeout"] = json!(timeout);
                    }
                    return Ok(json!({ "do": [decision] }));
                }
            }
        }
        let said = runs::holes::render(&self.outputs, &scope(&steps)).map_err(Failed)?;
        Ok(json!({ "end": "ok", "said": said }))
    }
}

/// What finds a suite's plans by name, and what the program would have
/// found otherwise: installed once, and added to as a test makes a plan.
#[derive(Default)]
pub struct Planned {
    found: Mutex<HashMap<String, Arc<dyn Behaviour>>>,
}

impl Planned {
    pub fn add(&self, plan: Arc<Plan>) {
        self.found.lock().unwrap().insert(plan.meta.name.clone(), plan);
    }
}

impl Behaviours for Planned {
    fn find(&self, name: &str, version: Option<&str>) -> Result<Arc<dyn Behaviour>, String> {
        let found = self.found.lock().unwrap().get(name).cloned();
        match found {
            Some(one) if version.is_none_or(|version| version == one.meta().version) => Ok(one),
            _ => Err(format!("there is no behaviour called `{name}`")),
        }
    }
}
