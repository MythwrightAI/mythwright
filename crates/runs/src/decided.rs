//! What a behaviour decided each step of a run as, and what it ended the run with, kept with the run's context
//! (`Decided`). Out of `runner`'s `asked`, which offers it under the name it had.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use behaviour::Decision;
use serde_json::Value;

use crate::StepStatus;

/// What a behaviour decided each step of a run as, by the step's name,
/// and what it ended the run with: kept with the run's context, so that
/// each step's record is written with what it was decided as.
#[derive(Clone, Default)]
pub struct Decided(Arc<Mutex<Kept>>);

#[derive(Default)]
struct Kept {
    decisions: BTreeMap<String, Value>,
    /// The steps whose record has what they were decided as, whole.
    written: std::collections::BTreeSet<String>,
    /// The steps whose record has what is kept of them as they ended
    /// (`runs::received`): written once, by the first write that says
    /// the step settled. Apart from `written`, which a step taken up in
    /// hand is in already and still has its ending to write.
    settled: std::collections::BTreeSet<String>,
    ended: Option<(String, Value)>,
    /// Where in the journals a wait for an event decided with others took its place, as it was begun: before
    /// anything decided after it is begun, so that what that says is heard however late the wait's own task starts
    /// (card 1487). Taken by the wait as it begins.
    placed: BTreeMap<String, Value>,
}

impl Decided {
    /// Keeps where in the journals the wait `step` is to listen from (`journal::Places::kept`), taken as it is
    /// begun and before whatever is decided after it is.
    pub fn place(&self, step: &str, cursor: Value) {
        self.0.lock().expect("decided lock").placed.insert(step.to_string(), cursor);
    }

    /// Where the wait `step` was placed as it was begun, once: nothing where it was not.
    pub fn placed(&self, step: &str) -> Option<Value> {
        self.0.lock().expect("decided lock").placed.remove(step)
    }

    /// What the step `step` was decided as, where a behaviour decided it.
    pub fn of(&self, step: &str) -> Option<Value> {
        self.0.lock().expect("decided lock").decisions.get(step).cloned()
    }

    /// What a step's record is written with of what it was decided as, by
    /// where it has got to: whole the first time it is written in hand,
    /// which is what it is taken up as after a stop, and nothing new each
    /// time after (what it saves as it goes); once it has ended, what is
    /// kept of it (`runs::received`: its key, its action, and what it was
    /// handed cut to `most` bytes), once, and nothing new after. So a long
    /// `with` (a prompt) is written whole once, and cut once.
    ///
    /// A step in hand again after it was written as ended (a step of a
    /// run decided again in the same running, never one taken up) is
    /// written whole again: what it is taken up as is never the cut.
    pub fn kept(&self, step: &str, status: StepStatus, most: usize) -> Option<Value> {
        let mut kept = self.0.lock().expect("decided lock");
        let decided = kept.decisions.get(step)?.clone();
        match status.is_settled() {
            true => kept.settled.insert(step.to_string()).then(|| crate::received::kept(&decided, most)),
            false if kept.settled.remove(step) => {
                kept.written.insert(step.to_string());
                Some(decided)
            }
            false => kept.written.insert(step.to_string()).then_some(decided),
        }
    }

    /// `step`'s record has what it was decided as already.
    pub fn written(&self, step: &str) {
        self.0.lock().expect("decided lock").written.insert(step.to_string());
    }

    /// `step`'s record has what is kept of it as it ended already.
    pub fn ended_already(&self, step: &str) {
        self.0.lock().expect("decided lock").settled.insert(step.to_string());
    }

    pub fn note(&self, decision: &Decision) {
        self.note_asked(decision, None);
    }

    /// As `Self::note`, with which asking decided it (`crate::asked::ASKED`),
    /// where it is decided now and not taken up.
    pub fn note_asked(&self, decision: &Decision, asked: Option<&Value>) {
        let mut written = serde_json::to_value(decision).unwrap_or(Value::Null);
        if let (Some(asked), Value::Object(fields)) = (asked, &mut written) {
            fields.insert(crate::asked::ASKED.into(), asked.clone());
        }
        self.0.lock().expect("decided lock").decisions.insert(decision.key.clone(), written);
    }

    pub fn end(&self, outcome: String, said: Value) {
        self.0.lock().expect("decided lock").ended = Some((outcome, said));
    }

    /// The outcome the run was ended with, and what it said.
    pub fn ended(&self) -> Option<(String, Value)> {
        self.0.lock().expect("decided lock").ended.clone()
    }
}
