//! What a card's being moved means for the cards that wait on it across
//! boards, and what a board that frees a card does with it (card 1079).
//!
//! A card of another board that waits on the one moved is looked at again
//! by its own board's `std/cards`: `after.again` is said in its project's
//! journal once the move is kept. That is a second write, in another
//! journal (`crate::across` says why it cannot be the move's), so a daemon
//! stopped between the two leaves it unsaid; the look a board's `std/cards`
//! takes at every card that says it waits, as it comes up, is what holds
//! it, and [`Board::settle`] says it again of a card written about when
//! the daemon stopped.
//!
//! A board whose dependency says a card freed goes to Ready (`freed`,
//! `typed::depends::Freed`) has the factory's bot move a card of its
//! Backlog to Ready once the last card it waits on comes to its own
//! board's last column, or goes to the Trash (card 1342: one there is
//! waited on by nobody, as the fleet and a blocked start read it), as
//! whoever chose that, asked again each time: where they may no longer,
//! the card stays and its history says why.

use kernel::{ErrorKind, Principal, Result, Source};
use serde_json::{Value, json};
use typed::depends::{FREED_TO, Freed};

use super::{BOARD, Board, Item, Through, columns_of, item};
use crate::across::named;
use crate::collections::{Collection, Record};

/// What the bot's move of a card a board freed is said to be done by.
pub const FREED_BY: &str = "the board's Waits on";

/// Why it was moved, where the last card it waited on came to its board's last column.
pub(crate) const DONE: &str = "what it waited on is done";
/// Why it was moved, where the last card it waited on went to the Trash (card 1342).
pub(crate) const TRASHED: &str = "nothing it waited on is left: the last went to the Trash";

impl Board {
    /// After `card` was moved from `from`: each card of another board
    /// that waits on it is told to look again, and where it came to its
    /// board's last column, each card that waits on it is moved where its
    /// board frees it.
    pub(crate) async fn came_to(&self, card: &Item, from: &str) -> Result<()> {
        if from == card.status {
            return Ok(());
        }
        let waiting = self.collections.waiting_on(&card.id).await?;
        self.tell_elsewhere(&card.project, &waiting).await;
        if self.columns(&card.project).await?.last() == Some(&card.status) {
            self.frees(&waiting, DONE).await;
            self.finish_parents(card).await?;
        }
        Ok(())
    }

    /// Frees each card of `waiting` where its board frees one, one after
    /// another, as a card done or taken to the Trash does: one whose move
    /// fails stays where it is, and says so in its history with why
    /// (`board.item.stays`), and the rest are freed all the same. A move
    /// done and a card taken away go about it the same way, and neither is
    /// failed by one of them.
    pub(crate) async fn frees(&self, waiting: &[(String, String)], note: &'static str) {
        for (_, id) in waiting {
            if let Err(failed) = self.free(id, None, note).await {
                self.unfreed(id, &failed.message).await;
            }
        }
    }

    /// Says in the history of the card `id` that the bot could not move it
    /// where its board frees it, and why, where the card can be read to say
    /// it of; where it cannot, nothing is there to say it in.
    async fn unfreed(&self, id: &str, why: &str) {
        let Ok((_, record)) = self.card(id).await else { return };
        let _ = self.stays(&item(record), &format!("it could not be moved: {why}")).await;
    }

    /// Says `after.again` of each card of `waiting` on another board than
    /// `of`'s, in that card's project's journal.
    pub(crate) async fn tell_elsewhere(&self, of: &str, waiting: &[(String, String)]) {
        for (project, id) in waiting.iter().filter(|(project, _)| project != of) {
            // Not which card it was: whoever hears this may not read that board (card 1119).
            let data = json!({ "card": id, "project": project });
            let _ = self.journal.emit("after.again", Source::actor("system"), data).await;
        }
    }

    /// The cards `card` waits on that are not done, by their ids: one of
    /// any board is done in its own board's last column, and one that is
    /// gone is waited on by nobody.
    pub(crate) async fn left(&self, card: &Item, by: &str) -> Result<Vec<(Item, bool)>> {
        let mut left = Vec::new();
        for id in named(card.more.get(by)) {
            let other = match self.card(&id).await {
                Ok((board, other)) => (board, item(other)),
                Err(gone) if gone.kind == ErrorKind::NotFound => continue,
                Err(other) => return Err(other),
            };
            if columns_of(&other.0).last() != Some(&other.1.status) {
                let ours = other.1.project == card.project;
                left.push((other.1, ours));
            }
        }
        Ok(left)
    }

