//! How long after its last request an external agent with no stream open reads as working (decision 0045, card 1490):
//! the factory's setting `agent.active_for`, 15 minutes unless said (`slotted::external::ACTIVE_FOR`), kept in `kv`
//! (`slotted::external::SETTINGS`), which a copy keeps. Said by whoever may change agents, never by an external agent,
//! which would say how long it itself reads as at work. The row and `agent.active_for.set` are one write, and it holds
//! at once: every agent working is watched again by it (`crate::connected`).

use journal::Journal;
use kernel::{Error, Principal, Result, Source};
use serde_json::json;
use slotted::external::{ACTIVE_FOR, ACTIVE_FOR_KEY, ACTIVE_FOR_MOST, SETTINGS, active_for_said};

use crate::Agents;

/// What the factory keeps of `agent.active_for`, in milliseconds: the usual where nothing is kept.
pub(crate) async fn kept(journal: &Journal) -> u64 {
    match journal.kv_get(SETTINGS, ACTIVE_FOR_KEY).await {
        Ok(Some(kept)) => kept["ms"].as_u64().unwrap_or(ACTIVE_FOR.as_millis() as u64),
        _ => ACTIVE_FOR.as_millis() as u64,
    }
}

/// `agent.active_for` as the API and the command line say it: what it is, the usual, and the most it may be, each in
/// milliseconds.
pub fn said(ms: u64) -> serde_json::Value {
    json!({
        "active_for": ms,
        "usual": ACTIVE_FOR.as_millis() as u64,
        "most": ACTIVE_FOR_MOST.as_millis() as u64,
    })
}

impl Agents {
    /// How long after its last request an external agent with no stream open reads as working, in milliseconds.
    pub fn active_for(&self) -> u64 {
        self.inner.presence.active_for()
    }

    /// Says how long after its last request an external agent with no stream open reads as working: `said` as people
    /// write a duration (`15m`; `0s` for never, connected only by a stream), or `usual`. Whoever may change agents
    /// says it, never an external agent. The row and `agent.active_for.set` are one write; what it is now.
    pub async fn keep_active_for(&self, said: &str, by: &Principal) -> Result<u64> {
        by.require("agents:write")?;
        if self.inner.hand.outside(&by.actor()) {
            return Err(Error::denied(format!(
                "{} is an external agent, and how long an external agent reads as working is said by somebody who \
                 may change agents, never by one of them",
                by.id
            )));
        }
        let ms = active_for_said(said)?;
        let (source, by_whom) = (Source::actor(by.actor()), by.actor());
        self.inner
            .journal
            .write(move |writing| {
                writing.keep(SETTINGS, ACTIVE_FOR_KEY, &json!({ "ms": ms, "by": by_whom }))?;
                writing.say("agent.active_for.set", source, json!({ "active_for": ms }))?;
                Ok(())
            })
            .await?;
        self.inner.presence.active_for_now(ms);
        Ok(ms)
    }
}
