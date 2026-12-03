//! `agent.answer`: what an agent answered in a turn that has ended, read by
//! the turn's id, for a behaviour that takes it up in place of asking the
//! agent again (a request whose blueprint failed after its agent had
//! answered: `mw design recover`).

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use conductor::{ActionError, Registry};
use serde_json::json;

use crate::Agents;
use crate::actions::{add, text};

/// The action's name.
pub const ANSWER: &str = "agent.answer";

/// Adds `agent.answer`.
pub(crate) fn register(registry: &mut Registry, agents: &Agents) {
    add(
        registry,
        agents,
        ActionSpec::new(
            ANSWER,
            "What an agent answered in a turn of its that has ended, by the turn's id (`mw agent turns <agent>` lists \
             them): to take an answer up again in place of asking again.",
        )
        .required("turn", T::String, "the turn, by its id")
        // And `channels:read`, asked as it is done: what an agent was asked and answered is the channels' to show, as
        // the route that lists its turns holds.
        .capability("agents:read")
        .output("available", "that there was an answer: always, where this does not fail")
        .output("slot", "the agent that answered")
        .output("reply", "what it said, without the line it chose on")
        .output("decision", "the option it chose, where it was given some; null when it chose none")
        .output("cost_usd", "what the turn cost, where the adapter reports it")
        .idempotent(),
        |agents, cx, args| async move {
            cx.principal().require("channels:read")?;
            let id = text(&args, "turn").unwrap_or_default();
            let turn = agents.turn(&id).await?;
            // One asked in a channel kept to its members is told only to whoever reads that channel.
            if let Some(channel) = &turn.kept {
                agents.inner.studio.channels.may_read(channel, cx.principal()).await?;
            }
            if turn.status != "done" {
                return Err(ActionError::new(format!(
                    "the turn `{id}` has not answered: it is {}{}",
                    turn.status,
                    turn.error.as_deref().map(|why| format!(" ({why})")).unwrap_or_default()
                )));
            }
            Ok(json!({
                "available": true,
                "slot": turn.slot,
                "reply": turn.reply,
                "decision": turn.decision,
                "cost_usd": turn.cost_usd,
            }))
        },
    );
}
