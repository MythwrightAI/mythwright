//! Where each step of a run stands against the state it is meant to reach
//! (card 904, M1; `runs::track`), for a run read whole.
//!
//! A step still running with no time of its own is judged by how long it
//! usually takes: read from the same process's latest runs, and only for
//! such a step, so that a run whose steps all say a time, wait or have
//! ended reads nothing more.

use runs::StepStatus;
use runs::track::{Tracked, desired_of, tracked, usual};
use serde_json::Value;

use crate::RunInfo;
use crate::engine::Engine;

/// How many of a process's latest runs a step's usual time is read from.
pub const MOST_EARLIER: usize = 20;

impl Engine {
    /// Each step of `run`'s track, by its name, at `now`.
    pub async fn tracks(&self, run: &RunInfo, now: i64) -> Vec<(String, Tracked)> {
        let unjudged = |step: &runs::StepInfo| {
            let desired = desired_of(step.decided.as_ref());
            let does = step.decided.as_ref().and_then(|decided| decided.get("do")).and_then(Value::as_str);
            step.status == StepStatus::Running
                && !(does == Some("wait") && desired.is_none())
                && desired.as_ref().is_none_or(|desired| desired.by.is_none() && !desired.waits)
        };
        let mut earlier = Vec::new();
        if run.steps.iter().any(unjudged) {
            for one in self.runs(&run.instance, MOST_EARLIER + 1).await.unwrap_or_default() {
                if one.id == run.id {
                    continue;
                }
                if let Ok(whole) = self.run(&one.id).await {
                    earlier.push(whole);
                }
            }
        }
        let stuck_after = self.logs_kept().await.stuck_after();
        run.steps
            .iter()
            .map(|step| {
                let usual = unjudged(step).then(|| usual(&step.step, &earlier)).flatten();
                (step.step.clone(), tracked(step, step.decided.as_ref(), usual, stuck_after, now))
            })
            .collect()
    }
}
