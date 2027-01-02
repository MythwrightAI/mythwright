//! Who leads a card, for whoever is to say something of it to somebody
//! (`record.lead`): the agent that follows what is said on it (`carded`,
//! `kernel::talked`), else an agent the card is given to, and never the
//! one who is to say it. Nobody, where neither is so.
//!
//! A fleet's worker asks the card's lead its questions, and says there
//! what it reports, naming it (`std/asks`): named, an agent that follows
//! the card is asked there, as card talk asks it.

use behaviour::ActionSpec;

use behaviour::ValueType as T;
use kernel::{Principal, Result};
use runner::{ActionError, Registry};
use serde_json::json;
use studio::Item;

use crate::Agents;
use crate::actions::{add, text};
use crate::seenon::Seen;

/// Who leads a card, of those who could be asked there, and why: the first
/// that follows its comments, else the agent it is given to, never `not`.
pub fn lead(
    following: &[String],
    assignee: Option<&str>,
    up: &[String],
    not: &str,
) -> (String, &'static str) {
    if let Some(one) = following.iter().find(|one| *one != not && up.contains(one)) {
        return (one.clone(), "follows");
    }
    match assignee.and_then(|given| given.strip_prefix("agent:")) {
        Some(given) if given != not && up.iter().any(|one| one == given) => (given.to_string(), "given"),
        _ => (String::new(), ""),
    }
}

impl Agents {
    /// Who leads `card` now, never `not`, and why ([`lead`]), as `by` is told it: nobody, where that is an agent they
    /// are not shown and nobody rightly put on the card (`crate::seenon`).
    pub async fn lead_of(&self, card: &Item, not: &str, by: &Principal) -> Result<(String, &'static str)> {
        let (talk, _) = self.following(card).await;
        let slots = self.slots().await.unwrap_or_default();
        let up: Vec<String> = slots
            .iter()
            .filter(|slot| slot.active && !slot.leaving && !slot.external())
            .map(|slot| slot.name.clone())
            .collect();
        let (lead, why) = lead(&talk.following, card.card.assignee.as_deref(), &up, not);
        if !lead.is_empty() {
            let lines = self.inner.studio.collections.history(&card.id).await?;
            if self.seen_on(&lead, &card.id, &lines, by).await? == Seen::Nobody {
                return Ok((String::new(), ""));
            }
        }
        Ok((lead, why))
    }
}

pub(crate) fn register(registry: &mut Registry, agents: &Agents) {
    add(
        registry,
        agents,
        ActionSpec::new(
            "record.lead",
            "Say who leads what is said on a record: the agent that follows what is said on it, else the agent \
             it is given to; never the one who is to say something there, and nobody where neither is so.",
        )
        .required("id", T::String, "the record, a card of a board")
        .arg("not", T::String, "an agent that is not its lead, by name: whoever is to say something to it")
        .capability("board:read")
        .output("lead", "the agent that leads it, by name; empty where nobody does")
        .output(
            "why",
            "`follows`, it follows the card's comments; `given`, the card is given to it; empty for nobody",
        )
        .idempotent(),
        |agents, cx, args| async move {
            let id =
                text(&args, "id").ok_or_else(|| ActionError::new("`id` is the card whose lead is asked"))?;
            let not = text(&args, "not").unwrap_or_default();
            let card =
                agents.inner.studio.board.get(&id).await.map_err(|err| ActionError::new(err.message))?;
            cx.principal().require("board:read").map_err(|err| ActionError::new(err.message))?;
            let (lead, why) = agents.lead_of(&card, &not, cx.principal()).await?;
            Ok(json!({ "lead": lead, "why": why }))
        },
    );
}
