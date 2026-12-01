//! What an agent has in hand and what waits for it, as somebody may be
//! shown it: the turn at work, and those queued behind it in the order
//! they are taken. A page that opens after a turn began learns from
//! this that the agent is at work, and what a message it waits on
//! answers, which the events that say so went by before it was open.

use std::collections::HashMap;

use kernel::{Principal, Result};
use serde::Serialize;

use crate::turns::{TURN, read_turn};
use crate::{Agents, TurnInfo};

/// A turn not over, as it is handed out: where it was asked and what
/// it answers, and when it was asked and begun.
#[derive(Clone, Debug, Serialize)]
pub struct Held {
    pub turn: String,
    pub kind: String,
    pub channel: Option<String>,
    pub thread: String,
    pub reply_to: Option<String>,
    pub card: Option<String>,
    pub created: i64,
    pub started: Option<i64>,
}

/// What an agent has in hand, and what waits for it in the order it is taken.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Hand {
    pub working: Option<Held>,
    pub waiting: Vec<Held>,
}

impl Held {
    fn of(turn: &TurnInfo) -> Held {
        Held {
            turn: turn.id.clone(),
            kind: turn.kind.clone(),
            channel: turn.channel.clone(),
            thread: turn.thread.clone(),
            reply_to: turn.reply_to.clone(),
            card: turn.labels.get("card").cloned(),
            created: turn.created,
            started: turn.started,
        }
    }
}

impl Agents {
    /// `slot`'s turns not yet over: the one at work (or answered and not
    /// yet said to have ended), and those queued, in the order they were
    /// asked. One of a channel kept to its members that `by` does not
    /// read is handed with nothing of where or what, as in
    /// [`Agents::turns_for`].
    pub async fn at_hand(&self, slot: &str, by: &Principal) -> Result<Hand> {
        let lookup = slot.to_string();
        // Of the index of turns by slot and status, so that what is read
        // is these and nothing more, however many turns are over.
        let asked = move |connection: &mut rusqlite::Connection| {
            let mut statement = connection.prepare_cached(&format!(
                "SELECT {TURN} FROM turns WHERE slot = ?1 AND status IN ('queued', 'running', 'answered')"
            ))?;
            let rows = statement.query_map([&lookup], read_turn)?;
            rows.collect::<rusqlite::Result<Vec<_>>>()
        };
        let mut turns: Vec<TurnInfo> =
            self.of_each(self.may_hold(slot), asked).await?.into_iter().flatten().collect();
        let since = self.since(slot).await;
        turns.retain(|turn| turn.nth > since);
        turns.sort_by_key(|turn| turn.nth);
        let channels = &self.inner.studio.channels;
        let mut reads: HashMap<String, bool> = HashMap::new();
        let mut hand = Hand::default();
        for turn in turns {
            let queued = turn.status == "queued";
            let whole = match &turn.kept {
                None => true,
                Some(kept) => match reads.get(kept) {
                    Some(may) => *may,
                    None => {
                        let may = channels.may_read(kept, by).await.is_ok();
                        reads.insert(kept.clone(), may);
                        may
                    }
                },
            };
            let turn = Held::of(&if whole { turn } else { turn.without_its_words() });
            if queued {
                hand.waiting.push(turn);
            } else if hand.working.is_none() {
                hand.working = Some(turn);
            }
        }
        Ok(hand)
    }
}
