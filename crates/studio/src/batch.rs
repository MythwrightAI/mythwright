//! Several rows of one table done to at once (card 1091): taken to the
//! Trash together, or each given the same values, as one request that a
//! person's choice of rows in the client makes.
//!
//! Every row is found for whoever asks (`opened`: one of a place they do
//! not open is no row of the table) and checked as it would be by itself
//! (who may change the table, the row's own checks, the cells it would be
//! given), with every row's turn held (`Collections::changing_all`) from
//! before the first check to the end of the write, and nothing is written
//! unless every one passes: a choice partly refused is refused whole, in the
//! sentence the row refused says, so that nobody is left to find out which
//! half of it happened. Then all of it is one write of the journal's, each
//! row's event in it (`record.removed`, `record.updated`, each saying
//! `batch`, how many went together).
//!
//! Taken away, they are one thing in the Trash: the first row, with the
//! others kept beside it as the pages under a page are (`with`), and
//! given back together by one press. Only a table kept in the factory's
//! database is done to so: one kept as files, by a store service, or as
//! the documents or mockups of a folder is written somewhere one write
//! does not reach, and a board's cards are moved and taken away by the
//! board, since its moves are events the rest of the factory hangs on.

use std::collections::BTreeSet;

use kernel::{Error, Principal, Result};
use serde_json::{Map, Value, json};

use crate::collections::{Collection, Collections, Record, Say, Store};
use crate::records::{Checking, Records, not_a_board};
use crate::trash::{Kind, keeping, new_entry, put_in, taken_out, title_of};
use ::typed::changed::{carry, now_says};
use ::typed::through::said_of;

/// The most rows one request does anything to: as many as a table read
/// whole may have (`windowed::window::SMALL`), which a head's box chooses.
pub const MOST: usize = 10_000;

/// What said of every event of a row done to with others: how many were done to together.
pub const BATCH: &str = "batch";

/// What taking several rows away came to: what they are in the Trash
/// (nothing where the factory keeps nothing deleted), how many rows were
/// asked for, and how many more went with them (the pages under a page).
#[derive(Clone, Debug, Default)]
pub struct Many {
    pub trash: Option<String>,
    pub removed: usize,
    pub with: usize,
}

/// The rows asked for, each once and in the order asked: none, or too
/// many, refused.
fn gathered(ids: &[String]) -> Result<Vec<String>> {
    let mut seen = BTreeSet::new();
    let ids: Vec<String> = ids
        .iter()
        .map(|id| id.trim().to_string())
        .filter(|id| !id.is_empty() && seen.insert(id.clone()))
        .collect();
    if ids.is_empty() {
        return Err(Error::invalid("`ids` is needed: the rows to be done to, each by its id"));
    }
    if ids.len() > MOST {
        return Err(Error::invalid(format!(
            "that is {} rows, and at most {MOST} are done to at once: choose fewer, and do the rest after",
            ids.len()
        )));
    }
    Ok(ids)
}

/// Says that a table is one whose rows can be done to together: kept in the factory's database, and no board.
fn together(collection: &Collection, doing: &str) -> Result<()> {
    not_a_board(collection, doing)?;
    if collection.store == Store::Local {
        return Ok(());
    }
    Err(Error::invalid(format!(
        "`{}` keeps its rows outside the factory's database, where several cannot be {doing} in one write: do \
         them one at a time",
        collection.name
    )))
}

impl Records {
    /// The table `project`'s `table`, with each of `ids` as a row of it, in
    /// the order asked: any that is not, or that `by` does not open, refuses
    /// all of them.
    async fn rows_of(
        &self,
        (project, table): (&str, &str),
        ids: &[String],
        by: &Principal,
    ) -> Result<(Collection, Vec<Record>)> {
        let collection = self.collections.get(project, &kernel::text::slug(table)).await?;
        let rows = self.collections.all_of(&collection, ids, by).await?;
        Ok((collection, rows))
    }

