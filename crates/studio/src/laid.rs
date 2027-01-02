//! Rows of several tables of one project laid down as one write.
//!
//! A settings file says, of each table it mirrors, every row and every
//! cell: applied, it comes to rows added, rows changed and rows taken
//! away, across tables (`settings`). Written one at a time, a daemon
//! stopped in the middle left the fleet half the file and half what it
//! was, which neither the file nor the rows had ever said. So each is
//! checked as it would be written alone ([`Records::add`],
//! [`Records::checked`], [`Records::removing`]), holding the turn of
//! every record it changes and of every table it adds to from before the
//! first is read until all are written, and then all are written, with
//! what is said of each and whatever more the caller says goes with
//! them, in one write of the journal's: all of it is kept, or none.
//!
//! Only a table kept in the journal's database can be written so; one
//! whose model has a keeper (pages under pages) is refused, since what goes
//! with one of its rows is that keeper's to say.

use journal::Writing;
use kernel::{Error, Principal, Result};
use serde_json::{Map, Value, json};

use crate::board::Through;
use crate::collections::{Collection, Record, Say, Store, record_id};
use crate::records::{Checking, Records, said_of};
use crate::trash::{Kind, Trashed, new_entry, put_in};
use crate::whole::Also;
use typed::changed::now_says;

/// One row as it is to be: added to a table, changed, or taken away.
#[derive(Clone, Debug)]
pub enum Wanted {
    Add { table: String, cells: Map<String, Value> },
    Change { id: String, cells: Map<String, Value> },
    Remove { id: String },
}

/// Why rows were not laid down: what was refused, and which of those
/// asked for it was, where one was.
#[derive(Debug)]
pub struct Refused {
    pub at: Option<usize>,
    pub error: Error,
}

impl From<Error> for Refused {
    fn from(error: Error) -> Refused {
        Refused { at: None, error }
    }
}

/// What laying rows down came to: the ids of those added, changed and
/// taken away, in the order they were asked for.
#[derive(Clone, Debug, Default)]
pub struct Laid {
    pub added: Vec<String>,
    pub changed: Vec<String>,
    pub removed: Vec<String>,
}

enum Put {
    Added,
    Changed,
    Confirmed,
}

/// A row ready to be written: put in, or taken out with what the Trash
/// keeps of it, and what is said of it.
enum Ready {
    Put { collection: Collection, record: Record, said: Vec<Say>, how: Put },
    Out { collection: Collection, id: String, entry: Option<Trashed>, said: Vec<Say> },
}

impl Records {
    /// Lays `wanted` down as one write, each checked as it would be alone,
    /// as written by `by`, through the behaviour's step `through` where one
    /// lays them; `also` is what more the write does. Nothing is written
    /// where anything is refused.
    pub async fn lay(
        &self,
        project: &str,
        wanted: Vec<Wanted>,
        (by, through): (&Principal, Option<&Through>),
        also: Option<Also>,
    ) -> std::result::Result<Laid, Refused> {
        by.require("records:write")?;
        let collections = &self.collections;
        // Every turn first, in one order: what each changes, and each
        // table added to (two adds of one table each find the same last).
        let mut ids: Vec<String> = Vec::new();
        for one in &wanted {
            match one {
                Wanted::Add { table, .. } => ids.push(format!("a new record of {project}/{table}")),
                Wanted::Change { id, .. } | Wanted::Remove { id } => ids.push(id.clone()),
            }
        }
        let _turns = collections.changing_all(&[], &ids).await;
        let now = collections.factory().now_ms();
        let keeping = crate::trash::keeping(collections.factory()).await;
        let mut ready = Vec::with_capacity(wanted.len());
        // How many each table has been given so far, for the numbers and
        // places of the next.
        let mut given: std::collections::HashMap<String, (i64, f64)> = Default::default();
        for (at, one) in wanted.into_iter().enumerate() {
            let refused = |error: Error| Refused { at: Some(at), error };
            let made = match one {
                Wanted::Add { table, cells } => {
                    let collection = collections.get(project, &table).await.map_err(refused)?;
                    let (number, position) = match given.get(&table) {
                        Some((number, position)) => (number + 1, position + 1.0),
                        None => (
                            collections.last_number_of(&collection).await.map_err(refused)? + 1,
                            collections.last_position(&collection).await.map_err(refused)? + 1.0,
                        ),
                    };
                    given.insert(table, (number, position));
                    self.adding(collection, cells, (number, position, now), (by, through))
                        .await
                        .map_err(refused)?
                }
                Wanted::Change { id, cells } => match self.checked(&id, cells, by).await.map_err(refused)? {
                    Checking::Same(record) => {
                        match self.confirming(*record, by, false).await.map_err(refused)? {
                            Some(confirmed) => confirmed,
                            None => continue,
                        }
                    }
                    Checking::Change(checked) => {
                        self.changing(*checked, (by, through), now).await.map_err(refused)?
                    }
                },
                Wanted::Remove { id } => {
                    self.taking(&id, (by, through), keeping.at_once()).await.map_err(refused)?
                }
            };
            ready.push(made);
        }
        Ok(self.write_laid(project, ready, also).await?)
    }

