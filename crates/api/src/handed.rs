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
//! And a run of a pipeline that fills a table, or of a file connected,
//! keeps the rows it wrote (a round's diff, the row its key named, a
//! file's first rows): it is whole only to whoever may also read that
//! table (`settings::fills::reads_rounds`), or the file and who asked of
//! it (`sources::reads_whole`), however public what set it off was.
//!
//! What is not held here is what any other behaviour does with what it
//! heard: an instance's state, what it started and with which params,
//! and what its own events say (an `emit` step, an action's) are its
//! applier's to have said.

use kernel::Principal;
use runner::RunInfo;
use serde_json::{Value, json};

use crate::state::Inner;

use runs::handed::{handed, whole_for};

impl Inner {
    /// Whether `who` may be told the event that set `run` off, where one
    /// did. What cannot be read is not taken for nothing having been said:
    /// nobody is told it.
    pub fn told_of(&self, who: &Principal, run: &RunInfo) -> bool {
        whole_for(run, |event| self.may_hear(who, event))
    }

    /// Whether `who` reads all of `run`: [`Inner::told_of`], and the rows
    /// it wrote where it is of a pipeline that fills a table or a file
    /// connected (`settings::fills::reads_rounds`, `sources::reads_whole`).
    pub async fn tells_of(&self, who: &Principal, run: &RunInfo) -> bool {
        self.told_of(who, run) && self.reads_rows_of(who, &run.instance).await
    }

    async fn reads_rows_of(&self, who: &Principal, instance: &str) -> bool {
        let Ok(one) = self.engine.instance(instance).await else { return false };
        settings::fills::reads_rounds(&self.studio, &one, who).await
            && sources::reads_whole(&self.studio, &one, who).await
    }
}

/// `run` as `who` is handed it.
pub async fn run(app: &Inner, who: &Principal, run: RunInfo) -> Value {
    let rows = app.reads_rows_of(who, &run.instance).await;
    // Judged before anything is taken away, and set after (card 904).
    let tracks = app.engine.tracks(&run, app.journal.now_ms()).await;
    let mut handed = hand(app, who, run, rows);
    logged(app, &mut handed);
    runs::track::set(&mut handed, tracks);
    handed
}

/// Says of each step of a run handed alone whether it wrote anything to
/// its log (`logged`), so that a page offers to open a step's log only
/// where there is one, and reads none to learn so. A run kept from its
/// reader refuses its logs, and says nothing of them.
fn logged(app: &Inner, handed: &mut Value) {
    if handed.get("kept_from").is_some() {
        return;
    }
    let Some(run) = handed["id"].as_str().map(str::to_string) else { return };
    let Some(steps) = handed.get_mut("steps").and_then(Value::as_array_mut) else { return };
    for step in steps {
        let Some(name) = step["step"].as_str() else { continue };
        // A step's log is the runner's, kept as `<run>.<step>`, as the route that reads it says.
        let holds = app.engine.logs().holds(journal::logs::RUNS, &format!("{run}.{name}"));
        step["logged"] = json!(holds);
    }
}

fn hand(app: &Inner, who: &Principal, run: RunInfo, rows: bool) -> Value {
    let (whole, finished) = (rows && app.told_of(who, &run), run.finished);
    let mut handed = handed(run, whole);
    // What its steps printed may have been let go after so many days.
    if let Some(said) = app.engine.let_go_said(finished) {
        handed["let_go"] = json!(said);
    }
    handed
}

/// Each of `runs` as `who` is handed it, each instance asked of once.
pub async fn runs(app: &Inner, who: &Principal, runs: Vec<RunInfo>) -> Vec<Value> {
    let mut asked = std::collections::HashMap::new();
    let mut handed = Vec::with_capacity(runs.len());
    for one in runs {
        let rows = match asked.get(&one.instance) {
            Some(rows) => *rows,
            None => *asked.entry(one.instance.clone()).or_insert(app.reads_rows_of(who, &one.instance).await),
        };
        handed.push(hand(app, who, one, rows));
    }
    handed
}
