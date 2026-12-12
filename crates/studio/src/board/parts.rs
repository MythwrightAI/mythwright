//! A card's place among the cards it is part of and the cards that are
//! part of it: what it is part of (`part_of`, a card of the same board),
//! and its parts, with how many of them are done.
//!
//! Any card may be part of another, and nothing here asks what kind either
//! is: a parent is only the card its parts name. A part is done where it is
//! in the board's last column, its finished one, as the order view counts
//! a card done.
//!
//! No card is part of itself, through others or not (card 1355): a write
//! that would close such a circle is refused with nothing written, in the
//! transaction that would write it ([`closes`]), whichever door asked; a
//! card given back from the Trash that would close one comes back part of
//! nothing, said in its history ([`unparted`]). A circle made before any
//! door refused one is read as it is, every walk up from a card stopping at
//! the first card it passes twice, and said where the card is (`circle`).

use std::collections::BTreeMap;

use kernel::{Principal, Result, Source, parted};
use serde::Serialize;
use serde_json::{Map, Value, json};

use super::{BOARD, Board, columns_of, item};
use crate::collections::{Collection, Record, Say};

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
    /// The circle of parts it is in, where following what each card is
    /// part of comes back to it (`[id, …, id]`), made before a circle was
    /// refused; empty where it is in none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub circle: Vec<String>,
    /// That circle in words, with what to do about it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub said: Option<String>,
}

/// The card `data` says it is part of, where it says one.
fn named_in(data: &Map<String, Value>) -> Option<&str> {
    data.get(PART_OF).and_then(Value::as_str).map(str::trim).filter(|said| !said.is_empty())
}

/// Whether `table` is a board whose cards are part of its own cards.
pub(in crate::board) fn parted_board(table: &Collection) -> bool {
    table.name == BOARD && table.field(PART_OF).and_then(|field| field.points_at()) == Some(BOARD)
}

/// What card `id` of `table` is part of, as this transaction reads it:
/// nothing for a card of another table, or one not there.
fn up_of(
    transaction: &rusqlite::Connection,
    table: &Collection,
    id: &str,
) -> rusqlite::Result<Option<String>> {
    let read = transaction.query_row(
        "SELECT json_extract(data, '$.part_of') FROM records WHERE id = ?1 AND project = ?2 AND collection = ?3",
        [id, &table.project, &table.name],
        |found| found.get::<_, Option<String>>(0),
    );
    Ok(journal::optional(read)?.flatten())
}

/// The circle `row` would close by what it is part of once written, as
/// this transaction reads every other card: nothing where it closes none,
/// is of no board, or is part of what it was part of before (`before`),
/// so that a card in a circle made earlier is still moved and changed.
pub(crate) fn closes(
    transaction: &rusqlite::Connection,
    table: &Collection,
    row: &Record,
    before: Option<&Map<String, Value>>,
) -> rusqlite::Result<Option<Vec<String>>> {
    if !parted_board(table) {
        return Ok(None);
    }
    let Some(parent) = named_in(&row.data) else { return Ok(None) };
    if before.and_then(named_in) == Some(parent) {
        return Ok(None);
    }
    let mut failed = None;
    let found = parted::circle(&row.id, parent, |at| match up_of(transaction, table, at) {
        Ok(up) => up,
        Err(err) => {
            failed = Some(err);
            None
        }
    });
    match failed {
        Some(err) => Err(err),
        None => Ok(found),
    }
}

/// What a card given back from the Trash comes back part of, in the write
/// that gives it back: nothing, where being part of what it was part of
/// would close a circle by now (a card it was part of made part of one of
/// its parts while it was away), with what its history says of it.
pub(crate) fn unparted(
    transaction: &rusqlite::Connection,
    table: &Collection,
    row: &mut Record,
    actor: &str,
) -> rusqlite::Result<Option<Say>> {
    let Some(circle) = closes(transaction, table, row, None)? else { return Ok(None) };
    let was = row.data.remove(PART_OF).unwrap_or(Value::Null);
    let changes = format!(
        "gave it back part of nothing, as what it was part of is one of its parts by now ({})",
        parted::arrows(&circle)
    );
    let data = json!({
        "id": row.id, "project": row.project, "title": row.data.get("title"),
        "was": was, "circle": circle,
        kernel::became::CHANGES: changes,
    });
    Ok(Some(Say::new("board.item.unparted", (Source::actor(actor), data))))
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
        let said = named_in(&record.data);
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
        let circle = self.circle_of(id, said).await;
        let said = (!circle.is_empty()).then(|| parted::found(&circle));
        Ok(Parts { parent, names, parts, done, finished, circle, said })
    }

    /// The circle of parts card `id` is in, part of `parent`: each card up
    /// from it read once, the walk stopping at the first card it passes
    /// twice, at one part of nothing and at one that is no card.
    async fn circle_of(&self, id: &str, parent: Option<&str>) -> Vec<String> {
        let mut ups: BTreeMap<String, String> = BTreeMap::new();
        let mut at = parent.map(str::to_string);
        while let Some(card) = at.take().filter(|card| card != id && !ups.contains_key(card)) {
            let Ok((_, record)) = self.card(&card).await else { break };
            let up = named_in(&record.data).map(str::to_string);
            ups.insert(card, up.clone().unwrap_or_default());
            at = up;
        }
        let parent = parent.unwrap_or_default();
        parted::within(id, |card| match card == id {
            true => Some(parent.to_string()),
            false => ups.get(card).cloned(),
        })
        .unwrap_or_default()
    }
}
