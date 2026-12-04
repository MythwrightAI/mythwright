//! A run as it is handed to somebody, given whether they may be told
//! what set it off (`api::handed`, which asks that as an event is asked):
//! whole, or without what it kept of that event, what the run and each
//! step gave and why any of them failed, and what a step still in hand
//! was handed (its decision's `with`), with a word that says the rest
//! is kept from them ([`KEPT_FROM`]). A function of the run alone; it came
//! out of the daemon (`api`) when that crate was at its ceiling.

use kernel::{Event, Source};
use serde_json::{Value, json};

use crate::RunInfo;

/// What a run says where something of it is kept from whoever reads it.
pub const KEPT_FROM: &str = "kept_from";

/// What `run` keeps as the event that set it off, as far as who may be
/// told of it goes: its topic and where it came from. Nothing for a run
/// no event set off: the run of an instance's steps, and one a handler
/// began for what it read itself on a timer, which was said to nobody
/// and has no place in any journal. And no answer where what it keeps
/// cannot be read as where an event came from.
fn set_off_by(run: &RunInfo) -> Result<Option<Event>, ()> {
    let Some(seq) = run.event.get("seq").and_then(Value::as_u64).filter(|seq| *seq != 0) else {
        return Ok(None);
    };
    let topic = run.event.get("topic").and_then(Value::as_str).unwrap_or_default().to_string();
    let source = match run.event.get("source") {
        None | Some(Value::Null) => Source::default(),
        Some(said) => serde_json::from_value(said.clone()).map_err(|_| ())?,
    };
    Ok(Some(Event { seq, ts: 0, topic, source, data: Value::Null }))
}

/// Whether `run` is handed whole to somebody, as `may_hear` says of the
/// event that set it off, where one did. What cannot be read is not taken
/// for nothing having been said: nobody is told it.
pub fn whole_for(run: &RunInfo, may_hear: impl FnOnce(&Event) -> bool) -> bool {
    match set_off_by(run) {
        Ok(None) => true,
        Ok(Some(event)) => may_hear(&event),
        Err(()) => false,
    }
}

/// `run` as it is handed to somebody who may be told what set it off
/// (`whole`), or who may not.
pub fn handed(mut run: RunInfo, whole: bool) -> Value {
    if whole {
        return json!(run);
    }
    if let Some(event) = run.event.as_object_mut() {
        event.remove("data");
    }
    (run.outputs, run.error) = (Value::Null, None);
    for step in &mut run.steps {
        (step.output, step.error) = (Value::Null, None);
        // A step in hand keeps what it was handed, which is made of what
        // set the run off: cut to what it is cut to as it ends.
        step.decided = step.decided.as_ref().map(crate::asked::key_and_action);
    }
    let mut handed = json!(run);
    handed[KEPT_FROM] = json!(true);
    handed
}
