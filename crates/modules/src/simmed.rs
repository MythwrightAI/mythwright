//! A simulation's model held to its contract (card 1423, `visuals.md`,
//! *The simulation contract*), headless on the engine kept warm
//! ([`crate::warm`]): plain JavaScript with `meta`, `init(params, seed)`,
//! `step(state)` and `measures(state)`, each a plain function of what it is
//! handed. The state is handed in and back as JSON at every call, so a run
//! survives the engine started afresh every so many calls, and many seeds may
//! be swept one after another.
//!
//! What is checked, each failure a sentence: that it loads and says its
//! `meta`; that each function answers what the contract says; that it reads
//! no clock and draws no randomness but its seed (`Date`, `performance` and
//! `Math.random` are watched as it runs); that it keeps no state of its own
//! (a step asked twice of one state answers the same, and a seed run twice
//! replays exactly); that its measures are numbers within what its `meta`
//! says, and what it says must hold of a state (`holds`, where it has one)
//! does; and that it stays within its fuel, memory and time, each call held
//! to them as every call of the engine is.

use std::sync::Arc;

use serde_json::{Map, Value, json};

use crate::warm::{Warm, warm};

/// Watches what a model must not touch, before its text: on one line, so that
/// a line an error names is the model's own.
const BEFORE: &str = "var __sim = { touched: {} }; (function () { var Real = Date; var said = function (what) { __sim.touched[what] = true; }; var Watched = function () { if (!arguments.length) said(\"the clock (`Date`)\"); return Reflect.construct(Real, arguments.length ? arguments : [0]); }; Watched.now = function () { said(\"the clock (`Date.now`)\"); return Real.now(); }; Watched.UTC = Real.UTC; Watched.parse = Real.parse; Watched.prototype = Real.prototype; Object.defineProperty(Real.prototype, \"constructor\", { value: Watched, writable: true, enumerable: false, configurable: true }); globalThis.Date = Watched; Math.random = function () { said(\"randomness that is not its seed's (`Math.random`)\"); return 0; }; if (typeof performance !== \"undefined\") { performance.now = function () { said(\"the clock (`performance.now`)\"); return 0; }; } })();\n";

/// What the checker calls beside the model's own functions.
const AFTER: &str = r#"
function __sim_meta() { return typeof meta === "undefined" ? null : meta; }
function __sim_holds(state) { return typeof holds === "function" ? holds(state) : []; }
function __sim_touched() { var all = Object.keys(__sim.touched); __sim.touched = {}; return all; }
"#;

/// The functions a model is called by.
const NAMES: &[&str] = &["init", "step", "measures", "__sim_meta", "__sim_holds", "__sim_touched"];

/// A measure its `meta` names: its name, and the least and the most it may be where it says.
type Measure = (String, Option<f64>, Option<f64>);

/// The most sentences a check says; the rest are counted.
const MOST_SAID: usize = 12;

/// What a model is checked with.
#[derive(Clone, Debug)]
pub struct Asked {
    /// Its parameters, over the defaults its `meta` says.
    pub params: Map<String, Value>,
    /// The seeds it is run from, each run twice.
    pub seeds: Vec<i64>,
    /// How many steps each run takes.
    pub steps: u64,
    /// The fuel each call is given.
    pub fuel: u64,
}

impl Default for Asked {
    fn default() -> Asked {
        Asked { params: Map::new(), seeds: vec![1, 2], steps: 100, fuel: crate::warm::FUEL }
    }
}

/// What a check came to.
#[derive(Clone, Debug, Default)]
pub struct Checked {
    /// A sentence for each way it does not keep to the contract; none where it does.
    pub reasons: Vec<String>,
    /// What its `meta` says, where it says it.
    pub meta: Value,
    /// The parameters it was run with: its defaults, with what was asked over them.
    pub params: Map<String, Value>,
    /// Its measures at the end of each seed's first run, by seed.
    pub ended: Vec<Value>,
    /// How many calls of the engine it took.
    pub calls: u64,
}

impl Checked {
    pub fn passed(&self) -> bool {
        self.reasons.is_empty()
    }

    fn wrong(&mut self, why: String) {
        if !self.reasons.contains(&why) {
            self.reasons.push(why);
        }
    }
}

/// A model loaded warm, to be run: its functions, and how many calls it took.
pub struct Model {
    warm: Arc<Warm>,
    pub calls: u64,
}

impl Model {
    /// `source`'s model, each call given `fuel`: why not, where it does not load or define what the contract asks.
    pub fn load(source: &str, fuel: u64) -> Result<Model, String> {
        let text = format!("{BEFORE}{source}\n{AFTER}");
        let warm = warm(&text, NAMES, fuel).map_err(|why| format!("it does not load: {why}"))?;
        Ok(Model { warm, calls: 0 })
    }

    /// Calls `name` with `args`: what it gave back.
    pub fn call(&mut self, name: &str, args: &[&Value]) -> Result<Value, String> {
        self.calls += 1;
        let args = serde_json::to_string(args).map_err(|err| err.to_string())?;
        let said = self.warm.call(name, &args).map_err(|why| format!("`{name}` was stopped: {why}"))?;
        serde_json::from_slice(&said).map_err(|err| format!("`{name}` gave back what is no JSON: {err}"))
    }

