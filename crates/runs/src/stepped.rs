//! How a step came out, as the runner holds it while a run goes (`StepResult`), and how a step ended its run (`End`).
//! Out of `runner`'s `step`, which offers each under the name it had.

use serde_json::{Value, json};

use crate::ran::view;
use crate::{StepInfo, StepStatus};

#[derive(Clone, Debug)]
pub struct StepResult {
    pub status: StepStatus,
    pub tolerated: bool,
    pub output: Value,
    pub error: Option<String>,
    pub attempts: u32,
    pub started: i64,
    pub finished: i64,
    /// Set by the `end` action: stop the run here.
    pub end: Option<End>,
}

#[derive(Clone, Debug)]
pub struct End {
    pub failed: bool,
    pub reason: Option<String>,
}

impl End {
    /// What is written with the step that ended its run: that it did, and
    /// how. A run taken up after a restart knows nothing of its ending but
    /// what its steps' records say; without this it went on as one whose
    /// steps had all gone well, whatever it had ended as.
    pub fn kept(&self) -> Value {
        json!({ "ended": { "failed": self.failed, "reason": self.reason } })
    }

    /// The ending a step's record keeps, where it ended its run.
    pub fn of(saved: &Value) -> Option<End> {
        let ended = saved.get("ended")?;
        Some(End {
            failed: ended["failed"].as_bool().unwrap_or(false),
            reason: ended["reason"].as_str().map(str::to_string),
        })
    }
}

impl StepResult {
    pub fn from_info(info: &StepInfo) -> Self {
        StepResult {
            status: info.status,
            tolerated: info.tolerated,
            output: info.output.clone(),
            error: info.error.clone(),
            attempts: info.attempt,
            started: info.started,
            finished: info.finished.unwrap_or(info.started),
            end: End::of(&info.saved),
        }
    }

    /// How the step appears to expressions, as `steps.<id>` and `self`.
    pub fn view(&self) -> Value {
        view(self.status, &self.output, self.error.as_deref(), self.attempts, self.finished - self.started)
    }
}