    /// A row saved again as it is, taken on by `by`, who may give every cell
    /// of it, where whoever wrote it may not have (`confirms`), or whoever
    /// that was where it is `theirs` from here; nothing where its table
    /// keeps no writer.
    async fn confirming(&self, mut record: Record, by: &Principal, theirs: bool) -> Result<Option<Ready>> {
        if !["agents", "reminders"].contains(&record.collection.as_str()) {
            return Ok(None);
        }
        let collection = self.collections.get(&record.project, &record.collection).await?;
        if !crate::declared::confirms(&collection) {
            return Ok(None);
        }
        let writer = crate::whole::editor(&collection, by);
        let was = record.written_by.as_deref().unwrap_or("");
        if was == writer || (!theirs && self.writer_may(&collection, was).await?) {
            return Ok(None);
        }
        plain(&collection, "confirmed")?;
        self.kept_plainly(&collection, "confirmed")?;
        crate::fields::may_give(&collection, &record.data, by)?;
        // Wake what goes by the row in the same write, without claiming a cell changed.
        record.written_by = Some(writer.clone());
        let mut data = Self::about(&record);
        data["changed"] = json!([]);
        let said = vec![Say::new("record.updated", (kernel::Source::actor(writer), data))];
        Ok(Some(Ready::Put { collection, record, said, how: Put::Confirmed }))
    }

    /// The row `record`, which `by` saved as it is: a rule of the factory's
    /// watcher is theirs from then, whoever wrote it, since what it may do
    /// goes by who stands for it. Whoever asks holds the record's turn.
    pub(crate) async fn saved_as_it_is(&self, record: Record, by: &Principal) -> Result<Record> {
        if record.collection != "reminders" {
            return Ok(record);
        }
        let (project, id) = (record.project.clone(), record.id.clone());
        let Some(confirmed) = self.confirming(record.clone(), by, true).await? else { return Ok(record) };
        self.write_laid(&project, vec![confirmed], None).await?;
        Ok(self.collections.record(&id).await?.1)
    }

