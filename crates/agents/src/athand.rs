//! What an agent has in hand and what waits for it, as somebody may be
//! shown it: the turn at work, and those queued behind it in the order
//! they are taken. A page that opens after a turn began learns from
//! this that the agent is at work, and what a message it waits on
//! answers, which the events that say so went by before it was open.
//!
//! Of one agent ([`Agents::at_hand`]) each file that may hold its turns
//! is asked once. Of every agent at once ([`Agents::at_hand_of_each`],
//! for the list of agents a page reads as it starts) each file is asked
//! once for all the agents it may hold turns of, not once for each: an
//! agent nothing is known of may have turns in any file, so twenty such
//! agents in a factory of twenty-two files were 440 questions, one after
//! another, and the page drew nothing until they were answered (card 1319).

use std::collections::{BTreeMap, HashMap};

use journal::Journal;
use kernel::{Principal, Result};

use crate::kept::opened;
use crate::turns::{TURN, read_turn};
use crate::{Agents, Slot, TurnInfo};

pub use slotted::athand::{Hand, Held};

/// How many agents' names are asked of a file in one question: far
/// under what SQLite lets one statement be handed.
const NAMES_AT_ONCE: usize = 500;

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
        let turns: Vec<TurnInfo> =
            self.of_each(self.may_hold(slot), asked).await?.into_iter().flatten().collect();
        let since = self.since(slot).await;
        self.hand_of(turns, since, by, &mut HashMap::new()).await
    }

    /// What each of `slots` has in hand, by its name, as [`Agents::at_hand`]
    /// says of each: each file that may hold a turn of any of them asked
    /// once, of the index of turns by slot and status, for the turns not
    /// yet over of every one of them it may hold.
    pub async fn at_hand_of_each(&self, slots: &[&Slot], by: &Principal) -> Result<HashMap<String, Hand>> {
        // Which agents each file is asked of, by the file's name: those it
        // may hold a turn of, as `may_hold` says of each.
        let mut asked_of: BTreeMap<String, (Journal, Vec<String>)> = BTreeMap::new();
        for slot in slots {
            for journal in self.may_hold(&slot.name) {
                let (_, names) =
                    asked_of.entry(journal.name().to_string()).or_insert_with(|| (journal, Vec::new()));
                names.push(slot.name.clone());
            }
        }
        let mut found: HashMap<String, Vec<TurnInfo>> = HashMap::new();
        for (_, (journal, names)) in asked_of {
            for some in names.chunks(NAMES_AT_ONCE) {
                let some = some.to_vec();
                let rows = journal.db().call(move |connection| in_hand_of(connection, &some)).await?;
                for turn in rows {
                    found.entry(turn.slot.clone()).or_default().push(turn);
                }
            }
        }
        let mut reads = HashMap::new();
        let mut hands = HashMap::with_capacity(slots.len());
        for slot in slots {
            let turns = found.remove(&slot.name).unwrap_or_default();
            hands.insert(slot.name.clone(), self.hand_of(turns, slot.since, by, &mut reads).await?);
        }
        Ok(hands)
    }

    /// `turns` of one agent, listed to `by`, made what it has in hand:
    /// those after `since` in the order they were asked, none of a project
    /// `by` does not open (`crate::kept::opened`), each of a channel `by`
    /// does not read without its words. Whether `by` reads a channel is kept in `reads`
    /// for whoever asks of several agents.
    async fn hand_of(
        &self,
        mut turns: Vec<TurnInfo>,
        since: i64,
        by: &Principal,
        reads: &mut HashMap<String, bool>,
    ) -> Result<Hand> {
        turns.retain(|turn| turn.nth > since && opened(turn.project.as_deref(), true, &by.opens));
        turns.sort_by_key(|turn| turn.nth);
        let channels = &self.inner.studio.channels;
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

/// The turns not yet over of each of `names` that one file holds: one
/// question, which the index of turns by slot and status answers a name
/// at a time.
fn in_hand_of(connection: &mut rusqlite::Connection, names: &[String]) -> rusqlite::Result<Vec<TurnInfo>> {
    let marks = vec!["?"; names.len()].join(", ");
    let mut statement = connection.prepare(&format!(
        "SELECT {TURN} FROM turns WHERE slot IN ({marks}) AND status IN ('queued', 'running', 'answered')"
    ))?;
    let rows = statement.query_map(rusqlite::params_from_iter(names), read_turn)?;
    rows.collect()
}
