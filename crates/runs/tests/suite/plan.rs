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
    /// How long it may take (`1m`), where that is said.
    pub timeout: Option<&'static str>,
    /// The device it is done on, where it is another: its name, which
    /// may have holes as what it is done with may.
    pub device: Option<String>,
    /// What it is run with, beside what the behaviour's meta says: a
    /// variable's value, or `{ secret: <name> }`.
    pub env: Value,
}

impl Step {
    /// The same, given so long and no longer.
    pub fn within(mut self, timeout: &'static str) -> Step {
        self.timeout = Some(timeout);
        self
    }

    /// The same, done on `device`.
    pub fn on(mut self, device: &str) -> Step {
        self.device = Some(device.to_string());
        self
    }

    /// The same, run with `env`.
    pub fn env(self, env: Value) -> Step {
        self.run_with(env)
    }

    /// The same, given `timeout` to take.
    pub fn timeout(self, timeout: &'static str) -> Step {
        self.within(timeout)
    }

    /// The same, with `env` in its program's environment.
    pub fn run_with(mut self, env: Value) -> Step {
        self.env = env;
        self
    }
}

/// A step that fails the run where it fails.
pub fn step(key: &'static str, does: &'static str, with: Value) -> Step {
    Step { key, does, with, may_fail: false, timeout: None, device: None, env: Value::Null }
}

/// A step whose failing does not fail the run.
pub fn tolerated(key: &'static str, does: &'static str, with: Value) -> Step {
    Step { key, does, with, may_fail: true, timeout: None, device: None, env: Value::Null }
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
    planned_in(name, takes, Value::Null, steps, outputs)
}

/// The same, each setting it takes with what it is unless said.
pub fn plan_taking(name: &str, takes: &[(&str, Value)], steps: Vec<Step>, outputs: Value) -> Arc<Plan> {
    let names: Vec<&str> = takes.iter().map(|(one, _)| *one).collect();
    let mut made = made(name, &names, Value::Null, steps, outputs);
    for (setting, (_, default)) in made.meta.takes.iter_mut().zip(takes) {
        setting.default = Some(default.clone());
    }
    Arc::new(made)
}

/// `plan` with its setting `setting` saying that it names blueprints
/// (`Setting::offers`).
pub fn naming(plan: Arc<Plan>, setting: &str) -> Arc<Plan> {
    let mut made = Arc::try_unwrap(plan).ok().expect("made here");
    let named = made.meta.takes.iter_mut().find(|one| one.name == setting).expect("a setting it takes");
    named.offers = Some(behaviour::BLUEPRINTS.into());
    Arc::new(made)
}

/// A behaviour that stands and, for each event on `topic` it hears (its
/// handler called `handler`), decides `steps` one after another, their
/// holes filled from the event too (`${event.data.id}`). Its own steps,
/// as it is started, are none.
pub fn hearing(
    name: &str,
    takes: &[(&str, Value)],
    (handler, topic): (&str, &str),
    steps: Vec<Step>,
) -> Arc<Plan> {
    let mut made = Arc::try_unwrap(plan_taking(name, takes, steps, json!({}))).ok().expect("made here");
    let hears =
        behaviour::Hears { name: Some(handler.to_string()), on: topic.to_string(), ..Default::default() };
    made.meta.hears = vec![hears];
    Arc::new(made)
}

/// The same, each of its steps run with the environment `env` (a
/// variable's value, or `{ secret: <name> }`), as a behaviour's meta says
/// one (`Meta.env`); one that names a secret holds `secrets` for it.
pub fn planned_in(name: &str, takes: &[&str], env: Value, steps: Vec<Step>, outputs: Value) -> Arc<Plan> {
    Arc::new(made(name, takes, env, steps, outputs))
}

/// The same as [`plan`], keeping nothing as it goes (`Meta.keeps_nothing`):
/// stopped, it is over, and whatever wants it applies it again.
pub fn forgetting(name: &str, takes: &[&str], steps: Vec<Step>, outputs: Value) -> Arc<Plan> {
    let mut made = made(name, takes, Value::Null, steps, outputs);
    made.meta.keeps_nothing = true;
    Arc::new(made)
}

