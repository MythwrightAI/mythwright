//! A run as it is handed to somebody.
//!
//! A run keeps the whole event that set its handler off, and what each
//! of its steps gave. The handler heard that event as whoever applied
//! its text, who may read more than whoever now reads the run: a record
//! of a table kept private is in the runs of a handler that heard it
//! change. So a run is handed out by the question an event is
//! ([`Inner::may_hear`]): whole to whoever may be told what set it off,
//! and to anybody else without what it kept of that: what the event
//! carried, what the run and each step gave and why any of them failed.
//! That it ran, when, for which handler, by which steps and how each
//! ended is still theirs to read, with a word that says the rest is
//! kept from them (`runs::handed::KEPT_FROM`): `runs::handed`.
//!
//! Every route that hands a run out hands it out through [`run`] or
//! [`runs`], and a step's log is read only where [`Inner::tells_of`]
//! says so; a test of the suite reads the routes for one that does not.
//!
//! What the runner says of such a run as it goes is held where it is
//! said: it takes what the event took (`RunCx::about` in the runner),
//! and is handed out as any event is.
//!
//! What is not held here is what a behaviour does with what it heard: an
//! instance's state, what it started and with which params, and what its
//! own events say (an `emit` step, an action's) are its applier's to
//! have said.

use conductor::RunInfo;
use kernel::Principal;
use serde_json::{Value, json};

use crate::state::Inner;

use runs::handed::{handed, whole_for};

impl Inner {
    /// Whether `who` reads all of `run`: whether they may be told the
    /// event that set it off, where one did. What cannot be read is not
    /// taken for nothing having been said: nobody is told it.
    pub fn tells_of(&self, who: &Principal, run: &RunInfo) -> bool {
        whole_for(run, |event| self.may_hear(who, event))
    }
}

/// `run` as `who` is handed it.
pub fn run(app: &Inner, who: &Principal, run: RunInfo) -> Value {
    let (whole, finished) = (app.tells_of(who, &run), run.finished);
    let mut handed = handed(run, whole);
    // What its steps printed may have been let go after so many days.
    if let Some(said) = app.engine.let_go_said(finished) {
        handed["let_go"] = json!(said);
    }
    handed
}

/// Each of `runs` as `who` is handed it.
pub fn runs(app: &Inner, who: &Principal, runs: Vec<RunInfo>) -> Vec<Value> {
    runs.into_iter().map(|one| run(app, who, one)).collect()
}
