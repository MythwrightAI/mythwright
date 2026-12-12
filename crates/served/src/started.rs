//! Where a start's time went, phase by phase (card 862).
//!
//! The owner's factory came back up in 251 s and 351 s after the installs
//! of 2026-12-03, and nothing said which part of a start that was. So a
//! start marks each phase as it ends: the node until it answers
//! (`answering`), then what it takes up until it says it has started
//! (`taken up`). What it came to is printed by the daemon under the line
//! that says it is running, kept for `/api/meta` (`started`), which `status`
//! prints, carried by `system.started`, and its two times measured
//! (`system.start.answered`, `system.start.taken_up`), so that a slow start
//! says where its time went the first time it is slow. A stop is marked
//! the same way ([`stopped`]).

use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// One phase of a start and how long it took.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Phase {
    /// What was being done, in a word or two (`journals`, `instances`).
    pub name: &'static str,
    /// Whether it was before the node answered (`answering`) or after
    /// (`taken up`): what is read is answered from the end of the first.
    pub answering: bool,
    pub took: Duration,
}

/// The phases of one start, marked as each ends.
pub struct Phases {
    began: Instant,
    at: Mutex<Marks>,
}

struct Marks {
    last: Instant,
    answered: Option<Duration>,
    over: Option<Duration>,
    phases: Vec<Phase>,
}

impl Default for Phases {
    fn default() -> Self {
        Phases::begin()
    }
}

impl Phases {
    /// A start that begins now.
    pub fn begin() -> Phases {
        let now = Instant::now();
        Phases {
            began: now,
            at: Mutex::new(Marks { last: now, answered: None, over: None, phases: Vec::new() }),
        }
    }

    /// Marks the end of the phase called `name`, which began where the one
    /// before it ended.
    pub fn mark(&self, name: &'static str) {
        let now = Instant::now();
        let mut at = self.at.lock().expect("phases lock");
        let answering = at.answered.is_none();
        let took = now - at.last;
        at.phases.push(Phase { name, answering, took });
        at.last = now;
    }

    /// Marks that the node answers from here: what is read is answered.
    pub fn answers(&self) {
        let mut at = self.at.lock().expect("phases lock");
        let took = at.last - self.began;
        at.answered.get_or_insert(took);
    }

    /// Marks that the start is over: everything is taken up.
    pub fn over(&self) {
        let mut at = self.at.lock().expect("phases lock");
        let took = at.last - self.began;
        at.over.get_or_insert(took);
    }

    /// The phases marked so far, in order.
    pub fn phases(&self) -> Vec<Phase> {
        self.at.lock().expect("phases lock").phases.clone()
    }

    /// How long until it answered, and until it was over, where it has come so far.
    pub fn took(&self) -> (Option<Duration>, Option<Duration>) {
        let at = self.at.lock().expect("phases lock");
        (at.answered, at.over)
    }

    /// What it came to, for `/api/meta` and `system.started`: the time to
    /// the first answer and to everything taken up, in ms, each phase in
    /// order, and a sentence that says so.
    pub fn said(&self) -> Value {
        let (answered, over) = self.took();
        let phases: Vec<Value> = self
            .phases()
            .iter()
            .map(|phase| {
                json!({ "phase": phase.name, "answering": phase.answering, "ms": phase.took.as_millis() as u64 })
            })
            .collect();
        json!({
            "answered_ms": answered.map(|took| took.as_millis() as u64),
            "taken_up_ms": over.map(|took| took.as_millis() as u64),
            "phases": phases,
            "says": self.sentence(),
        })
    }

    /// One line: how long until it answered and until it had taken up
    /// everything, and the slowest phases of each, slowest first.
    pub fn sentence(&self) -> String {
        let (answered, over) = self.took();
        let phases = self.phases();
        let slowest = |answering: bool| slowest(phases.iter().filter(|phase| phase.answering == answering));
        let mut said = String::from("Started");
        if let Some(answered) = answered {
            said.push_str(&format!(" answering in {} ({})", seconds(answered), slowest(true)));
        }
        if let Some(over) = over {
            said.push_str(&format!(", everything taken up in {} ({})", seconds(over), slowest(false)));
        }
        said.push('.');
        said
    }
}

/// The three slowest of `phases`, slowest first, each with its time.
fn slowest<'a>(phases: impl Iterator<Item = &'a Phase>) -> String {
    let mut these: Vec<&Phase> = phases.collect();
    these.sort_by_key(|phase| std::cmp::Reverse(phase.took));
    let named: Vec<String> =
        these.iter().take(3).map(|phase| format!("{} {}", phase.name, seconds(phase.took))).collect();
    named.join(", ")
}

/// Where a stop's time went, marked as each part ends, as a start's is
/// (card 1333): a stop of the owner's factory went on for longer than what
/// started it again waited, and nothing said which part of it that was,
/// nor when it was over. The daemon prints the sentence as the last line
/// of its stop, so that whatever reads its log knows that it has stopped.
pub fn stopped(phases: &Phases) -> String {
    let all = phases.phases();
    let took: Duration = all.iter().map(|phase| phase.took).sum();
    format!("Stopped in {} ({}).", seconds(took), slowest(all.iter()))
}

/// A duration as a person reads one of a start: `0.04 s`, `1.3 s`, `251 s`.
pub fn seconds(took: Duration) -> String {
    let s = took.as_secs_f64();
    match s {
        s if s < 1.0 => format!("{s:.2} s"),
        s if s < 100.0 => format!("{s:.1} s"),
        s => format!("{s:.0} s"),
    }
}
