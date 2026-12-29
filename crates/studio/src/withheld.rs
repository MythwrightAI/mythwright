//! What a reader is handed of the cards a card waits on of other boards
//! (card 1119).
//!
//! A card's Waits on (`after`, and its reverse `blocking`) may name a card
//! of another project's board (card 1079), and an id names its project.
//! Whoever may read the waiting card and not the other board is handed
//! nothing of that card, not even its id: every door that hands a board's
//! rows to somebody takes such ids out of what it hands them and says how
//! many it took, by field, in the row's `withheld`, so that the client can
//! say there are cards they cannot read. Asked here, once for every door:
//! a record read, a table's records, a window of rows, the board's lists
//! and a card read or written. A reader who may read the other card is
//! handed it as it is.
//!
//! A write of the field by somebody who never saw such an id keeps it
//! ([`Collections::kept_unseen`]): taking one out is only for whoever may
//! read it.

use std::collections::{BTreeMap, HashMap};

use kernel::{ErrorKind, Principal, Result};
use serde_json::{Map, Value};

use crate::across::named;
use crate::board::{BOARD, Board, Item};
use crate::collections::{Collection, Collections, Record};

/// Whether whoever asks may read each card of another board, by its id:
/// asked once for all the rows of one answer.
#[derive(Default)]
pub struct Readable(HashMap<String, bool>);

/// The fields of `table` that may name a card of another board: a board's
/// dependencies.
fn naming_elsewhere(table: &Collection) -> Vec<String> {
    match typed::depends::pair(&table.fields).filter(|_| table.name == BOARD) {
        Some(pair) => vec![pair.by, pair.blocking],
        None => Vec::new(),
    }
}

impl Collections {
    /// Whether `by` may read the card `id`, of a board other than `table`'s:
    /// as its row is read; one taken away, as its board is.
    async fn may_read_card(&self, table: &Collection, id: &str, by: &Principal) -> Result<bool> {
        match self.record(id).await {
            Ok((theirs, _)) if theirs.project == table.project && theirs.name == table.name => Ok(true),
            Ok((theirs, record)) => {
                Ok(by.can("board:read") && theirs.may_read_row(id, &record.data, by).is_ok())
            }
            Err(gone) if gone.kind == ErrorKind::NotFound => {
                let project = id.rsplit_once('-').map_or(id, |(project, _)| project);
                Ok(match self.find(project, BOARD).await? {
                    Some(theirs) => theirs.may_read(by).is_ok(),
                    // Of no board there is now: said as it is only to whoever opens every project.
                    None => by.opens.every(),
                })
            }
            Err(other) => Err(other),
        }
    }

    /// Of `ids`, held in a field of a row of `table`, those of another board
    /// `by` may not read.
    async fn unseen(
        &self,
        table: &Collection,
        ids: &[String],
        by: &Principal,
        readable: &mut Readable,
    ) -> Result<Vec<String>> {
        let mut unseen = Vec::new();
        for id in ids.iter().filter(|id| !typed::depends::ours(&table.project, id)) {
            let may = match readable.0.get(id) {
                Some(may) => *may,
                None => {
                    let may = self.may_read_card(table, id, by).await?;
                    readable.0.insert(id.clone(), may);
                    may
                }
            };
            if !may {
                unseen.push(id.clone());
            }
        }
        Ok(unseen)
    }

    /// Takes out of `data`, a row of `table`, every card of another board
    /// `by` may not read, and says how many by field.
    pub(crate) async fn withhold(
        &self,
        table: &Collection,
        data: &mut Map<String, Value>,
        by: &Principal,
        readable: &mut Readable,
    ) -> Result<BTreeMap<String, u64>> {
        let mut withheld = BTreeMap::new();
        for field in naming_elsewhere(table) {
            let ids = named(data.get(&field));
            let unseen = self.unseen(table, &ids, by, readable).await?;
            if unseen.is_empty() {
                continue;
            }
            let kept: Vec<Value> =
                ids.into_iter().filter(|id| !unseen.contains(id)).map(Value::String).collect();
            data.insert(field.clone(), Value::Array(kept));
            withheld.insert(field, unseen.len() as u64);
        }
        Ok(withheld)
    }

    /// `records` of `table` as `by` is handed them (`withhold`).
    pub async fn withheld(&self, table: &Collection, records: &mut [Record], by: &Principal) -> Result<()> {
        if naming_elsewhere(table).is_empty() {
            return Ok(());
        }
        let mut readable = Readable::default();
        for record in records {
            record.withheld = self.withhold(table, &mut record.data, by, &mut readable).await?;
        }
        Ok(())
    }