fn made(name: &str, takes: &[&str], env: Value, steps: Vec<Step>, outputs: Value) -> Plan {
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
            label: String::new(),
            choices: Vec::new(),
            optional: false,
            offers: None,
            offers_in: Vec::new(),
            words: Default::default(),
        })
        .collect();
    let env = env.as_object().cloned().unwrap_or_default();
    let named =
        |env: &Value| env.as_object().is_some_and(|env| env.values().any(|one| one.get("secret").is_some()));
    let secret =
        env.values().any(|value| value.get("secret").is_some()) || steps.iter().any(|one| named(&one.env));
    let meta = Meta {
        name: format!("test/{name}"),
        version: "1".into(),
        takes,
        does,
        ends: vec!["ok".into()],
        env,
        holds: if secret { vec!["secrets".into()] } else { Vec::new() },
        ..Meta::default()
    };
    Plan { meta, steps, outputs }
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
        // What stands does its steps for what it hears, and none as it starts.
        if !self.meta.hears.is_empty() && view.heard.is_null() {
            return Ok(json!({ "end": "ok", "said": {} }));
        }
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
                    let mut decision =
                        json!({ "key": one.key, "do": one.does, "with": with, "must": !one.may_fail });
                    if let Some(timeout) = one.timeout {
                        decision["timeout"] = json!(timeout);
                    }
                    if let Some(device) = &one.device {
                        decision["device"] =
                            runs::holes::render(&json!(device), &scope(&steps)).map_err(Failed)?;
                    }
                    if one.env.is_object() {
                        // Its holes filled as the step's own, as a text's `env` was.
                        decision["env"] = runs::holes::render(&one.env, &scope(&steps)).map_err(Failed)?;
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
    /// Those kept for a project alone, each by its name, with the project.
    kept_for: Mutex<HashMap<String, String>>,
}

impl Planned {
    pub fn add(&self, plan: Arc<Plan>) {
        self.found.lock().unwrap().insert(plan.meta.name.clone(), plan);
    }

    /// One that is no list of steps, under the name its meta says: what
    /// stands in for a behaviour of a crate above the suite's.
    pub fn add_as(&self, one: Arc<dyn Behaviour>) {
        self.found.lock().unwrap().insert(one.meta().name.clone(), one);
    }

    /// Has `plan` kept for `project` alone, as one loaded for it is: hidden
    /// from whoever does not open it.
    pub fn add_for(&self, project: &str, plan: Arc<Plan>) {
        self.kept_for.lock().unwrap().insert(plan.meta.name.clone(), project.to_string());
        self.add(plan);
    }
}

impl Behaviours for Planned {
    fn find(&self, name: &str, version: Option<&str>) -> Result<Arc<dyn Behaviour>, String> {
        let found = self.found.lock().unwrap().get(name).cloned();
        match found {
            Some(one) if version.is_none_or(|version| version == one.meta().version) => Ok(one),
            _ => Err(format!("there is no blueprint called `{name}`")),
        }
    }

    /// By its name alone, one kept for a project is found in that project and in no other.
    fn find_for(
        &self,
        project: Option<&str>,
        name: &str,
        version: Option<&str>,
    ) -> Result<Arc<dyn Behaviour>, String> {
        let kept_for = self.kept_for.lock().unwrap().get(name).cloned();
        if version.is_none() && kept_for.is_some_and(|kept_for| project != Some(kept_for.as_str())) {
            return Err(format!("there is no blueprint called `{name}`"));
        }
        self.find(name, version)
    }

    /// What is kept for a project was loaded for it by somebody.
    fn loaded(&self, name: &str, version: &str) -> bool {
        self.kept_for.lock().unwrap().contains_key(name) && self.find(name, Some(version)).is_ok()
    }

    fn hidden_from(&self, name: &str, version: &str, who: &kernel::Principal) -> bool {
        let project = self.kept_for.lock().unwrap().get(name).cloned();
        self.find(name, Some(version)).is_ok() && project.is_some_and(|project| !who.opens(&project))
    }
}
