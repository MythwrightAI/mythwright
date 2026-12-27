//! An inactive slot alone does not say whether the agent lost its cards.
//! A role applies its agent with "leave" when it drops the name. Stopping
//! the agent by hand leaves that definition alone.
use behaviour::{ActionSpec, ValueType as T};
use kernel::Result;
use runner::{ProcessFilter, Registry};
use serde_json::json;

use crate::Agents;
use crate::actions::{add, text};

#[derive(PartialEq)]
pub(crate) enum Keeps {
    Yes,
    Stopped,
    Gone,
}

impl Agents {
    pub(crate) async fn keeps_card(&self, assignee: &str) -> Result<Keeps> {
        let Some(name) = deciding::rules::an_agent(assignee) else { return Ok(Keeps::Yes) };
        let Some(slot) = self.find(name).await? else { return Ok(Keeps::Gone) };
        if slot.active || slot.leaving {
            return Ok(Keeps::Yes);
        }
        let Some(project) = slot.project else { return Ok(Keeps::Stopped) };
        let Some(engine) = self.inner.engine.get().and_then(|weak| weak.upgrade()) else {
            return Ok(Keeps::Stopped);
        };
        // A slot with no more holds can have finished its last application.
        // Read what was written even while its conductor is starting.
        let filter = ProcessFilter {
            project: Some(project),
            behaviour: Some("std/agent".into()),
            limit: 100_000,
            ..Default::default()
        };
        let instances = engine.processes_written(filter).await?;
        let last = instances.iter().filter(|one| one.key == name).max_by_key(|one| one.updated);
        Ok(if last.is_some_and(|one| one.parent.is_some() && text(&one.params, "leave").is_some()) {
            Keeps::Gone
        } else {
            Keeps::Stopped
        })
    }
}

pub(crate) fn register(registry: &mut Registry, agents: &Agents) {
    add(
        registry,
        agents,
        ActionSpec::new(
            "agent.released",
            "Whether a card's agent was removed or let go by its role, and whether the role can take work.",
        )
        .required("id", T::String, "the card")
        .required("role", T::String, "the role that works the card")
        .capability("board:read")
        .capability("agents:read")
        .output("assignee", "the assignee checked")
        .output("released", "whether its agent is gone")
        .output("stopped", "whether the agent was stopped but keeps the card")
        .output("staffed", "whether the role has an agent that can take work")
        .idempotent(),
        |agents, cx, args| async move {
            let id = text(&args, "id").unwrap_or_default();
            let role = text(&args, "role").unwrap_or_default();
            let (board, record) = agents.inner.studio.board.card(&id).await?;
            board.may_read(cx.principal())?;
            let card = studio::board::item(record);
            let keeps = agents.keeps_card(card.assignee.as_deref().unwrap_or_default()).await?;
            let staffed = agents.available(Some(&card.project), Some(&role)).await?.is_some();
            Ok(json!({
                "stopped": keeps == Keeps::Stopped, "released": keeps == Keeps::Gone,
                "staffed": staffed, "assignee": card.assignee,
            }))
        },
    );
}