    /// Moves the card `id` to Ready where its board frees a card, it is
    /// in Backlog and nothing it waits on is left: as whoever chose that,
    /// credited to the factory's bot. Where they may no longer, it stays
    /// and says why. One written since `before`, where that is said, was
    /// put where it is since what is looked at again was written, and is
    /// left there.
    pub(crate) async fn free(&self, id: &str, before: Option<i64>, note: &'static str) -> Result<()> {
        let (board, record) = match self.card(id).await {
            Ok(found) => found,
            Err(gone) if gone.kind == ErrorKind::NotFound => return Ok(()),
            Err(other) => return Err(other),
        };
        let Some(pair) = typed::depends::pair(&board.fields) else { return Ok(()) };
        let Some(freed) = board.field(&pair.by).and_then(Freed::moving).cloned() else { return Ok(()) };
        if before.is_some_and(|before| record.updated > before) {
            return Ok(());
        }
        let data = record.data.clone();
        let card = item(record);
        if typed::depends::freed_from(&columns_of(&board)) != Some(card.status.as_str()) {
            return Ok(());
        }
        if !self.left(&card, &pair.by).await?.is_empty() {
            return Ok(());
        }
        let chooser = match self.holders.get() {
            Some(identity) => identity.holder(&freed.by).await?,
            None => None,
        };
        let Some(chooser) = chooser else {
            let why = format!(
                "whoever chose that a card freed here goes to {FREED_TO} ({}) is nobody here any more: somebody who \
                 may move its cards chooses it again",
                freed.by
            );
            return self.stays(&card, &why).await;
        };
        if let Err(refused) = board.may_read_row(id, &data, &chooser) {
            return self.stays(&card, &refused.message).await;
        }
        // Moved only where it has not been moved since it was read here: two cards done at once each look.
        let had = Some(crate::models::Moved::read(&card.moved).map_or(0, |moved| moved.count));
        let through = Through {
            behaviour: FREED_BY.to_string(),
            source: Source::actor(chooser.actor()),
            had,
            ..Default::default()
        };
        // Which of what it waited on was done last is not said: two done at once each look, and either may be first.
        let moving = super::Moving { note: Some(note), ..super::Moving::default() };
        match self.moved_here(id, FREED_TO, moving, &chooser, Some(&through), (None, None)).await {
            Ok(_) => Ok(()),
            Err(refused) if refused.kind != ErrorKind::Internal && refused.kind != ErrorKind::Unavailable => {
                self.stays(&card, &refused.message).await
            }
            Err(other) => Err(other),
        }
    }

    /// Says in `card`'s history that the bot left it where it is, and why.
    async fn stays(&self, card: &Item, why: &str) -> Result<()> {
        let data = json!({
            "id": card.id, "project": card.project, "title": card.title, "status": card.status,
            "why": why, "through": FREED_BY,
            kernel::became::CHANGES: format!("left it in {}, though what it waited on is done: {why}", card.status),
        });
        self.journal.emit("board.item.stays", Source::actor("system"), data).await.map(|_| ())
    }

    /// What the card `id` waits on of other boards, and the cards of other
    /// boards that wait on it, as `by` may read them: each by its id,
    /// project, title and column, and whether it is done; one they may not
    /// read, or that is gone, said only as that (of what waits on it, not
    /// even by its id). Asked of whoever may read the card.
    pub async fn across(&self, id: &str, by: &Principal) -> Result<Value> {
        let (board, record) = self.card(id).await?;
        board.may_read_row(id, &record.data, by)?;
        let card = item(record);
        let Some(pair) = typed::depends::pair(&board.fields) else {
            return Ok(json!({ "id": id, "waits_on": [], "blocking": [] }));
        };
        let mut waits_on = Vec::new();
        for other in named(card.more.get(&pair.by)) {
            if self.collections.record_of(&board, &other).await?.is_none() {
                waits_on.push(
                    // Nothing of one they may not read, not even its id (card 1119).
                    self.seen(&other, by).await?.unwrap_or_else(|| json!({ "hidden": true })),
                );
            }
        }
        let mut blocking = Vec::new();
        for (_, other) in self.collections.waiting_elsewhere(id, &card.project).await? {
            let Ok((theirs, row)) = self.card(&other).await else { continue };
            let Some(their) = typed::depends::pair(&theirs.fields) else { continue };
            if !named(row.data.get(&their.by)).iter().any(|one| one == id) {
                continue;
            }
            blocking.push(self.seen(&other, by).await?.unwrap_or_else(|| json!({ "hidden": true })));
        }
        Ok(json!({ "id": id, "waits_on": waits_on, "blocking": blocking }))
    }

    /// A card as [`Board::across`] says one `by` may read; nothing for one
    /// they may not, or that is gone.
    pub(crate) async fn seen(&self, id: &str, by: &Principal) -> Result<Option<Value>> {
        let (board, record) = match self.card(id).await {
            Ok(found) => found,
            Err(gone) if gone.kind == ErrorKind::NotFound => return Ok(None),
            Err(other) => return Err(other),
        };
        if board.may_read_row(id, &record.data, by).is_err() {
            return Ok(None);
        }
        Ok(Some(shown(&board, record)))
    }

    /// The cards of boards other than `project`'s that `by` may read whose
    /// id or title holds `typed`, the last edited first, at most `limit`:
    /// what a card's Waits on offers of other boards.
    pub async fn elsewhere(
        &self,
        project: &str,
        typed: &str,
        limit: usize,
        by: &Principal,
    ) -> Result<Vec<Value>> {
        by.require("board:read")?;
        let mut found: Vec<(i64, Value)> = Vec::new();
        for table in self.collections.list(None).await? {
            if table.name != BOARD || table.project == project || table.may_read(by).is_err() {
                continue;
            }
            for record in self.collections.cards_like(&table, typed, limit).await? {
                if table.may_read_row(&record.id, &record.data, by).is_ok() {
                    found.push((record.edited.max(record.updated), shown(&table, record)));
                }
            }
        }
        found.sort_by_key(|one| std::cmp::Reverse(one.0));
        Ok(found.into_iter().take(limit).map(|(_, card)| card).collect())
    }
}

/// A card as another board's is shown: its id, project, title and column,
/// and whether that is its board's last.
fn shown(board: &Collection, record: Record) -> Value {
    let card = item(record);
    let done = columns_of(board).last() == Some(&card.status);
    json!({ "id": card.id, "project": card.project, "title": card.title, "status": card.status, "done": done })
}
