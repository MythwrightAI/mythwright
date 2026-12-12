//! A card taken off its board into the Trash, and given back from it: what
//! waited on it is let go of, and waits on it again (card 1342).
//!
//! A card that waits on one in the Trash keeps naming it in its `after`,
//! as any relation keeps naming a record taken away, so that given back
//! the two are whole again. What reads what a card waits on reads one in
//! the Trash as waited on by nobody: the fleet's round (`board.after`), a
//! blocked start (`Board::blocking`), a board that frees cards
//! (`Board::left`) and the client. So a card taken away frees what waited
//! on it: those of other boards are told to look again, as a move tells
//! them, and a board that frees cards to Ready moves those of its Backlog
//! that wait on nothing else. Given back, every card that names it is told
//! to look again (`after.again`), so that one that says what it waits for
//! says this card again. Both are a second write after the one that moves
//! the card, as a move's are (`freed`); a card taken away has those it
//! frees moved before it is answered (card 1359), and a daemon stopped
//! between the two looks again as it starts (`crate::unsaid`, and
//! `std/cards`' look at every card that says it waits).

use kernel::{Principal, Result, Source};
use serde_json::{Value, json};

use super::{Board, FREED_TRASHED, may_act};
use crate::collections::Say;
use crate::models::Card;

/// What taking a card into the Trash came to.
#[derive(Clone, Debug, Default)]
pub struct Removed {
    /// What it is in the Trash; nothing where the factory keeps nothing deleted.
    pub trash: Option<String>,
    /// The cards not done that waited on it, as whoever took it away may read
    /// them (`Board::across`'s words: id, project, title, column), which wait
    /// on it no more: each in the column it is in once freed.
    pub waited: Vec<Value>,
    /// How many more waited on it that they may not read, said only as a count.
    pub unseen: usize,
}

impl Board {
    /// Deletes a card, into the Trash: what it is there, where it is kept,
    /// and what waited on it.
    pub async fn remove(&self, id: &str, by: &Principal) -> Result<Removed> {
        by.require("board:write")?;
        let (board, record) = self.card(id).await?;
        let card = Card::read(record.data.clone());
        may_act(&card, by, None, id)?;
        let data = json!({ "id": record.id, "project": record.project, "status": card.status });
        let removed = Say::new("board.item.removed", (Source::actor(by.actor()), data));
        // What it waited on is no card's once it is gone: let go of under the turn a ring is looked for under, and
        // each card of another board that waited on it is told to look again (card 1079).
        let across = self.collections.holding_across().await?;
        let trash = self.collections.trash_saying(&board, &record, vec![removed], by).await?.trash;
        self.collections.across.kept(&record.id, &record.project, Vec::new());
        drop(across);
        let waiting = self.collections.waiting_on(&record.id).await?;
        // Freed before it is answered (card 1359), with no turn held here: each card freed takes its own. Left to a
        // task after the answer, the board was read again whenever that task came to run, so a `freed` chosen after
        // the delete answered moved a card the delete had left. Each move is its own write with its event, as a
        // move's are; one that fails is not the delete's failure, which is kept, and a daemon stopped before the
        // moves makes them as it starts (`crate::unsaid`).
        self.tell_elsewhere(&record.project, &waiting).await;
        for (_, other) in &waiting {
            let _ = self.free(other, None, FREED_TRASHED).await;
        }
        // Read once they were freed, so that each is said where it now is.
        let (mut waited, mut unseen) = (Vec::new(), 0);
        for (_, other) in &waiting {
            match self.seen(other, by).await? {
                Some(seen) if seen["done"] == true => {}
                Some(seen) => waited.push(seen),
                None => unseen += 1,
            }
        }
        Ok(Removed { trash, waited, unseen })
    }

    /// After the card `id` was given back from the Trash: every card that
    /// names it in what it waits on, of any board, is told to look again.
    pub async fn given_back(&self, id: &str) -> Result<()> {
        for (project, other) in self.collections.waiting_on(id).await? {
            // Not which card it was: whoever hears this may not read that board (card 1119).
            let data = json!({ "card": other, "project": project });
            self.journal.emit("after.again", Source::actor("system"), data).await?;
        }
        Ok(())
    }
}
