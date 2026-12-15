//! What every card waits on, across boards (card 1079).
//!
//! A card's `after` (**Waits on**) may name a card of another project's
//! board. Only the waiting card holds that link, in its own write: the
//! reverse a card of the same board keeps (`blocking`, `crate::depended`)
//! is not written on a card of another board, because a project's records
//! are kept in its own journal's database where its journal keeps them,
//! and one write is one transaction of one database. Not even a database
//! attached to it is written with it: the journal runs in WAL, where each
//! file of a transaction is committed alone, so a write of two projects'
//! files could keep one and lose the other. What names a card from
//! another board is read as it is asked for, from what is held here
//! ([`Collections::waiting_elsewhere`]), as a page's Linked entries are.
//!
//! What is held here is what every card of every board waits on, read
//! once from every board as it is first asked for and kept as each write
//! that may change it is kept (`Writing::once_kept`). Every such write
//! takes one turn for the whole factory first ([`Collections::holding_across`]),
//! so what is held is what is written while the turn is held, and a ring
//! across boards is looked for with nothing changing beneath it. Nothing
//! of it is stored: a daemon started again reads it again.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use kernel::Result;
use serde_json::Value;

use crate::board::BOARD;
use crate::collections::{Collection, Collections, Record, Say, Store};

/// Each card that waits on any, by its id: its project and what it waits on.
type Waits = HashMap<String, (String, Vec<String>)>;

/// What every card waits on, and the turn whatever may change it takes.
#[derive(Clone, Default)]
pub(crate) struct Across {
    turn: Arc<tokio::sync::Mutex<()>>,
    waits: Arc<Mutex<Option<Waits>>>,
}

impl Across {
    fn held(&self) -> std::sync::MutexGuard<'_, Option<Waits>> {
        self.waits.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What the card `id` waits on, as it was last kept: nothing for a
    /// card that waits on none, or that is not known.
    pub(crate) fn waits_of(&self, id: &str) -> Vec<String> {
        self.held()
            .as_ref()
            .and_then(|waits| waits.get(id))
            .map(|(_, after)| after.clone())
            .unwrap_or_default()
    }

    /// Keeps that the card `id` of `project` waits on `after` now.
    pub(crate) fn kept(&self, id: &str, project: &str, after: Vec<String>) {
        if let Some(waits) = self.held().as_mut() {
            match after.is_empty() {
                true => waits.remove(id),
                false => waits.insert(id.to_string(), (project.to_string(), after)),
            };
        }
    }

    /// The cards that wait on `id`, each with its project.
    fn naming(&self, id: &str) -> Vec<(String, String)> {
        let held = self.held();
        let mut naming: Vec<(String, String)> = held
            .iter()
            .flatten()
            .filter(|(_, (_, after))| after.iter().any(|one| one == id))
            .map(|(card, (project, _))| (project.clone(), card.clone()))
            .collect();
        naming.sort();
        naming
    }
}

/// The ids a cell names: a list of them, or one.
pub(crate) fn named(value: Option<&Value>) -> Vec<String> {
    match value {
        Some(Value::Array(ids)) => ids.iter().filter_map(Value::as_str).map(str::to_string).collect(),
        Some(Value::String(id)) if !id.is_empty() => vec![id.clone()],
        _ => Vec::new(),
    }
}

/// Whether a write of `record` to `table`, saying `says`, may change what
/// a card waits on: a board's card that says it changed what it waits on
/// or what it blocks, or holds either (a card made, or written whole).
pub(crate) fn may_change(table: &Collection, record: &Record, says: &[Say]) -> bool {
    let Some(pair) = typed::depends::pair(&table.fields).filter(|_| table.name == BOARD) else {
        return false;
    };
    let changed = |field: &str| {
        says.iter().any(|said| {
            said.data["changed"].as_array().is_some_and(|changed| changed.iter().any(|one| one == field))
        })
    };
    [&pair.by, &pair.blocking]
        .iter()
        .any(|field| changed(field) || !named(record.data.get(field.as_str())).is_empty())
}

