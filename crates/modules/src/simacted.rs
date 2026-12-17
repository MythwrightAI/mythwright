//! `sim.check`: a simulation's model held to its contract (card 1423,
//! and `sim.sweep`, its runs over seeds and parameters, card 1424;
//! [`crate::simmed`]), asked as an action that only decides, as a step's
//! checks are: handed the model's text (read with `fs.read`), it says
//! whether it keeps to the contract, and a sentence for each way it does not.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::{BoxFut, Fields};
use runner::{ActionError, ActionResult, Registry};
use serde_json::{Value, json};

use crate::simmed::{Asked, check, sweep};

/// The most runs a sweep makes where nothing says more.
pub const MOST_RUNS: u64 = 1_000;

/// Adds `sim.check` to what a behaviour can do.
pub fn register(registry: &mut Registry) {
    register_sweep(registry);
    let spec = ActionSpec::new(
        "sim.check",
        "Say whether a simulation's model keeps to its contract: it loads, answers each call as the contract says, \
         reads no clock and no randomness but its seed's, keeps nothing of its own, replays a seed exactly, its \
         measures hold, and it stays within its fuel, memory and time.",
    )
    .deciding()
    .required("source", T::String, "the model's text: plain JavaScript with `meta`, `init`, `step` and `measures`")
    .arg("params", T::Object, "its parameters, over the defaults its `meta` says")
    .arg("seeds", T::List, "the seeds it is run from, each twice; 1 and 2 where none are said")
    .arg("steps", T::Int, "how many steps each run takes; 100 where none is said")
    .arg("fuel", T::Int, "how much each call may spend; the engine's usual where none is said")
    .output("passed", "whether it keeps to the contract")
    .output("reasons", "every way it does not, each a sentence; none where it does")
    .output("meta", "what its `meta` says")
    .output("params", "the parameters it was run with")
    .output("ended", "its measures at the end of each seed's first run")
    .output("calls", "how many calls of the engine the check took")
    .idempotent();
    registry.add_fn(spec, |_, args| -> BoxFut<'static, ActionResult> {
        Box::pin(async move {
            let (source, asked) = asked(&args)?;
            let checked = tokio::task::spawn_blocking(move || check(&source, &asked))
                .await
                .map_err(|err| ActionError::new(format!("the check did not finish: {err}")))?;
            Ok(json!({
                "passed": checked.passed(), "reasons": checked.reasons, "meta": checked.meta,
                "params": checked.params, "ended": checked.ended, "calls": checked.calls,
            }))
        })
    });
}

/// Adds `sim.sweep` to what a behaviour can do.
fn register_sweep(registry: &mut Registry) {
    let spec = ActionSpec::new(
        "sim.sweep",
        "Run a simulation's model from each seed for each set of parameters a sweep names, headless, and say each \
         run's measures at its last step: one row each, for a table of the project.",
    )
    .deciding()
    .required("source", T::String, "the model's text, as `sim.check` is handed it")
    .arg("params", T::Object, "its parameters, over the defaults its `meta` says")
    .arg("sweep", T::Object, "each parameter swept, with the list of values it takes; none, its parameters alone")
    .arg("seeds", T::List, "the seeds each set is run from; 1 and 2 where none are said")
    .arg("steps", T::Int, "how many steps each run takes; 100 where none is said")
    .arg("fuel", T::Int, "how much each call may spend; the engine's usual where none is said")
    .arg("most", T::Int, "the most runs it makes; 1,000 where none is said")
    .output("rows", "a row a run: its `seed`, its `params` and its `measures` at its last step")
    .output("meta", "what its `meta` says")
    .output("calls", "how many calls of the engine it took")
    .idempotent();
    registry.add_fn(spec, |_, args| -> BoxFut<'static, ActionResult> {
        Box::pin(async move {
            let (source, asked) = asked(&args)?;
            let swept = args.get("sweep").and_then(Value::as_object).cloned().unwrap_or_default();
            let most = args.get("most").and_then(Value::as_u64).unwrap_or(MOST_RUNS) as usize;
            let came = tokio::task::spawn_blocking(move || sweep(&source, &asked, &swept, most))
                .await
                .map_err(|err| ActionError::new(format!("the sweep did not finish: {err}")))?
                .map_err(ActionError::new)?;
            Ok(json!({ "rows": came.rows, "meta": came.meta, "calls": came.calls }))
        })
    });
}

/// What a check is asked: the model's text, and how it is run.
pub fn asked(args: &Fields) -> Result<(String, Asked), ActionError> {
    let source = args.get("source").and_then(Value::as_str).unwrap_or_default().to_string();
    let mut asked = Asked::default();
    if let Some(params) = args.get("params").and_then(Value::as_object) {
        asked.params = params.clone();
    }
    if let Some(seeds) = args.get("seeds").and_then(Value::as_array) {
        asked.seeds = seeds
            .iter()
            .map(|seed| {
                seed.as_i64()
                    .ok_or_else(|| ActionError::new(format!("a seed is a whole number, and {seed} is not")))
            })
            .collect::<Result<_, _>>()?;
    }
    if let Some(steps) = args.get("steps").and_then(Value::as_u64) {
        asked.steps = steps;
    }
    if let Some(fuel) = args.get("fuel").and_then(Value::as_u64) {
        asked.fuel = fuel;
    }
    Ok((source, asked))
}