    /// A row to be added, checked as [`Records::add`] checks one.
    async fn adding(
        &self,
        collection: Collection,
        cells: Map<String, Value>,
        (number, position, now): (i64, f64, i64),
        (by, through): (&Principal, Option<&Through>),
    ) -> Result<Ready> {
        plain(&collection, "added")?;
        self.kept_plainly(&collection, "added")?;
        collection.may_change(by)?;
        crate::models::own_refused(&collection, cells.keys())?;
        crate::models::values_refused(&collection, cells.keys(), &cells)?;
        self.attached_own(&collection, None, &cells).await?;
        let mut data = crate::fields::check(&collection, cells)?;
        let said = |value: &Value| !value.is_null() && *value != json!("") && *value != json!([]);
        let named: Vec<String> =
            data.iter().filter(|(_, value)| said(value)).map(|(name, _)| name.clone()).collect();
        crate::fields::stamp(&collection, &mut data, &named, by, true)?;
        crate::fields::may_give(&collection, &data, by)?;
        self.collections.check_row(&collection, &mut data, None, by).await?;
        self.collections.may_begin(&collection, &data, None, by).await?;
        self.collections.pointed(&collection, &data, None).await?;
        let mut record = Record {
            id: record_id(&collection.project, &collection.name, number),
            project: collection.project.clone(),
            collection: collection.name.clone(),
            number,
            data,
            position,
            created_by: by.actor(),
            created: now,
            updated: now,
            edited: now,
            edited_by: Some(crate::whole::editor(&collection, by)),
            written_by: None,
            withheld: Default::default(),
        };
        let said = vec![Say::new("record.created", said_of(&collection, by, through, Self::about(&record)))];
        crate::whole::made(&collection, &mut record, &said);
        Ok(Ready::Put { collection, record, said, how: Put::Added })
    }

    /// A change every check has passed, as [`Records::write`] writes one.
    async fn changing(
        &self,
        checked: crate::records::Checked,
        (by, through): (&Principal, Option<&Through>),
        now: i64,
    ) -> Result<Ready> {
        let (collection, mut record, changed, was) = checked.parts();
        plain(&collection, "changed")?;
        self.kept_plainly(&collection, "changed")?;
        record.data = crate::fields::check(&collection, record.data)?;
        self.collections.pointed(&collection, &record.data, Some(&record.id)).await?;
        record.updated = now;
        let mut data = Self::about(&record);
        now_says(&collection, &changed, &record.data, &mut data);
        typed::changed::carry(&collection, &changed, &was, &record.data, &mut data);
        data["changed"] = json!(changed);
        let (source, data) = said_of(&collection, by, through, data);
        let source = crate::whole::update_source(&collection, by, through.is_none(), source);
        let said = vec![Say::new("record.updated", (source, data))];
        crate::whole::edited(&collection, &mut record, &said);
        Ok(Ready::Put { collection, record, said, how: Put::Changed })
    }

    /// A row to be taken away, checked as [`Records::removing`] checks one:
    /// into the Trash, unless the factory keeps nothing deleted.
    async fn taking(
        &self,
        id: &str,
        (by, through): (&Principal, Option<&Through>),
        at_once: bool,
    ) -> Result<Ready> {
        let (collection, record) = self.collections.record(id).await?;
        plain(&collection, "taken away")?;
        self.kept_plainly(&collection, "taken away")?;
        collection.may_change(by)?;
        ::typed::eased::removal(&collection, &record.data, by).map_or(Ok(()), Err)?;
        self.collections.not_its_own(&collection, id, by).await?;
        let said = Say::new("record.removed", said_of(&collection, by, through, Self::about(&record)));
        let said = vec![said.carrying(&collection, &record.data)];
        let entry = (!at_once).then(|| {
            let mut entry =
                new_entry(self.collections.factory(), Kind::Record, &record.id, &collection.project, by);
            entry.table = Some(collection.name.clone());
            entry.called = crate::trash::title_of(&record);
            entry.reads = collection.reads.clone();
            entry.kept = json!(record);
            entry
        });
        Ok(Ready::Out { collection, id: id.to_string(), entry, said })
    }

    /// Refuses a table whose model's keeper says what goes with a row.
    fn kept_plainly(&self, collection: &Collection, doing: &str) -> Result<()> {
        match self.collections.keeper_of(collection) {
            None => Ok(()),
            Some(_) => Err(Error::invalid(format!(
                "what goes with a row of `{}` is its keeper's to say, and its rows are not {doing} together \
                 with others",
                collection.name
            ))),
        }
    }

