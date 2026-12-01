//! A turn's list of tasks, as its program says it (`extensions::planned`),
//! said to whoever follows the turn each time it changes: the whole list,
//! each task's words and how far it has got (`agent.planned`). It is said
//! as what its program prints is (`agent.output`), as it comes and kept
//! nowhere: a turn that ends takes its plan with it, and a page opened
//! while it goes is told the next time it changes.

use std::sync::Arc;

use extensions::planned::{Planned, Task};
use journal::Journal;
use kernel::Source;
use serde_json::json;

use crate::Slot;
use crate::turns::TurnInfo;

/// What says `turn`'s plan each time it changes. `unsaid` takes out of
/// its words whatever the turn's program was handed, should it repeat it.
pub(crate) fn telling(
    journal: &Journal,
    slot: &Slot,
    turn: &TurnInfo,
    unsaid: impl Fn(&str) -> String + Send + Sync + 'static,
) -> Planned {
    let journal = journal.clone();
    let (name, id, thread) = (slot.name.clone(), turn.id.clone(), turn.thread.clone());
    let (project, takes) = (slot.project.clone(), turn.takes());
    Arc::new(move |plan: &[Task]| {
        let tasks: Vec<_> =
            plan.iter().map(|task| json!({ "words": unsaid(&task.words), "state": task.state })).collect();
        let mut data = json!({ "slot": name, "turn": id, "tasks": tasks });
        if let Some(project) = &project {
            data["project"] = json!(project);
        }
        if !thread.is_empty() {
            data["thread"] = json!(thread);
        }
        // Of a turn of a kept channel, to that channel's members, as what it prints is.
        let source = Source::actor(format!("agent:{name}")).taking(takes.as_deref());
        journal.emit_ephemeral("agent.planned", source, data);
    })
}
