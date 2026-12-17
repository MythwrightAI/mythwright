//! What an agent was refused, counted by where the refusal came from, so
//! that a person can see which of them stand in its way, and what changes
//! when a setting does. Each is said as an event (`agent.refused`) and
//! counted as the measurement of that name, by agent, program, project,
//! where it came from and what kind of thing was refused: never what was
//! asked with, which may hold anything.
//!
//! Where a refusal comes from, as far as it can be seen here:
//! - [`ASKED`]: its program would have asked leave and nobody was there to
//!   give it, as its package says its program tells (a tool's name);
//! - [`SCOPES`]: the daemon refused what the agent's key asked of it (the
//!   route, by its pattern and method);
//! - [`PERSON`]: it asked a person for a change it may not make itself.
//!
//! Two are not counted, since nothing here can see them for certain: what a
//! program's own sandbox refused (its output says a command failed, not
//! why), and what the wall refused (the program meets a folder it cannot
//! write, and says so, if at all, in its own words).

use journal::Journal;
use kernel::Source;
use serde_json::json;

use crate::Agents;

/// Its program would have asked leave, with nobody there to give it.
pub const ASKED: &str = "asked";
/// The daemon refused what the agent's key asked of it.
pub const SCOPES: &str = "scopes";
/// It asked a person for a change it may not make itself.
pub const PERSON: &str = "person";

impl Agents {
    /// Counts and says that the agent `name` was refused `count` times,
    /// from `source`, things of `kind`; in `turn`, where that is known.
    pub async fn refused(&self, name: &str, source: &str, kind: &str, count: usize, turn: Option<&str>) {
        if count == 0 {
            return;
        }
        let slot = self.find(name).await.ok().flatten();
        let (adapter, project) = match &slot {
            Some(slot) => (slot.adapter.clone(), slot.project.clone().unwrap_or_default()),
            None => Default::default(),
        };
        let labels = [
            ("slot", name),
            ("adapter", adapter.as_str()),
            ("project", project.as_str()),
            ("source", source),
            ("kind", kind),
        ];
        counted(&self.inner.journal, &labels, count);
        let mut said =
            json!({ "slot": name, "program": adapter, "source": source, "kind": kind, "count": count });
        if !project.is_empty() {
            said["project"] = json!(project);
        }
        if let Some(turn) = turn {
            said["turn"] = json!(turn);
        }
        let _ = self.inner.journal.emit("agent.refused", Source::actor(format!("agent:{name}")), said).await;
    }
}

/// Each refusal is one measurement, so that `mw metrics agent.refused`
/// counts them.
fn counted(journal: &Journal, labels: &[(&str, &str)], count: usize) {
    for _ in 0..count {
        journal.measure("agent.refused", labels, 1.0, true);
    }
}
