//! A run as it is handed to somebody, given whether they may be told
//! what set it off (`api::handed`, which asks that as an event is asked):
//! whole, or without what it kept of that event, what the run and each
//! step gave and why any of them failed, and what a step still in hand
//! was handed (its decision's `with`), with a word that says the rest
//! is kept from them ([`KEPT_FROM`]). A function of the run alone; it came
//! out of the daemon (`api`) when that crate was at its ceiling.
//!
//! And where its steps acted ([`places`], card 1076): the channels they
//! said something or asked an agent in, the conversations they went on
//! with, and the tables whose rows they wrote or read. `api::handed` hands
//! a run whole only to whoever reads each of those that is kept from
//! anybody (a channel kept to its members, a table kept private), however
//! public what set it off was: what a step was handed and gave there is of
//! that place.

use std::collections::BTreeSet;

use kernel::{Event, Source};
use serde_json::{Value, json};

use crate::{RunInfo, StepInfo, StepStatus};

/// What a run says where something of it is kept from whoever reads it.
pub const KEPT_FROM: &str = "kept_from";

/// What `run` keeps as the event that set it off, as far as who may be
/// told of it goes: its topic, where it came from and what it is of,
/// which its data says (`journal::Journal::whose`). Nothing for a run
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
    let data = run.event.get("data").cloned().unwrap_or_default();
    Ok(Some(Event { seq, ts: 0, topic, source, data }))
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

/// Where the steps of a run acted ([`places`]).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Places {
    /// Channels named by their id (or a name, which no kept channel is
    /// known by).
    pub channels: BTreeSet<String>,
    /// Messages whose threads a step went on with (`thread:<message>`),
    /// each of the channel it was said in.
    pub messages: BTreeSet<String>,
    /// Each table by its project (empty where a step said none: its
    /// instance's) and its name.
    pub tables: BTreeSet<(String, String)>,
}

/// Where the steps of `run` acted: of each that acted, what it was decided as (its `with`,
/// or once it has ended where it acted, `received::ACTED_IN`) and the
/// table of a row it gave (`project` and `collection` beside an `id`), and
/// the channel of a message it said (`channel` beside an `id`).
pub fn places(run: &RunInfo) -> Places {
    places_of(&run.steps)
}

/// The same, of `steps`.
pub fn places_of<'a>(steps: impl IntoIterator<Item = &'a StepInfo>) -> Places {
    let mut places = Places::default();
    // A step acted where it ended well, is in hand, or gave something however it ended (an agent's turn that failed
    // after it answered); one refused, passed over or called off before it gave anything acted nowhere, and what it
    // was refused as is its applier's to read.
    let acted = |step: &&StepInfo| {
        matches!(step.status, StepStatus::Ok | StepStatus::Running) || !step.output.is_null()
    };
    for step in steps.into_iter().filter(acted) {
        let decided = step.decided.as_ref();
        let at = |within: &str, name: &str| {
            decided
                .and_then(|decided| decided.get(within))
                .and_then(|at| at.get(name))
                .and_then(Value::as_str)
        };
        // Each name as its row keeps where it acted, else as it was handed.
        let said = |name: &str| {
            at(crate::received::ACTED_IN, name).or_else(|| at("with", name)).filter(|said| !said.is_empty())
        };
        if let Some(channel) = said("channel") {
            places.channels.insert(channel.trim_start_matches('#').to_string());
        }
        match said("thread").map(|thread| (thread.strip_prefix("channel:"), thread.strip_prefix("thread:"))) {
            Some((Some(channel), _)) => {
                places.channels.insert(channel.trim_start_matches('#').to_string());
            }
            Some((None, Some(message))) => {
                places.messages.insert(message.to_string());
            }
            _ => {}
        }
        if let Some(table) = said("collection") {
            places.tables.insert((said("project").unwrap_or_default().to_string(), table.to_string()));
        }
        let gave = |name: &str| step.output.get(name).and_then(Value::as_str).filter(|said| !said.is_empty());
        // A message it said, by the id of its channel however the channel was named to it.
        if let (Some(channel), Some(_)) = (gave("channel"), gave("id")) {
            places.channels.insert(channel.to_string());
        }
        if let (Some(project), Some(table), Some(_)) = (gave("project"), gave("collection"), gave("id")) {
            places.tables.insert((project.to_string(), table.to_string()));
        }
    }
    places
}