    /// What its `meta` says.
    pub fn meta(&mut self) -> Result<Value, String> {
        self.call("__sim_meta", &[])
    }

    /// What it touched of what it must not since this was last asked, each a sentence's words.
    pub fn touched(&mut self) -> Result<Vec<String>, String> {
        let touched = self.call("__sim_touched", &[])?;
        Ok(touched.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect())
    }
}

/// The parameters its `meta` says, each by its name with its default; and why it says them wrong, where it does.
pub fn defaults(meta: &Value) -> Result<Map<String, Value>, String> {
    let mut params = Map::new();
    for param in meta["params"].as_array().into_iter().flatten() {
        let name = param["name"]
            .as_str()
            .filter(|name| !name.is_empty())
            .ok_or_else(|| format!("each of `meta.params` says its `name`, and {param} does not"))?;
        params.insert(name.to_string(), param.get("default").cloned().unwrap_or(Value::Null));
    }
    Ok(params)
}

/// The measures its `meta` names, each with the least and the most it may be where it says.
fn named(meta: &Value) -> Result<Vec<Measure>, String> {
    let all = meta["measures"].as_array().filter(|all| !all.is_empty()).ok_or_else(|| {
        "`meta.measures` lists what it measures, each with its `name` (and `unit`, `min`, `max` where it has them)"
            .to_string()
    })?;
    all.iter()
        .map(|one| {
            let name = one["name"].as_str().filter(|name| !name.is_empty());
            let name =
                name.ok_or_else(|| format!("each of `meta.measures` says its `name`, and {one} does not"))?;
            Ok((name.to_string(), one["min"].as_f64(), one["max"].as_f64()))
        })
        .collect()
}

/// Checks `source` against the contract as `asked` says.
pub fn check(source: &str, asked: &Asked) -> Checked {
    let mut checked = Checked::default();
    let mut model = match Model::load(source, asked.fuel) {
        Ok(model) => model,
        Err(why) => {
            checked.wrong(why);
            return checked;
        }
    };
    checked.meta = match model.meta() {
        Ok(meta) if meta.is_object() => meta,
        Ok(_) => {
            checked.wrong("it says no `meta`: `var meta = { params: [...], measures: [...] }`".into());
            return done(checked, &model);
        }
        Err(why) => {
            checked.wrong(why);
            return done(checked, &model);
        }
    };
    let measures = match defaults(&checked.meta).and_then(|params| Ok((params, named(&checked.meta)?))) {
        Ok((mut params, measures)) => {
            params.extend(asked.params.clone());
            checked.params = params;
            measures
        }
        Err(why) => {
            checked.wrong(why);
            return done(checked, &model);
        }
    };
    for seed in &asked.seeds {
        let first = run(&mut model, &mut checked, &measures, *seed, asked.steps, true);
        let Some(first) = first else { break };
        checked.ended.push(first.last().cloned().unwrap_or(Value::Null));
        let Some(again) = run(&mut model, &mut checked, &measures, *seed, asked.steps, false) else { break };
        if let Some(at) = first.iter().zip(&again).position(|(one, other)| one != other) {
            checked.wrong(format!(
                "seed {seed} did not replay the same: at step {at} it measured {} the first time and {} the second. \
                 A model keeps nothing of its own between calls: all it has is the state it is handed",
                first[at], again[at]
            ));
        }
    }
    match model.touched() {
        Ok(touched) => {
            for what in touched {
                checked.wrong(format!(
                    "it reads {what}: a model touches no clock and no randomness but its seed's, drawn from its state"
                ));
            }
        }
        Err(why) => checked.wrong(why),
    }
    done(checked, &model)
}

fn done(mut checked: Checked, model: &Model) -> Checked {
    checked.calls = model.calls;
    if checked.reasons.len() > MOST_SAID {
        let more = checked.reasons.len() - MOST_SAID;
        checked.reasons.truncate(MOST_SAID);
        checked.reasons.push(format!("and {more} more"));
    }
    checked
}