    /// Writes every row made ready, and what is said of each, and `also`,
    /// in one write; and counts each table's rows by what it came to.
    async fn write_laid(&self, project: &str, ready: Vec<Ready>, also: Option<Also>) -> Result<Laid> {
        let mut laid = Laid::default();
        let mut counting = std::collections::BTreeMap::new();
        let mut rows = Vec::with_capacity(ready.len());
        for one in ready {
            let collection = match &one {
                Ready::Put { collection, record, how, .. } => {
                    match how {
                        Put::Added => laid.added.push(record.id.clone()),
                        Put::Changed => laid.changed.push(record.id.clone()),
                        Put::Confirmed => {}
                    }
                    collection
                }
                Ready::Out { collection, id, .. } => {
                    laid.removed.push(id.clone());
                    collection
                }
            };
            let table = collection.name.clone();
            counting
                .entry(table.clone())
                .or_insert_with(|| self.collections.counted.writing(project, &table));
            let model = match &one {
                Ready::Put { collection, said, .. } => {
                    self.collections.also_for(collection, said.first().map(|one| &one.source))
                }
                Ready::Out { .. } => None,
            };
            rows.push((one, model));
        }
        let written = self.collections.rows(project).write(move |writing| {
            let mut moved: std::collections::BTreeMap<String, i64> = Default::default();
            for (one, model) in rows {
                match one {
                    Ready::Put { collection, record, said, .. } => {
                        let said: Vec<Say> =
                            said.into_iter().map(|one| one.carrying(&collection, &record.data)).collect();
                        let before = match model {
                            Some(_) => crate::factory::before(writing, &record.id)?,
                            None => None,
                        };
                        let watched = crate::automated::watched(writing, &collection, &record.id, &said)?;
                        *moved.entry(collection.name.clone()).or_default() += 1 - put(writing, &record)?;
                        for Say { topic, source, data } in said {
                            writing.say(&topic, source, data)?;
                        }
                        watched.said(writing, &collection, &record)?;
                        if let Some(model) = model {
                            model(writing, &record, before)?;
                        }
                    }
                    Ready::Out { collection, id, entry, said } => {
                        let gone =
                            writing.transaction().execute("DELETE FROM records WHERE id = ?1", [&id])?;
                        *moved.entry(collection.name.clone()).or_default() -= gone as i64;
                        for Say { topic, source, data } in said {
                            writing.say(&topic, source, data)?;
                        }
                        if let Some(entry) = entry {
                            put_in(writing, &entry)?;
                        }
                    }
                }
            }
            if let Some(also) = also {
                also(writing)?;
            }
            Ok(moved)
        });
        let (moved, _) = written.await?;
        for (table, count) in counting {
            count.moved(Some(moved.get(&table).copied().unwrap_or(0)));
        }
        Ok(laid)
    }
}

/// Writes a record in, over the one of its id where there is one: how
/// many were there before (0 or 1).
fn put(writing: &mut Writing<'_>, row: &Record) -> rusqlite::Result<i64> {
    let was: i64 = writing.transaction().query_row(
        "SELECT count(*) FROM records WHERE id = ?1",
        [&row.id],
        |found| found.get(0),
    )?;
    ::windowed::put_record(writing.transaction(), row, true)?;
    Ok(was)
}

/// Refuses a table whose rows cannot be laid down with others: a board's
/// cards, which are moved and not written; one kept outside the journal's
/// database; and one whose model's keeper says what goes with a row.
fn plain(collection: &Collection, doing: &str) -> Result<()> {
    if collection.name == crate::board::BOARD {
        return Err(Error::invalid(format!(
            "a board's cards are not {doing} with a table's rows: they are cards, and moved as cards are"
        )));
    }
    if collection.store != Store::Local {
        return Err(Error::invalid(format!(
            "`{}` keeps its rows outside the factory's database, where they cannot be {doing} together with \
             others as one write",
            collection.name
        )));
    }
    Ok(())
}
