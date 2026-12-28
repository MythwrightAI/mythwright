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
//!
//! And what its steps waited for and heard ([`Places::heard`], card 1845):
//! a `wait` gives the event whole, a message of a channel kept to its
//! members or a row of a table kept private among them. It was heard as
//! whoever applied the blueprint, so each is asked of the run's reader as
//! what set the run off is. And each is told as an event is told now
//! ([`retold`]): what a run keeps of one said by a program from before may
//! say more than any event does since.
//!
//! A packed run whose part cannot be read back says neither where it acted
//! nor what it heard ([`unread`], card 1855): that is never taken for
//! nothing ([`Places::why`]). Nor is an event a step heard that cannot be
//! read, in a run that can ([`Places::unread`]).
//!
//! And packing takes the data out of the event a run's row keeps, by which
//! it is known whose that event was. So a packed run in a list is judged by
//! the event as its archive keeps it ([`Places::event`], card 1869).

use std::collections::BTreeSet;

use kernel::{Event, Source};
use serde_json::{Value, json};

use crate::{RunInfo, StepInfo, StepStatus};

/// What a run says where something of it is kept from whoever reads it.
pub const KEPT_FROM: &str = "kept_from";

/// What a run kept from somebody says to them where confirming who they
/// are shows what is left of it (card 1855): the sentence that says so.
pub const ONCE_ELEVATED: &str = "once_elevated";

/// What a run keeps as the event that set it off (`kept`), as far as who
/// may be told of it goes: its topic, where it came from and what it is
/// of, which its data says (`journal::Journal::whose`). Nothing for a run
/// no event set off: the run of an instance's steps, and one a handler
/// began for what it read itself on a timer, which was said to nobody
/// and has no place in any journal. And no answer where what it keeps
/// cannot be read as where an event came from.
fn set_off_by(kept: &Value) -> Result<Option<Event>, ()> {
    let Some(seq) = kept.get("seq").and_then(Value::as_u64).filter(|seq| *seq != 0) else {
        return Ok(None);
    };
    let topic = kept.get("topic").and_then(Value::as_str).unwrap_or_default().to_string();
    let source = match kept.get("source") {
        None | Some(Value::Null) => Source::default(),
        Some(said) => serde_json::from_value(said.clone()).map_err(|_| ())?,
    };
    let data = kept.get("data").cloned().unwrap_or_default();
    Ok(Some(Event { seq, ts: 0, topic, source, data }))
}

/// Whether `run` is handed whole to somebody, as `may_hear` says of the
/// event that set it off, where one did. What cannot be read is not taken
/// for nothing having been said: nobody is told it.
///
/// By the event as `run` has it in hand. The row of a packed run keeps it
/// without its data, which is what says whose it is: whoever has a run from
/// a list asks [`Places::whole_for`] (card 1869).
pub fn whole_for(run: &RunInfo, may_hear: impl FnOnce(&Event) -> bool) -> bool {
    heard_by(&run.event, may_hear)
}

