//! Who has a card just now: each turn not over whose conversation names a
//! card (`lane:<card>`, `review:<card>:<seat>`, `card:<card>` and the rest of
//! `deciding::spent::CONVERSATIONS`), waiting in its agent's queue or in hand.
//!
//! It is read from the turns themselves, which are what an agent having a
//! card is: a turn is written as queued, begun and ended in the same write
//! that says so (`crate::together`), so what this reads and what
//! `agent.turn.queued`, `.started` and `.finished` say of the same turns
//! never disagree, a page that read this and follows those is right as
//! they are heard, and a daemon started again reads the turns it took up
//! as they are. Nothing is kept for it.

use std::collections::HashMap;

use kernel::{Principal, Result};
use serde::Serialize;
use serde_json::{Value, json};

use crate::Agents;

/// A turn on a card that is not over.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Holding {
    pub turn: String,
    /// The agent whose turn it is.
    pub slot: String,
    /// The card its conversation names.
    pub card: String,
    /// The conversation, which says how the agent has the card.
    pub thread: String,
    /// Whether it waits in the agent's queue, not yet begun.
    pub waiting: bool,
}

/// The card a conversation is about, where it is about one: a card's own
/// conversation (`card:<card>`, what is said on it) or one of those held
/// about a card for its work, each the word and then the card and, for some,
/// a seat or a way after it. A card's id has no `:` in it.
pub fn card_in(thread: &str) -> Option<&str> {
    let (word, rest) = thread.split_once(':')?;
    let about = word == crate::carded::THREAD.trim_end_matches(':')
        || deciding::spent::CONVERSATIONS.iter().any(|(said, _)| *said == word);
    let card = rest.split(':').next()?;
    (about && !card.is_empty()).then_some(card)
}

/// Names the card the conversation `thread` is about in what is said of a
/// turn of it (`card`), by the one rule above; nothing is added for one about
/// no card. The thread beside it names the same card to the same readers.
pub(crate) fn names_card(data: &mut Value, thread: &str) {
    if let Some(card) = card_in(thread) {
        data["card"] = json!(card);
    }
}

impl Agents {
    /// Every turn on a card that is not over, of every agent, in the order
    /// they were asked, as `by` may be told of them: one of a kept channel
    /// `by` does not read is left out, as what is said of it is never said
    /// to them. Each agent's are asked of the index of turns by agent and
    /// status, so what is read is those turns, however many have ended.
    pub async fn on_cards(&self, by: &Principal) -> Result<Vec<Holding>> {
        let slots: Vec<String> = self.slots().await?.into_iter().map(|slot| slot.name).collect();
        let asked = move |connection: &mut rusqlite::Connection| {
            let mut statement = connection.prepare_cached(
                "SELECT id, slot, thread, status, kept, coalesce(nth, rowid) FROM turns
                 WHERE slot = ?1 AND status IN ('queued', 'running', 'answered')",
            )?;
            let mut found = Vec::new();
            for slot in &slots {
                let rows = statement.query_map([slot], |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, Option<String>>(4)?,
                        row.get::<_, i64>(5)?,
                    ))
                })?;
                found.extend(rows.collect::<rusqlite::Result<Vec<_>>>()?);
            }
            Ok(found)
        };
        let mut found: Vec<_> =
            self.of_each(self.every_turns(), asked).await?.into_iter().flatten().collect();
        found.sort_by_key(|(_, _, _, _, _, nth)| *nth);
        found.dedup_by(|one, other| one.0 == other.0);
        let channels = &self.inner.studio.channels;
        let mut leave: HashMap<String, bool> = HashMap::new();
        let mut held = Vec::new();
        for (turn, slot, thread, status, kept, _) in found {
            let Some(card) = card_in(&thread).map(str::to_string) else { continue };
            if let Some(kept) = kept {
                let reads = match leave.get(&kept) {
                    Some(reads) => *reads,
                    None => {
                        let reads = channels.may_read(&kept, by).await.is_ok();
                        leave.insert(kept, reads);
                        reads
                    }
                };
                if !reads {
                    continue;
                }
            }
            held.push(Holding { turn, slot, card, thread, waiting: status == "queued" });
        }
        Ok(held)
    }
}