    /// Takes the rows `ids` of a table away together, into the Trash as one
    /// thing where the factory keeps what is deleted: every row checked as
    /// [`Records::removing`] checks one, and none taken unless every one may be.
    pub async fn removing_many(
        &self,
        (project, table): (&str, &str),
        ids: &[String],
        by: &Principal,
    ) -> Result<Many> {
        by.require("records:write")?;
        let ids = gathered(ids)?;
        let collection = self.collections.get(project, &kernel::text::slug(table)).await?;
        together(&collection, "taken away")?;
        collection.may_change(by)?;
        let _turns = self.collections.turns_of_many(&collection, &ids, by).await?;
        let (collection, records) = self.rows_of((project, table), &ids, by).await?;
        for record in &records {
            ::typed::models::not_removed_held(&collection, &record.id, &record.data)?;
            self.collections.not_its_own(&collection, &record.id, by).await?;
        }
        let mended = self.collections.kept_from(&collection, by, None, (self.writing, "taken away")).await?;
        let count = records.len();
        let say = records
            .iter()
            .map(|record| {
                let mut about = Self::about(record);
                ::typed::kept::mark(mended, &mut about);
                about[BATCH] = json!(count);
                Say::new("record.removed", said_of(&collection, by, None, about))
            })
            .collect();
        self.collections.trash_many(&collection, records, say, by).await
    }

    /// Gives every row `ids` of a table the values `fields` says, together:
    /// every row checked as [`Records::update`] checks one, and none changed
    /// unless every one may be. The rows changed, as they were written; one
    /// that held them already is not written, and is not said.
    pub async fn setting_many(
        &self,
        (project, table): (&str, &str),
        ids: &[String],
        fields: Map<String, Value>,
        by: &Principal,
    ) -> Result<Vec<Record>> {
        by.require("records:write")?;
        let ids = gathered(ids)?;
        if fields.is_empty() {
            return Err(Error::invalid(
                "`fields` is needed: what every row is given, each field by its name",
            ));
        }
        let collection = self.collections.get(project, &kernel::text::slug(table)).await?;
        together(&collection, "changed")?;
        collection.may_change(by)?;
        // A relation of the table to itself with a reverse writes the rows it names in step, one row at a time.
        let reversed = ::typed::depends::reversed(&collection.fields);
        if let Some(name) =
            fields.keys().find(|name| reversed.iter().any(|(one, other)| one == *name || other == *name))
        {
            return Err(Error::invalid(format!(
                "`{name}` names rows of `{}` itself, whose reverse is written in step with it: set it one row at a time",
                collection.name
            )));
        }
        let _turns = self.collections.changing_all(&[], &ids).await;
        self.rows_of((project, table), &ids, by).await?;
        let mut changes = Vec::new();
        for id in &ids {
            if let Checking::Change(checked) = self.checked(id, fields.clone(), by).await? {
                changes.push(checked.parts());
            }
        }
        if changes.is_empty() {
            return Ok(Vec::new());
        }
        let mended = self.collections.kept_from(&collection, by, None, (self.writing, "changed")).await?;
        let count = changes.len();
        let records: Vec<Record> = changes.iter().map(|(_, record, ..)| record.clone()).collect();
        let said = |written: &[Record]| {
            let mut said = Vec::with_capacity(written.len());
            for (at, (record, (_, _, changed, was))) in written.iter().zip(&changes).enumerate() {
                let mut data = Self::about(record);
                ::typed::kept::mark(mended, &mut data);
                now_says(&collection, changed, &record.data, &mut data);
                carry(&collection, changed, was, &record.data, &mut data);
                data["changed"] = json!(changed);
                data[BATCH] = json!(count);
                let (source, data) = said_of(&collection, by, None, data);
                // Changed with a key, it is the key that changed it, as `Records::write_also` says why.
                let source = match &by.key {
                    Some(key) => kernel::Source { actor: Some(format!("key:{key}")), ..source },
                    None => source,
                };
                said.push((at, Say::new("record.updated", (source, data))));
            }
            said
        };
        self.collections.put_many_saying(&collection, records, said).await
    }
}

impl Collections {
    /// Each of `ids` as a row of `collection` that `by` opens, in the order
    /// asked: the first that is none refuses all of them, and one they do
    /// not open in the words of one that is not there.
    async fn all_of(&self, collection: &Collection, ids: &[String], by: &Principal) -> Result<Vec<Record>> {
        let found = self.rows_for(collection, ids, by).await?;
        let each = ids.iter().zip(found).map(|(id, record)| {
            record.ok_or_else(|| {
                Error::not_found(format!(
                    "{id} is not a row of `{}` of `{}`: nothing was done to any of the rows",
                    collection.name, collection.project
                ))
            })
        });
        each.collect()
    }

