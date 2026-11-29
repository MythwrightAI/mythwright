//! A card's place among the cards it is part of and the cards that are
//! part of it: what it is part of (`part_of`, a card of the same board),
//! and its parts, with how many of them are done.
//!
//! Any card may be part of another, and nothing here asks what kind either
//! is: a parent is only the card its parts name. A part is done where it is
//! in the board's last column, its finished one, as the order view counts
//! a card done.

use kernel::{Principal, Result};
use serde::Serialize;
use serde_json::Value;

use super::{Board, columns_of, item};

/// The field of a card that names the card it is part of.
pub const PART_OF: &str = "part_of";

/// A card as it is named among another's parts: its id, what it is
/// called and the column it is in.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Named {
    pub id: String,
    pub title: String,
    pub status: String,
}

/// What a card is part of and what is part of it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Parts {
    /// The card it is part of, where it names one that is there.
    pub parent: Option<Named>,
    /// The card it names as what it is part of where that is no card of
    /// its board (one since taken away): said, and followed nowhere.
    pub names: Option<String>,
    /// The cards that are part of it, in the order they were added.
    pub parts: Vec<Named>,
    /// How many of those are in the board's finished column.
    pub done: usize,
    /// The board's finished column: its last.
    pub finished: String,
}

impl Board {
    /// What card `id` is part of and what is part of it, for `by`, who
    /// may read the board.
    pub async fn parts(&self, id: &str, by: &Principal) -> Result<Parts> {
        by.require("board:read")?;
        let (board, record) = self.card(id).await?;
        board.may_read(by)?;
        let finished = columns_of(&board).last().cloned().unwrap_or_default();
        let named = |card: super::Item| Named {
            id: card.id.clone(),
            title: card.title.clone(),
            status: card.status.clone(),
        };
        let said =
            record.data.get(PART_OF).and_then(Value::as_str).map(str::trim).filter(|said| !said.is_empty());
        let parent = match said {
            Some(said) if said != id => match self.card(said).await {
                Ok((_, parent)) if parent.project == record.project => Some(named(item(parent))),
                _ => None,
            },
            _ => None,
        };
        let names = said.filter(|_| parent.is_none()).map(str::to_string);
        let parts: Vec<Named> = match board.field(PART_OF).and_then(|field| field.points_at()) {
            Some(_) => self
                .collections
                .naming(&board, PART_OF, id)
                .await?
                .into_iter()
                .filter(|part| part.id != id)
                .map(|part| named(item(part)))
                .collect(),
            None => Vec::new(),
        };
        let done = parts.iter().filter(|part| part.status == finished).count();
        Ok(Parts { parent, names, parts, done, finished })
    }
}
