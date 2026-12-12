//! Bringing an agent into a channel to answer there, from a blueprint (`channel.bring`), and asking first whether
//! each of some agents could be brought into a channel kept to its members (`channel.may_bring`): what a blind
//! council does as it is applied and as its session hands each seat a ballot in a channel of its own (card 1076, P3
//! of `docs/design/councils.md`).
//!
//! `channel.bring` takes `agents:write` of whoever applied it, as the route that brings an agent in does
//! ([`Agents::bring_in`]): bringing an agent somewhere changes where it may be asked and what its key opens while it
//! is, which is changing the agent. It is asked in the handler, not as the action's capability, so that a blueprint
//! that may bring an agent in only some of the time (an open council never does) is applied by whoever may write
//! the channel, and refused only where it does bring one. The agent comes in to answer only
//! ([`studio::Channels::bring_asked`]): what is said there naming nobody asks it nothing.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::{Principal, Result};
use runner::{ActionError, Registry};
use serde_json::json;

use crate::Agents;
use crate::actions::{add, listed, text};

/// What bringing an agent in takes of whoever does it, beside writing the channel.
const TAKES: &str = "agents:write";

pub(crate) fn register(registry: &mut Registry, agents: &Agents) {
    add(
        registry,
        agents,
        ActionSpec::new(
            "channel.bring",
            "Bring an agent into a channel to answer what it is asked there, as whoever applied this, who may \
             change agents and write in that channel: of one kept to its members, one of them, and only an agent \
             that may be in one. Brought in already, nothing changes.",
        )
        .required("channel", T::String, "the channel, by its id or name")
        .required("agent", T::String, "the agent, by its name")
        .capability("channels:write")
        .output("brought", "whether it was brought in now: false where it was in it already")
        .idempotent(),
        |agents, cx, args| async move {
            let channel = text(&args, "channel").ok_or_else(|| ActionError::new("`channel` names the channel"))?;
            let agent = text(&args, "agent").ok_or_else(|| ActionError::new("`agent` names the agent"))?;
            let brought = agents.seat_in(&channel, &agent, cx.principal()).await?;
            if brought {
                cx.log('s', &format!("brought `{agent}` in to answer there"));
            }
            Ok(json!({ "brought": brought }))
        },
    );
    add(
        registry,
        agents,
        ActionSpec::new(
            "channel.may_bring",
            "Say whether each of some agents could be brought into a channel kept to its members as things stand, \
             and whether whoever applied this may bring one in: what keeps each out that could not be, and the \
             way out. Nothing is changed.",
        )
        .required("agents", T::List, "the agents, by name")
        .capability("agents:read")
        .output("held", "whether whoever applied this holds `agents:write`, which bringing an agent in takes")
        .output(
            "out",
            "each agent that could not be, as `agent`, `why` (what is so of it), `rule` and `way` (what would let \
             it be); none where every one could",
        )
        .idempotent(),
        |agents, cx, args| async move {
            let names = listed(&args, "agents").unwrap_or_default();
            let mut out = Vec::new();
            for name in names {
                let slot = agents.slot(&name).await?;
                if let Some((why, rule, way)) = agents.kept_out(&slot) {
                    out.push(json!({ "agent": name, "why": why, "rule": rule, "way": way }));
                }
            }
            Ok(json!({ "held": cx.principal().can(TAKES), "out": out }))
        },
    );
}

impl Agents {
    /// Brings the agent called `name` into `channel` as `by`, to answer there ([`Agents::reports_in`]), refusing
    /// where it may not be in it rather than passing it over; and only for whoever may change agents, as
    /// [`Agents::bring_in`] asks. Whether it was brought in now.
    pub async fn seat_in(&self, channel: &str, name: &str, by: &Principal) -> Result<bool> {
        by.require(TAKES)?;
        let channels = &self.inner.studio.channels;
        let (reader, found) = channels.writable(channel, by).await?;
        let actor = format!("agent:{name}");
        if found.members.iter().any(|member| member.actor == actor) {
            return Ok(false);
        }
        let _held = self.inner.choosing.lock().await;
        let slot = self.slot(name).await?;
        self.may_be_in(&reader, &slot)?;
        channels.bring_asked(&reader, &found.id, &slot.name).await?;
        Ok(true)
    }
}