    /// The turns of rows `ids` of `collection`, taken in the order taking one
    /// row away takes them: the turn its model's keeper arranges its records
    /// under first, where it has one, then each row's and each that goes with
    /// it (`trash::arranging`). What goes with a row is asked only of rows
    /// `by` opens; what goes with a page is of the page's own place always
    /// (`topics::tree`), so nothing else is asked of it.
    async fn turns_of_many(
        &self,
        collection: &Collection,
        ids: &[String],
        by: &Principal,
    ) -> Result<Vec<tokio::sync::OwnedMutexGuard<()>>> {
        let keeper = self.keeper_of(collection);
        let Some((keeper, arranging)) =
            keeper.as_ref().and_then(|keeper| Some((keeper, keeper.arranging()?)))
        else {
            return Ok(self.changing_all(&[], ids).await);
        };
        let mut turns = vec![self.changing(arranging).await];
        let mut all = ids.to_vec();
        for record in self.all_of(collection, ids, by).await? {
            let (keeper, table) = (keeper.clone(), collection.clone());
            let asked =
                move |connection: &mut rusqlite::Connection| keeper.goes_with(connection, &table, &record);
            all.extend(self.rows(&collection.project).db().call(asked).await?);
        }
        turns.extend(self.changing_all(&[arranging], &all).await);
        Ok(turns)
    }

    /// Deletes `records` of `collection` together, saying `say` of each (by
    /// its place in `records`), as one write: into the Trash as one thing, the
    /// first with the rest beside it, and whatever each one's model's keeper
    /// says goes with it; at once where the factory keeps nothing deleted.
    pub(crate) async fn trash_many(
        &self,
        collection: &Collection,
        records: Vec<Record>,
        say: Vec<Say>,
        by: &Principal,
    ) -> Result<Many> {
        let at_once = keeping(self.factory()).await.at_once();
        let keeper = self.keeper_of(collection);
        let removed = records.len();
        let mut entry = (!at_once).then(|| {
            let first = &records[0];
            let mut entry = new_entry(self.factory(), Kind::Record, &first.id, &collection.project, by);
            entry.table = Some(collection.name.clone());
            entry.called = match removed {
                1 => title_of(first),
                n => format!("{} and {} more", title_of(first), n - 1),
            };
            entry.reads = collection.reads.clone();
            entry
        });
        let trashed = entry.as_ref().map(|entry| entry.id.clone());
        let said: Vec<Say> = records
            .iter()
            .zip(say)
            .map(|(record, said)| {
                let mut said = said.carrying(collection, &record.data);
                if let Some(trashed) = &trashed {
                    said.data["trash"] = json!(trashed);
                    said.data["into"] = json!("the Trash");
                }
                said
            })
            .collect();
        let (table, into) = (collection.clone(), trashed.clone());
        let counting = self.counted.writing(&collection.project, &collection.name);
        let written = self.rows(&collection.project).write(move |writing| {
            let mut all: Vec<Record> = Vec::with_capacity(records.len());
            let mut gone = 0;
            for (record, said) in records.into_iter().zip(said) {
                // Gone already, with one before it that it is under: said with that one, and kept with it.
                if all.iter().any(|one| one.id == record.id) {
                    continue;
                }
                match &keeper {
                    Some(keeper) => {
                        let trash = into.as_deref();
                        let (with, went) =
                            taken_out(writing, keeper.as_ref(), &table, &record, vec![said], trash)?;
                        gone += went;
                        all.push(record);
                        all.extend(with);
                    }
                    None => {
                        gone += writing
                            .transaction()
                            .execute("DELETE FROM records WHERE id = ?1", [&record.id])?
                            as i64;
                        writing.say(&said.topic, said.source, said.data)?;
                        all.push(record);
                    }
                }
            }
            let ids: Vec<String> = all.iter().map(|one| one.id.clone()).collect();
            match entry.as_mut() {
                Some(entry) => {
                    entry.kept = json!(all[0]);
                    if all.len() > 1 {
                        entry.kept["with"] = json!(all[1..]);
                    }
                    put_in(writing, entry)?;
                }
                None => {
                    if let Some(keeper) = &keeper {
                        keeper.forgotten(writing, &ids)?;
                    }
                }
            }
            Ok((ids, gone))
        });
        let ((ids, gone), _) = written.await?;
        counting.moved(Some(-gone));
        if at_once {
            // What was attached to each goes with it, as it would from the Trash.
            for id in &ids {
                self.forget_attached(&collection.project, id).await?;
            }
        }
        Ok(Many { trash: trashed, removed, with: ids.len().saturating_sub(removed) })
    }
}