/// One run from `seed`: its measures at each step, or nothing where it could not go on. The first run of a seed
/// also asks a step twice of its first state, which a model that keeps nothing of its own answers the same.
fn run(
    model: &mut Model,
    checked: &mut Checked,
    measures: &[Measure],
    seed: i64,
    steps: u64,
    first: bool,
) -> Option<Vec<Value>> {
    let params = Value::Object(checked.params.clone());
    let mut state = match model.call("init", &[&params, &json!(seed)]) {
        Ok(state) if state.is_object() || state.is_array() => state,
        Ok(other) => {
            checked.wrong(format!("`init` gives back the starting state, plain values, and gave {other}"));
            return None;
        }
        Err(why) => {
            checked.wrong(why);
            return None;
        }
    };
    let mut said = Vec::new();
    for at in 0..=steps {
        let measured = match model.call("measures", &[&state]) {
            Ok(measured) => measured,
            Err(why) => {
                checked.wrong(why);
                return None;
            }
        };
        held(checked, measures, &measured, at);
        match model.call("__sim_holds", &[&state]) {
            Ok(Value::Array(broken)) => {
                for one in broken.iter().filter_map(Value::as_str) {
                    checked.wrong(format!("at step {at} of seed {seed} it does not hold that {one}"));
                }
            }
            Ok(other) => {
                checked.wrong(format!("`holds` gives back a list of what does not hold, and gave {other}"))
            }
            Err(why) => checked.wrong(why),
        }
        said.push(measured);
        if at == steps {
            break;
        }
        let next = match model.call("step", &[&state]) {
            Ok(next) if next.is_object() || next.is_array() => next,
            Ok(other) => {
                checked.wrong(format!("`step` gives back the next state, plain values, and gave {other}"));
                return None;
            }
            Err(why) => {
                checked.wrong(why);
                return None;
            }
        };
        if first && at == 0 {
            match model.call("step", &[&state]) {
                Ok(again) if again != next => checked.wrong(format!(
                    "`step` asked twice of one state gave two: a model keeps nothing of its own between calls, and \
                     changes nothing but the state it gives back (seed {seed})"
                )),
                Ok(_) => {}
                Err(why) => checked.wrong(why),
            }
        }
        state = next;
    }
    Some(said)
}

/// That what `measures` gave back at step `at` is what the contract says: the step, and each measure a number
/// within what `meta` says of it.
fn held(checked: &mut Checked, measures: &[Measure], measured: &Value, at: u64) {
    if !measured.is_object() {
        checked
            .wrong(format!("`measures` gives back its step and its measures by name, and gave {measured}"));
        return;
    }
    if !measured["step"].is_number() {
        checked.wrong("`measures` says the `step` it is at, a number".into());
    }
    for (name, least, most) in measures {
        match measured[name].as_f64().filter(|value| value.is_finite()) {
            None => checked.wrong(format!(
                "`measures` says `{name}` as a number, and at step {at} said {}",
                measured[name]
            )),
            Some(value)
                if least.is_some_and(|least| value < least) || most.is_some_and(|most| value > most) =>
            {
                let within = match (least, most) {
                    (Some(least), Some(most)) => format!("from {least} to {most}"),
                    (Some(least), None) => format!("at least {least}"),
                    (_, most) => format!("at most {}", most.unwrap_or_default()),
                };
                checked.wrong(format!("`{name}` is {within}, and at step {at} it was {value}"));
            }
            Some(_) => {}
        }
    }
}

/// What a sweep came to: one row for each seed of each set of parameters, with its measures at its last step.
#[derive(Clone, Debug, Default)]
pub struct Swept {
    pub rows: Vec<Value>,
    pub meta: Value,
    pub calls: u64,
}

/// Every set of parameters `sweep` names (each parameter with the values it takes), over `base`: one where it names
/// none.
pub fn grid(
    base: &Map<String, Value>,
    sweep: &Map<String, Value>,
) -> Result<Vec<Map<String, Value>>, String> {
    let mut sets = vec![base.clone()];
    for (name, values) in sweep {
        let values = values.as_array().filter(|values| !values.is_empty()).ok_or_else(|| {
            format!("`{name}` of the sweep is a list of the values it takes, and is {values}")
        })?;
        sets = sets
            .into_iter()
            .flat_map(|set| {
                values.iter().map(move |value| {
                    let mut one = set.clone();
                    one.insert(name.clone(), value.clone());
                    one
                })
            })
            .collect();
    }
    Ok(sets)
}

/// Runs `source` from each seed of `asked` for each set of parameters `sweep` makes, `asked.steps` steps each: one
/// row each, or why it could not, in a sentence. At most `most` rows.
pub fn sweep(source: &str, asked: &Asked, sweep: &Map<String, Value>, most: usize) -> Result<Swept, String> {
    let mut model = Model::load(source, asked.fuel)?;
    let meta = model.meta()?;
    let mut base = defaults(&meta)?;
    base.extend(asked.params.clone());
    let sets = grid(&base, sweep)?;
    let count = sets.len() * asked.seeds.len();
    if count > most {
        return Err(format!(
            "the sweep is {count} runs ({} sets of parameters, {} seeds), more than the {most} it may be: sweep fewer, or \
             say it may be more",
            sets.len(),
            asked.seeds.len()
        ));
    }
    let mut rows = Vec::with_capacity(count);
    for params in &sets {
        for seed in &asked.seeds {
            let mut state = model.call("init", &[&Value::Object(params.clone()), &json!(seed)])?;
            for _ in 0..asked.steps {
                state = model.call("step", &[&state])?;
            }
            let measured = model.call("measures", &[&state])?;
            rows.push(json!({ "seed": seed, "params": params, "measures": measured }));
        }
    }
    let touched = model.touched()?;
    if let Some(what) = touched.first() {
        return Err(format!(
            "it reads {what}, so a sweep of it would not replay: check it first (`sim.check`)"
        ));
    }
    Ok(Swept { rows, meta, calls: model.calls })
}
