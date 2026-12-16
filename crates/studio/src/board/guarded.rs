//! The guards of a board, asked at the one move and the one add every door
//! goes through: a card is taken from before a guarded column to it or past
//! it only by the step that went through the guard's stage's list to its
//! end, by whoever the guard's row names, or closed for a reason the row
//! names (`kernel::guarded`, with its cases).
//!
//! This is safety, not policy, as a scope or a card's Members are: what is
//! guarded, who passes and in what words are cells of the project's own
//! rows, read at every move; what is here only keeps a mover from deciding
//! for itself that it may, which nothing after the write could undo unseen.

use ::typed::guards;
use ::typed::models::GUARD;
use kernel::guarded::{Crossing, Guard, Let, Mover, passes};
use kernel::{Error, Principal, Result};
use serde_json::{Value, json};

use super::{Board, Through, columns_of};
use crate::collections::Collection;

/// A move as the guards read it: the card, where from (nothing for one added), where to, and why it is closed.
pub(crate) struct Move<'a> {
    pub card: &'a str,
    pub from: Option<&'a str>,
    pub to: &'a str,
    pub closed_as: Option<&'a str>,
}

impl Board {
    /// The guards of `board`: the rows of its project's table that is a guard's
    /// (`typed::guards::HOME`, which is one without saying) where it sits
    /// beside the board, that guard a column. One table looked up by its name
    /// and its rows read: a move asks it, so it reads no other table.
    pub(crate) async fn guards_of(&self, board: &Collection) -> Result<Vec<Guard>> {
        let Some(table) = self.collections.find(&board.project, guards::HOME).await? else {
            return Ok(Vec::new());
        };
        let beside = table.shown.beside.as_deref() == Some(board.name.as_str());
        let guarding = table.model.as_deref().is_none_or(|model| model == GUARD.name);
        if !(beside && guarding) {
            return Ok(Vec::new());
        }
        let mut found = Vec::new();
        for record in self.collections.records(&table).await? {
            let guard = guards::read(&record.id, &record.data);
            if !guard.column.is_empty() {
                found.push(guard);
            }
        }
        Ok(found)
    }

    /// What a move of a card comes to against its board's guards, as `by`,
    /// through `through` where a step moves it, said as `said` where a key
    /// did: the guards a row lets it past, or refused in the row's words.
    pub(crate) async fn guarded(
        &self,
        board: &Collection,
        moving: Move<'_>,
        by: &Principal,
        (through, said): (Option<&Through>, Option<&str>),
    ) -> Result<Vec<Let>> {
        let guards = self.guards_of(board).await?;
        if guards.is_empty() {
            return Ok(Vec::new());
        }
        let blueprint = through.map(|through| through.behaviour.clone()).filter(|name| !name.is_empty());
        let goes_through =
            |name: &str| self.lists.get().is_some_and(|lists| lists.iter().any(|one| one == name));
        let listed = through
            .filter(|through| goes_through(&through.behaviour))
            .and_then(|through| through.listed.clone());
        let mover =
            Mover { actor: said.map(str::to_string).unwrap_or_else(|| by.actor()), blueprint, listed };
        let columns = columns_of(board);
        let crossing = Crossing {
            card: moving.card,
            columns: &columns,
            from: moving.from,
            to: moving.to,
            closed_as: moving.closed_as,
        };
        passes(&guards, crossing, &mover, brand::CLI).map_err(Error::denied)
    }
}

/// What a move said of the guards a row let it past, for its event and the card's history: each row, who it let
/// by and why.
pub(crate) fn let_past(lets: &[Let]) -> Option<Value> {
    (!lets.is_empty()).then(|| {
        json!(
            lets.iter()
                .map(
                    |one| json!({ "row": one.row, "title": one.title, "by": one.by, "because": one.because })
                )
                .collect::<Vec<_>>()
        )
    })
}
