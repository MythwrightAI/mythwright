//! What `next` is shown.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// What a behaviour is shown, and nothing else: no clock, no random
/// number, no id but those in it, no call back to anything. So the same
/// view always gives the same answer.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct View {
    /// The settings it was started with, every default filled.
    #[serde(default)]
    pub about: Map<String, Value>,
    /// The words files its meta names, as it is held to them.
    #[serde(default)]
    pub words: Map<String, Value>,
    /// The event this run was begun for; nothing for the run of what was
    /// started for one piece of work.
    #[serde(default)]
    pub heard: Value,
    /// What its instance keeps, as this run sees it.
    #[serde(default)]
    pub kept: Map<String, Value>,
    /// Every decision of this run so far, in the order it was decided.
    #[serde(default)]
    pub done: Vec<Done>,
    /// What it runs as: its instance's id and key, its project, and what it
    /// is attached to (`target`), where it is. Beside
    /// the design, since an asking word and what a stage hears a review
    /// by are the instance's own, as a text's are (`instance.id`).
    #[serde(default)]
    pub instance: Map<String, Value>,
    /// Which of what it hears this run was begun for, as its handler is
    /// called (`heard-1`, `heard-2`, …, in the order its meta says them);
    /// empty for the main run. Beside the design, since two of what one
    /// behaviour hears may both be woken by one event.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub by: String,
    /// What the factory's profile says of itself (`name`, `vars`), as its
    /// owner set it: what every run there may read.
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub profile: Value,
    /// The environment it runs under (`name`, its variables), where it
    /// runs under one.
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub environment: Value,
    /// The run it is asked for: its `id` and which of its runs it is
    /// (`flow`: `main`, `on.<handler>`, `on_update`), as a text's `run.id`.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub run: Map<String, Value>,
    /// What its instance was before it was carried over, in the run that
    /// carries it (`version`, `revision`, `state`, `params`), as a text's
    /// `was` in `on_update`; nothing in any other run.
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub was: Value,
}

/// One decision of the run, as it stands.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Done {
    pub key: String,
    #[serde(rename = "do")]
    pub does: String,
    pub status: DoneStatus,
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub output: Value,
    /// Why it failed, as a sentence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// Which try of its step it is, or was, at (a text's `attempts`).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub attempts: u32,
    /// How long its step took, where it has ended (a text's `duration_ms`):
    /// what its record says, the same however often it is asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<i64>,
}

fn is_zero(count: &u32) -> bool {
    *count == 0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DoneStatus {
    #[serde(rename = "in hand")]
    InHand,
    #[serde(rename = "ended")]
    Ended,
    #[serde(rename = "failed")]
    Failed,
}

impl View {
    /// The view as `next` is handed it.
    pub fn to_value(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }

    /// The decision of this run called `key`, where there is one.
    pub fn done(&self, key: &str) -> Option<&Done> {
        self.done.iter().find(|done| done.key == key)
    }

    /// How many decisions are in hand.
    pub fn in_hand(&self) -> usize {
        self.done.iter().filter(|done| done.status == DoneStatus::InHand).count()
    }
}

impl Done {
    /// What it gave, where it ended.
    pub fn ended(&self) -> Option<&Value> {
        (self.status == DoneStatus::Ended).then_some(&self.output)
    }
}
