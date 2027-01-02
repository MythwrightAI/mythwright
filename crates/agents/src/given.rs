//! A card given to an external agent is told in its box, once (`given`; decision 0023, E0 of
//! `docs/design/external-agents.md`).
//!
//! Nothing is started for an agent this factory does not start, so a card given to it waits in its box: one line a
//! card, about the card and opening it, from whoever gave it. Its words are "Ada gave you shop-12"; where a
//! blueprint's step gave it, the card's own history words, which the change says (`worded.assignee`): "shop-12:
//! assigned it to walls · by the rule for Ready". Whoever gives it a card by any door is heard here, a board's rule
//! (`agent.assign`) among them, so the line is the one telling. The agent giving itself a card is told nothing.
//!
//! **Heard** from `board.item.updated` whose `changed` holds `assignee`, in every journal: a card is never made with
//! an assignee. Whether the assignee is an external agent is asked of the agents' keeper's set in memory
//! (`Hand::outside`), so that every other change of a card reads nothing; only one that set names is read, to see
//! that it is in.
//!
//! **Once.** Each telling is one write of the factory's journal: the line, `inbox.told`, and where this has heard to
//! (`kv` `agents`/`given`). An event that tells nobody writes nothing, and where it has heard to is kept besides
//! every [`KEPT_EVERY`] events, as the notices' is. The line is told by the event, so the same event heard again after
//! a stop tells nothing, and a card given to it again later raises the same line. Where nothing was kept yet, what
//! is kept first is where the journals were as this began, so a stop before its first telling loses nothing.
//!
//! **Shown** only while its agent may read the card: a line of a record it may not read is passed over
//! (`talk::inbox::passed_over`), so an agent that holds its `inbox` alone sees none until it may read the board.

use journal::Places;
use kernel::Event;
use serde_json::Value;
use studio::inbox::{Kind, Tell};

use crate::Agents;

/// Where in `kv` what this has heard to is kept: a namespace a copy of the factory forgets.
const PLACE: (&str, &str) = ("agents", "given");
/// How many events that told nobody are heard before where this has heard to is kept besides.
const KEPT_EVERY: usize = 500;
/// Why a line of a card given is in a box.
const WHY: &str = "given";

impl Agents {
    /// Tells each external agent of a card given to it, for the life of the agents, from where this had heard to.
    /// Where nothing was kept, where the journals are now is kept first, before this returns: whatever is written
    /// from then on is heard, by this daemon or, should it stop before it tells, by the next.
    pub async fn follow_given(&self) {
        let journal = self.inner.journal.clone();
        let kept = journal.kv_get(PLACE.0, PLACE.1).await.ok().flatten();
        let from = match kept.as_ref().and_then(Places::from_kept) {
            Some(from) => from,
            None => {
                let begun = journal.now();
                let _ = journal.kv_set(PLACE.0, PLACE.1, &begun.kept()).await;
                begun
            }
        };
        let agents = self.clone();
        self.spawn(async move { agents.tell_givings(from).await });
    }

    async fn tell_givings(self, from: Places) {
        let journal = self.inner.journal.clone();
        let mut heard = journal.follow_every(from, "board.item.updated");
        let mut since = 0;
        while let Ok(event) = heard.next().await {
            let at = heard.places().kept();
            let told = match self.given_to(&event).await {
                Some(tell) => self.tell_given(tell, at.clone(), event.ts).await,
                None => false,
            };
            since = if told { 0 } else { since + 1 };
            if since >= KEPT_EVERY {
                let _ = journal.kv_set(PLACE.0, PLACE.1, &at).await;
                since = 0;
            }
        }
    }

    /// The line `event` tells, where it gives a card to an external agent that is in, by anybody but that agent.
    async fn given_to(&self, event: &Event) -> Option<Tell> {
        let data = &event.data;
        let changed = data.get("changed").and_then(Value::as_array)?;
        if !event.is_durable() || !changed.iter().any(|one| one == "assignee") {
            return None;
        }
        let to = data.get("assignee").and_then(Value::as_str)?;
        if !self.inner.hand.outside(to) {
            return None;
        }
        let by = data.get("by").and_then(Value::as_str).or(event.source.actor.as_deref()).unwrap_or_default();
        let slot = self.find(to.strip_prefix("agent:")?).await.ok().flatten()?;
        if by == to || !slot.external() || !slot.active {
            return None;
        }
        let card = data.get("id").and_then(Value::as_str)?;
        // A step's giving is said in the card's history words; a person's (making it the card's worker among them,
        // which words it too), as theirs.
        let step = data.get("through").is_some_and(|through| !through.is_null());
        let worded =
            data.pointer("/worded/assignee").and_then(Value::as_str).filter(|words| !words.is_empty());
        let says = match (step, worded) {
            (true, Some(words)) => format!("{card}: {words}"),
            _ => format!("{} gave you {card}", self.called(by).await),
        };
        Some(Tell {
            owner: to.to_string(),
            kind: Kind::Given,
            about: card.to_string(),
            place: card.to_string(),
            from: by.to_string(),
            why: WHY.to_string(),
            says: Some(says),
            said_by: Some(event.seq.to_string()),
            parts: None,
            agent: None,
            noticed: None,
            project: None,
        })
    }

    /// Tells `tell` and keeps `place` in the same write: whether that was written.
    async fn tell_given(&self, tell: Tell, place: Value, at: i64) -> bool {
        let inbox = self.inner.studio.channels.inbox.clone();
        let wrote = self.inner.journal.write(move |writing| {
            inbox.tell_in(writing, &tell, at)?;
            writing.keep(PLACE.0, PLACE.1, &place)
        });
        wrote.await.is_ok()
    }
}