    /// Rows of `table` as a window hands them (`{ data, … }`), as `by` is
    /// handed them: what is withheld said beside each row's `data`.
    pub(crate) async fn withheld_rows<'a>(
        &self,
        table: &Collection,
        rows: impl Iterator<Item = &'a mut Value>,
        by: &Principal,
    ) -> Result<()> {
        if naming_elsewhere(table).is_empty() {
            return Ok(());
        }
        let mut readable = Readable::default();
        for row in rows {
            let Some(data) = row.get_mut("data").and_then(Value::as_object_mut) else { continue };
            let withheld = self.withhold(table, data, by, &mut readable).await?;
            if !withheld.is_empty() {
                row["withheld"] = serde_json::json!(withheld);
            }
        }
        Ok(())
    }

    /// What is counted of a view of `table` gathered by a column, as `by`
    /// is handed it: no band of a card of another board they may not read,
    /// whose key is its id, and how many were left out (`withheld`).
    pub(crate) async fn withheld_bands(
        &self,
        table: &Collection,
        counted: &mut Value,
        by: &Principal,
    ) -> Result<()> {
        let Some(bands) = counted.get_mut("bands").and_then(Value::as_array_mut) else { return Ok(()) };
        if naming_elsewhere(table).is_empty() {
            return Ok(());
        }
        let keys: Vec<String> = bands
            .iter()
            .filter_map(|band| band["key"].as_str())
            .filter(|key| !key.is_empty())
            .map(str::to_string)
            .collect();
        let unseen = self.unseen(table, &keys, by, &mut Readable::default()).await?;
        if unseen.is_empty() {
            return Ok(());
        }
        bands.retain(|band| !band["key"].as_str().is_some_and(|key| unseen.iter().any(|one| one == key)));
        counted["withheld"] = serde_json::json!(unseen.len());
        Ok(())
    }

    /// What `now`, written by `by` to `field` of a row of `table` that held
    /// `was` there, comes to: with every card of another board it held that
    /// `by` may not read kept, since they never saw it (card 1119). Neither
    /// taken out nor named twice: one they name already is left as it is.
    pub(crate) async fn kept_unseen(
        &self,
        table: &Collection,
        field: &str,
        (was, now): (&Value, Value),
        by: &Principal,
    ) -> Result<Value> {
        if !naming_elsewhere(table).iter().any(|one| one == field) {
            return Ok(now);
        }
        let unseen = self.unseen(table, &named(Some(was)), by, &mut Readable::default()).await?;
        if unseen.is_empty() {
            return Ok(now);
        }
        let mut ids = split(&named(Some(&now)));
        for id in unseen {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        Ok(Value::Array(ids.into_iter().map(Value::String).collect()))
    }

    /// Refuses where `data`, cells `by` asks for of a row of `table`, names
    /// a card of another board they may not read, in the words of a card
    /// nobody has. For a door that says whether the row holds them already,
    /// asked before it does: a list guessed whole would be confirmed (card
    /// 1888).
    pub async fn names_only_seen(
        &self,
        table: &Collection,
        data: &Map<String, Value>,
        by: &Principal,
    ) -> Result<()> {
        let mut readable = Readable::default();
        for name in naming_elsewhere(table) {
            let Some(field) = table.field(&name) else { continue };
            let ids = split(&named(data.get(&name)));
            if let Some(id) = self.unseen(table, &ids, by, &mut readable).await?.first() {
                return Err(self.not_there(table, field, field.points_at().unwrap_or(BOARD), id).await?);
            }
        }
        Ok(())
    }
}

/// Each id `said` names: as a command line writes them too, between commas.
fn split(said: &[String]) -> Vec<String> {
    let ids = said.iter().flat_map(|said| said.split(',')).map(str::trim);
    ids.filter(|id| !id.is_empty()).map(str::to_string).collect()
}

impl Board {
    /// `items`, cards of `project`'s board, as `by` is handed them
    /// ([`Collections::withhold`]).
    pub async fn seen_by(&self, project: &str, items: &mut [Item], by: &Principal) -> Result<()> {
        let board = self.of(project).await?;
        if naming_elsewhere(&board).is_empty() {
            return Ok(());
        }
        let mut readable = Readable::default();
        for item in items {
            item.withheld = self.collections.withhold(&board, &mut item.card.more, by, &mut readable).await?;
        }
        Ok(())
    }

    /// `card` as `by` is handed it.
    pub async fn seen_one(&self, mut card: Item, by: &Principal) -> Result<Item> {
        let project = card.project.clone();
        self.seen_by(&project, std::slice::from_mut(&mut card), by).await?;
        Ok(card)
    }

    /// The card `id` as `by` is handed it.
    pub async fn get_for(&self, id: &str, by: &Principal) -> Result<Item> {
        self.seen_one(self.get(id).await?, by).await
    }

    /// A project's cards as `by` is handed them.
    pub async fn list_for(&self, project: &str, by: &Principal) -> Result<Vec<Item>> {
        let mut items = self.list(project).await?;
        self.seen_by(project, &mut items, by).await?;
        Ok(items)
    }
}
