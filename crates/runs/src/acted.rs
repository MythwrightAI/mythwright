//! Why an action did not succeed (`ActionError`, `FailureKind`), what an action answers (`ActionResult`), and one
//! action to run here for a step of a run on another device (`RemoteCall`). Out of `runner`'s `action`, which offers
//! each under the name it had.

use std::collections::BTreeMap;

use kernel::{Cancel, Fields, Principal, Source};
use serde_json::Value;

/// Why an action did not succeed.
#[derive(Clone, Debug, PartialEq)]
pub struct ActionError {
    pub message: String,
    /// Anything structured worth showing or branching on, e.g. an exit code.
    pub data: Value,
    pub kind: FailureKind,
}

/// "It failed", "it ran out of time" and "it was told to stop" are different
/// facts and are kept apart all the way to the journal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailureKind {
    Failed,
    TimedOut,
    Cancelled,
}

impl ActionError {
    pub fn new(message: impl Into<String>) -> Self {
        Self { message: message.into(), data: Value::Null, kind: FailureKind::Failed }
    }

    pub fn with_data(mut self, data: Value) -> Self {
        self.data = data;
        self
    }

    pub fn cancelled() -> Self {
        Self { message: "cancelled".into(), data: Value::Null, kind: FailureKind::Cancelled }
    }

    pub fn timed_out(after: &str) -> Self {
        Self { message: format!("timed out after {after}"), data: Value::Null, kind: FailureKind::TimedOut }
    }
}

impl ActionError {
    /// Whether this is a database saying that it has ended: what was
    /// asked of it and not done when its thread went is refused in
    /// these words (`journal::Db`), to whoever is still there to hear.
    /// That is the daemon going, where this conductor's journal has
    /// shut or it was halted, and nothing the action did.
    pub fn gone(&self) -> bool {
        self.message.ends_with("the database thread has stopped")
    }
}

impl From<kernel::Error> for ActionError {
    fn from(err: kernel::Error) -> Self {
        ActionError::new(err.message)
    }
}

impl From<String> for ActionError {
    fn from(message: String) -> Self {
        ActionError::new(message)
    }
}

impl From<&str> for ActionError {
    fn from(message: &str) -> Self {
        ActionError::new(message)
    }
}

pub type ActionResult = Result<Value, ActionError>;

/// One action to run here for a step of a run on another device.
///
/// There is no instance or run of this device's behind it: the run, its
/// retries, its timeout and its hooks all belong to the device that asked.
/// This device only does the work and says how it went.
pub struct RemoteCall {
    pub action: String,
    pub args: Fields,
    /// On whose authority, as vouched for by the device that asked.
    pub principal: Principal,
    pub project: Option<String>,
    /// The step this is for, on the device that asked.
    pub origin: Source,
    pub attempt: u32,
    pub env: BTreeMap<String, String>,
    /// The secrets its program is to be handed, each by the variable it is
    /// to be in: names of what this device keeps.
    pub secrets: BTreeMap<String, String>,
    pub cancel: Cancel,
    /// Receives every line the action writes, to send back.
    pub on_log: crate::sink::Forward,
}