/// The same of the event a run keeps, by itself.
fn heard_by(kept: &Value, may_hear: impl FnOnce(&Event) -> bool) -> bool {
    match set_off_by(kept) {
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

/// Has each event `run` keeps, the one that set it off and each a step
/// waited for and heard, say what `tell` answers of it in place of its
/// data; one it answers nothing of is left as it is, and so is what cannot
/// be read as an event. What a behaviour itself made of an event is its own
/// word, and is not looked at.
pub fn retold(run: &mut RunInfo, tell: impl Fn(&Event) -> Option<Value>) {
    if let Ok(Some(event)) = set_off_by(&run.event)
        && let Some(data) = tell(&event)
    {
        run.event["data"] = data;
    }
    for step in &mut run.steps {
        for at in heard_at(step) {
            let Some(kept) = step.output.pointer_mut(&at) else { continue };
            let Ok(event) = serde_json::from_value::<Event>(kept.clone()) else { continue };
            if let Some(data) = tell(&event) {
                kept["data"] = data;
            }
        }
    }
}

/// What a wait for an event always gives beside the event, by which what
/// one gave is known where its row does not say its action
/// (`Store::acted_in` looks for it too).
pub(crate) const TIMED_OUT: &str = "timed_out";

/// Where the steps of a run acted, and what they waited for and heard ([`places`]).
#[derive(Debug, Default, PartialEq)]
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
    /// Each event a step waited for and was handed, with its data, by which
    /// it is known whose it is (`journal::Journal::whose`).
    pub heard: Vec<Event>,
    /// Whether a step heard what cannot be read as an event. Its words are
    /// in the run and nothing says whose they are, so it is not taken for
    /// nothing heard: the run is kept from everybody (`api::handed`).
    pub unread: bool,
    /// Why the run's own steps could not be read back, where they could not:
    /// it is packed and its part does not read, or it has gone (card 1855).
    /// Then nothing here says where it acted or what it heard, which is not
    /// taken for nowhere and nothing: the run is kept from everybody but the
    /// owner, elevated.
    pub why: Option<String>,
    /// Of a packed run, the event that set it off as its archive keeps it,
    /// with its data: its row keeps it without, and says nothing of whose it
    /// was ([`Places::whole_for`], card 1869). Nothing for a run that is not
    /// packed, which has it whole itself, and for one that says `why`.
    pub event: Option<Value>,
}

/// Where in what `step` gave each event it waited for and heard is, as a
/// JSON pointer: none of a wait that timed out or waited for something
/// else. A `wait` says so by its action, and done for each of a list gives
/// a list. A wait among the decisions done for each of a list (`each`), and
/// a row that says no action (such a decision's own while its item is in
/// hand, or a step of a text), are known by what only a wait gives. The
/// `event` any other action gives is that action's own word.
fn heard_at(step: &StepInfo) -> Vec<String> {
    let does = step.decided.as_ref().and_then(|decided| decided.get("do")).and_then(Value::as_str);
    let gave: Vec<(String, &Value)> = match &step.output {
        Value::Array(items) => items.iter().enumerate().map(|(nth, one)| (format!("/{nth}"), one)).collect(),
        one => vec![(String::new(), one)],
    };
    let waited = |gave: &Value| gave.get(TIMED_OUT).is_some() && gave.get("event").is_some();
    let waits: Vec<(String, &Value)> = match does {
        Some("wait") => gave,
        // Nothing says whether a wait gave it: it itself, or what is under a decision's key in it.
        None | Some("each") => gave
            .into_iter()
            .flat_map(|(at, one)| {
                if waited(one) {
                    return vec![(at, one)];
                }
                let by_key = one.as_object().into_iter().flatten().filter(|(_, one)| waited(one));
                by_key.map(|(key, one)| (format!("{at}/{}", escaped(key)), one)).collect()
            })
            .collect(),
        Some(_) => Vec::new(),
    };
    let heard = waits.into_iter().filter(|(_, one)| one.get("event").is_some_and(|event| !event.is_null()));
    heard.map(|(at, _)| format!("{at}/event")).collect()
}

/// `key` as a part of a JSON pointer.
fn escaped(key: &str) -> String {
    key.replace('~', "~0").replace('/', "~1")
}

impl Places {
    /// [`whole_for`], of `run` that these are the places of, by the event as it was: of a packed run as its archive
    /// keeps it. Where that could not be read ([`Places::why`]) there is only what the row says, which lets nobody read
    /// what is left of the run and may only keep it from one more.
    pub fn whole_for(&self, run: &RunInfo, may_hear: impl FnOnce(&Event) -> bool) -> bool {
        heard_by(self.event.as_ref().unwrap_or(&run.event), may_hear)
    }

    /// Adds what `step` waited for and heard, where it did ([`heard_at`]).
    fn hear(&mut self, step: &StepInfo) {
        for event in heard_at(step).iter().filter_map(|at| step.output.pointer(at)) {
            match serde_json::from_value(event.clone()) {
                Ok(event) => self.heard.push(event),
                Err(_) => self.unread = true,
            }
        }
    }
}

/// Where the steps of `run` acted: of each that acted, what it was decided as (its `with`,
/// or once it has ended where it acted, `received::ACTED_IN`) and the
/// table of a row it gave (`project` and `collection` beside an `id`), and
/// the channel of a message it said (`channel` beside an `id`). And what each waited for and heard.
///
/// `run` is one read whole, never a packed one's row from a list, which has neither its steps nor its event's data. Of
/// a packed run it carries that event ([`Places::event`]). Of one whose part cannot be read there is nothing to go by,
/// and it says why ([`Places::why`]).
pub fn places(run: &RunInfo) -> Places {
    let why = unread(run).map(str::to_string);
    let event = (run.archived.is_some() && why.is_none()).then(|| run.event.clone());
    Places { why, event, ..places_of(&run.steps) }
}

/// Why the steps of `run` could not be read back from its project's archive, where they could not.
pub fn unread(run: &RunInfo) -> Option<&str> {
    run.archived.as_ref().and_then(|archived| archived.unread.as_deref())
}

/// What [`places`] says of a run, of `steps` alone: that they are all of the run's is for the caller to know.
pub fn places_of<'a>(steps: impl IntoIterator<Item = &'a StepInfo>) -> Places {
    let mut places = Places::default();
    // A step acted where it ended well, is in hand, or gave something however it ended (an agent's turn that failed
    // after it answered); one refused, passed over or called off before it gave anything acted nowhere, and what it
    // was refused as is its applier's to read.
    let acted = |step: &&StepInfo| {
        matches!(step.status, StepStatus::Ok | StepStatus::Running) || !step.output.is_null()
    };
    for step in steps.into_iter().filter(acted) {
        places.hear(step);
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