/// Keeps, once `writing` is kept, what `row` and the `others` written
/// with it wait on now.
pub(crate) fn keep<'a>(
    writing: &mut journal::Writing<'_>,
    across: &Across,
    table: &Collection,
    row: &'a Record,
    others: impl Iterator<Item = &'a Record>,
) {
    let Some(pair) = typed::depends::pair(&table.fields) else { return };
    let waits: Vec<(String, String, Vec<String>)> = std::iter::once(row)
        .chain(others)
        .map(|one| (one.id.clone(), one.project.clone(), named(one.data.get(&pair.by))))
        .collect();
    let across = across.clone();
    writing.once_kept(move || {
        for (id, project, after) in waits {
            across.kept(&id, &project, after);
        }
    });
}

impl Collections {
    /// The turn every write that may change what a card waits on takes,
    /// held until it is written, with what every card waits on read first
    /// where it was not yet. Taken after a record's own turn, never
    /// before one.
    pub(crate) async fn holding_across(&self) -> Result<tokio::sync::OwnedMutexGuard<()>> {
        let held = self.across.turn.clone().lock_owned().await;
        if self.across.held().is_none() {
            let read = self.read_waits().await?;
            *self.across.held() = Some(read);
        }
        Ok(held)
    }

    /// What every card of every board kept in the factory's databases
    /// waits on, read from where each is kept.
    async fn read_waits(&self) -> Result<Waits> {
        let mut waits = Waits::new();
        for table in self.list(None).await? {
            if table.name != BOARD || table.store != Store::Local {
                continue;
            }
            let Some(pair) = typed::depends::pair(&table.fields) else { continue };
            let (project, path) = (table.project.clone(), format!("$.{}", pair.by));
            let read = self.rows(&table.project).db().call(move |connection| {
                let mut asked = connection.prepare_cached(
                    "SELECT id, json_extract(data, ?2) FROM records WHERE project = ?1 AND collection = ?3",
                )?;
                let rows = asked.query_map(rusqlite::params![project, path, BOARD], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
                })?;
                rows.collect::<rusqlite::Result<Vec<_>>>()
            });
            for (id, after) in read.await? {
                let after: Option<Value> = after.and_then(|after| serde_json::from_str(&after).ok());
                let after = named(after.as_ref());
                if !after.is_empty() {
                    waits.insert(id, (table.project.clone(), after));
                }
            }
        }
        Ok(waits)
    }

    /// The cards of boards other than `project`'s that wait on the card
    /// `id`, each with its project, by what each held when it was last
    /// written: whoever reads them reads each again.
    pub async fn waiting_elsewhere(&self, id: &str, project: &str) -> Result<Vec<(String, String)>> {
        drop(self.holding_across().await?);
        Ok(self.across.naming(id).into_iter().filter(|(of, _)| of != project).collect())
    }

    /// The cards of `board` whose id or title holds `typed`, the last
    /// edited first, at most `limit`, asked of where they are kept.
    pub(crate) async fn cards_like(
        &self,
        board: &Collection,
        typed: &str,
        limit: usize,
    ) -> Result<Vec<Record>> {
        if board.store != Store::Local {
            return Ok(Vec::new());
        }
        let like = format!("%{}%", typed.trim().to_lowercase().replace(['%', '_'], ""));
        let (project, name) = (board.project.clone(), board.name.clone());
        let asked = format!(
            "SELECT {} FROM records WHERE project = ?1 AND collection = ?2 AND (lower(id) LIKE ?3 OR \
             lower(json_extract(data, '$.title')) LIKE ?3) ORDER BY edited DESC, updated DESC LIMIT ?4",
            windowed::RECORD
        );
        let read = self.rows(&board.project).db().call(move |connection| {
            let mut asked = connection.prepare(&asked)?;
            let rows = asked
                .query_map(rusqlite::params![project, name, like, limit as i64], windowed::read_record)?;
            rows.collect::<rusqlite::Result<Vec<_>>>()
        });
        read.await
    }

    /// The same, of every board, `project`'s included.
    pub(crate) async fn waiting_on(&self, id: &str) -> Result<Vec<(String, String)>> {
        drop(self.holding_across().await?);
        Ok(self.across.naming(id))
    }
}
