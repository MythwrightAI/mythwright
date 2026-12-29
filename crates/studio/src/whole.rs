//! A record written, and what is said of it, as one write.
//!
//! A record is put where it goes and an event says so: a card is moved
//! and `board.item.moved` is said. Written and then said, as two pieces
//! of work, a daemon stopped between them left a card where nobody had
//! been told it was, and whatever was to hear of it waited: a look at
//! every start put that right from what the rows held
//! ([`crate::board::Board::settle`]), and could only look where it knew
//! to. So whoever writes a record hands over what is to be said of it
//! ([`Say`]), and the two are one write of the journal's
//! ([`journal::Journal::write`]): both are kept, or neither is, wherever
//! the daemon is stopped.
//!
//! That is so of a table kept in the journal's database, which is where
//! a board's cards usually are. A table kept as files of the project, by
//! a store service, or as the documents or mockups of a folder is written
//! somewhere the journal's write does not reach: it is written first and
//! said after, as it always was, and the look at a start is what holds it.

use kernel::{Error, Principal, Result};
use serde_json::Value;

use crate::collections::{Collection, Collections, Record, Store, files};
use crate::declared::keeps_writer;

/// What else the write that keeps a record does, and says, in its
/// transaction: where it fails, nothing of the write is kept (an approval spent with
/// the change it allows: `told::asks`).
pub type Also = Box<dyn for<'a, 'b> FnOnce(&'a mut journal::Writing<'b>) -> rusqlite::Result<()> + Send>;

/// Something to be said of a record in the write that keeps it: a plain value (`typed::fieldsaid`).
pub use ::typed::fieldsaid::Say;

// An ask keeps this stamp as the revision it was made against. Two
// changes within one clock tick must still have distinct revisions.
pub(crate) fn changed_at(previous: i64, now: i64) -> i64 {
    now.max(previous.saturating_add(1))
}

impl Collections {
    /// [`Collections::put_saying`], with what else the write does.
    pub(crate) async fn put_also(
        &self,
        collection: &Collection,
        mut record: Record,
        say: impl FnOnce(&Record) -> Vec<Say> + Send,
        also: Option<Also>,
    ) -> Result<Record> {
        record.data = crate::fields::check(collection, record.data)?;
        self.pointed(collection, &record.data, Some(&record.id)).await?;
        record.updated = changed_at(record.updated, self.factory().now_ms());
        let said = say(&record);
        edited(collection, &mut record, &said);
        // What it holds where a reverse keeps it, as the write found it.
        if let Some(data) = self.save_also(collection, &record, said, also).await? {
            record.data = data;
        }
        Ok(record)
    }

    /// Says what could not be kept with what it is of, after it: whether
    /// all of it was.
    pub(crate) async fn say_after(&self, say: Vec<Say>) -> bool {
        let mut kept = true;
        for Say { topic, source, data } in say {
            kept &= self.factory().emit(&topic, source, data).await.is_ok();
        }
        kept
    }

    /// Writes a record where its collection keeps its records, and says
    /// `say` of it: in the one write, where that is the journal's
    /// database.
    pub(crate) async fn save(&self, collection: &Collection, record: &Record, say: Vec<Say>) -> Result<()> {
        self.save_also(collection, record, say, None).await.map(|_| ())
    }

    /// The same, with what else the write does (`also`), which only a
    /// table kept in the journal's database can do in the same write: one
    /// kept anywhere else is refused, with nothing written. Of a table
    /// whose relations to itself have reverses, the other rows are written
    /// in step in the same write ([`crate::depended`]), and what the row
    /// was written holding is given.
    pub(crate) async fn save_also(
        &self,
        collection: &Collection,
        record: &Record,
        say: Vec<Say>,
        also: Option<Also>,
    ) -> Result<Option<serde_json::Map<String, Value>>> {
        let say: Vec<Say> = say.into_iter().map(|said| said.carrying(collection, &record.data)).collect();
        // A card written with nothing said of it leaves its board owed a
        // look, as one whose saying was not kept does (`crate::unsaid`).
        let owes = collection.name == crate::board::BOARD && say.is_empty();
        if also.is_some() && collection.store != Store::Local {
            return Err(Error::invalid(format!(
                "`{}` keeps its records outside the factory's database, where a change of one and what goes \
                 with it cannot be one write: this is not done for such a table",
                collection.name
            )));
        }
        match collection.store {
            Store::Local => {
                let row = record.clone();
                let counting = self.counted.writing(&collection.project, &collection.name);
                let model = self.also_for(collection, say.first().map(|said| &said.source));
                let table = collection.clone();
                let paired = !typed::depends::reversed(&table.fields).is_empty();
                // A card part of cards of its own board is refused a circle of parts (card 1355), and being part
                // of a card its kind may not be part of (card 1032).
                let parted = table.field(crate::board::PART_OF).is_some();
                // What a card waits on, changed, is changed under the turn every board's changes take (`crate::across`).
                let crossing = paired && crate::across::may_change(&table, record, &say);
                let _across = match crossing {
                    true => Some(self.holding_across().await?),
                    false => None,
                };
                let across = crossing.then(|| self.across.clone());
                let written = self.rows(&collection.project).write(move |writing| {
                    let mut row = row;
                    let before = match paired || parted || model.is_some() || crate::earlier::asks(&say) {
                        true => crate::factory::before(writing, &row.id)?,
                        false => None,
                    };
                    let others = match paired {
                        true => {
                            let across = across.as_ref();
                            match crate::depended::in_step(
                                writing,
                                &table,
                                &mut row,
                                before.as_ref(),
                                &say,
                                across,
                            )? {
                                crate::depended::Kept::Ring(ring) => {
                                    return Ok(Err(crate::depended::ring_refused(&ring)));
                                }
                                crate::depended::Kept::Others(others) => others,
                            }
                        }
                        false => Vec::new(),
                    };
                    if parted {
                        let circle =
                            crate::board::closes(writing.transaction(), &table, &row, before.as_ref())?;
                        if let Some(circle) = circle {
                            return Ok(Err(Error::conflict(kernel::parted::refused(&circle))));
                        }
                        // Nor against what the board's kinds say may be part of which (card 1032).
                        let refused = crate::board::nested_refused(
                            writing.transaction(),
                            &table,
                            &row,
                            before.as_ref(),
                        )?;
                        if let Some(refused) = refused {
                            return Ok(Err(Error::conflict(refused)));
                        }
                    }
                    if let Some(also) = also {
                        also(writing)?;
                    }
                    let watched = crate::automated::watched(writing, &table, &row.id, &say)?;
                    // A row written over one that was there adds none.
                    let was: i64 = writing.transaction().query_row(
                        "SELECT count(*) FROM records WHERE id = ?1",
                        [&row.id],
                        |found| found.get(0),
                    )?;
                    ::windowed::put_record(writing.transaction(), &row, true)?;
                    crate::earlier::said(writing, &table, &row, before.as_ref(), say)?;
                    watched.said(writing, &table, &row)?;
                    if let Some(model) = model {
                        model(writing, &row, before)?;
                    }
                    if let Some(across) = &across {
                        crate::across::keep(
                            writing,
                            across,
                            &table,
                            &row,
                            others.iter().map(|(other, ..)| other),
                        );
                    }
                    for (other, held, said) in others {
                        let said = vec![said];
                        let watched = crate::automated::watched(writing, &table, &other.id, &said)?;
                        ::windowed::put_record(writing.transaction(), &other, true)?;
                        crate::earlier::said(writing, &table, &other, Some(&held), said)?;
                        watched.said(writing, &table, &other)?;
                    }
                    Ok(Ok((1 - was, paired.then_some(row.data))))
                });
                let (written, _) = written.await?;
                let (added, data) = written?;
                counting.moved(Some(added));
                if owes {
                    self.owed.owe(&collection.project);
                }
                return Ok(data);
            }
            Store::Files => {
                let path = format!("{}/{}.md", collection.name, record.number);
                let text = files::write(collection, record);
                self.projects().write(&collection.project, &path, &text, &Principal::system()).await?;
            }
            Store::Service => self.service.put(collection, record).await?,
            // What it keeps beside its file is kept in the write that says so.
            Store::Documents => return self.save_document(collection, record, say).await.map(|()| None),
            Store::Mockups => self.save_mockup(collection, record).await?,
        }
        if !self.say_after(say).await || owes {
            self.owed.owe(&collection.project);
        }
        Ok(None)
    }

    /// Writes several records of one table back, changed, and says `say`
    /// of them, as one write: each through what its model's keeper has a
    /// write of one do (a topic's revision and status), as one written
    /// alone is. Each said thing names the record it is of, by where it is
    /// in `records`. Only a table kept in the journal's database can do it:
    /// a page moved with every page under it, which would otherwise be a
    /// tree half moved wherever the daemon stopped.
    pub async fn put_many_saying(
        &self,
        collection: &Collection,
        records: Vec<Record>,
        say: impl FnOnce(&[Record]) -> Vec<(usize, Say)> + Send,
    ) -> Result<Vec<Record>> {
        if collection.store != Store::Local {
            return Err(Error::invalid(format!(
                "`{}` keeps its records outside the factory's database, where several of them cannot be written \
                 as one: this is not done for such a table",
                collection.name
            )));
        }
        let now = self.factory().now_ms();
        let mut written = Vec::with_capacity(records.len());
        for mut record in records {
            record.data = crate::fields::check(collection, record.data)?;
            self.pointed(collection, &record.data, Some(&record.id)).await?;
            record.updated = changed_at(record.updated, now);
            written.push(record);
        }
        let mut said: Vec<Vec<Say>> = written.iter().map(|_| Vec::new()).collect();
        for (of, one) in say(&written) {
            if let Some(record) = written.get(of) {
                said[of].push(one.carrying(collection, &record.data));
            }
        }
        for (record, says) in written.iter_mut().zip(&said) {
            edited(collection, record, says);
        }
        let models: Vec<_> =
            said.iter().map(|says| self.also_for(collection, says.first().map(|one| &one.source))).collect();
        let (rows, table) = (written.clone(), collection.clone());
        let counting = self.counted.writing(&collection.project, &collection.name);
        let kept = self.rows(&collection.project).write(move |writing| {
            let mut added = 0;
            for ((row, says), model) in rows.into_iter().zip(said).zip(models) {
                let before = match model.is_some() || crate::earlier::asks(&says) {
                    true => crate::factory::before(writing, &row.id)?,
                    false => None,
                };
                let watched = crate::automated::watched(writing, &table, &row.id, &says)?;
                // A row written over one that was there adds none.
                added += 1 - writing.transaction().query_row(
                    "SELECT count(*) FROM records WHERE id = ?1",
                    [&row.id],
                    |found| found.get::<_, i64>(0),
                )?;
                ::windowed::put_record(writing.transaction(), &row, true)?;
                crate::earlier::said(writing, &table, &row, before.as_ref(), says)?;
                watched.said(writing, &table, &row)?;
                if let Some(model) = model {
                    model(writing, &row, before)?;
                }
            }
            Ok(added)
        });
        let (added, _) = kept.await?;
        counting.moved(Some(added));
        Ok(written)
    }

    /// Takes a record away from where its collection keeps its records,
    /// and says `say` of that: in the one write, where that is the
    /// journal's database.
    pub async fn remove_saying(&self, collection: &Collection, record: &Record, say: Vec<Say>) -> Result<()> {
        let say: Vec<Say> = say.into_iter().map(|said| said.carrying(collection, &record.data)).collect();
        match collection.store {
            Store::Local => {
                let id = record.id.clone();
                let counting = self.counted.writing(&collection.project, &collection.name);
                let written = self.rows(&collection.project).write(move |writing| {
                    let gone = writing.transaction().execute("DELETE FROM records WHERE id = ?1", [&id])?;
                    for Say { topic, source, data } in say {
                        writing.say(&topic, source, data)?;
                    }
                    Ok(gone as i64)
                });
                let (gone, _) = written.await?;
                counting.moved(Some(-gone));
                return Ok(());
            }
            Store::Files => {
                let path = format!("{}/{}.md", collection.name, record.number);
                self.projects().remove(&collection.project, &path, &Principal::system()).await?;
            }
            Store::Service => self.service.remove(collection, &record.id).await?,
            Store::Documents => self.remove_document(collection, record).await?,
            Store::Mockups => self.remove_mockup(collection, record).await?,
        }
        self.say_after(say).await;
        Ok(())
    }
}

/// Fleet rows are checked again when acted on. Keep the key whose
/// authority was used, even when a step made the change for its owner.
pub(crate) fn editor(table: &Collection, by: &Principal) -> String {
    match &by.key {
        Some(key) if keeps_writer(table) => format!("key:{key}"),
        _ => by.actor(),
    }
}

/// Direct changes are attributed to the key. For a protected row the
/// same applies to a step, which remains named in the event data.
pub(crate) fn update_source(
    table: &Collection,
    by: &Principal,
    direct: bool,
    mut source: kernel::Source,
) -> kernel::Source {
    if let Some(key) = &by.key
        && (direct || keeps_writer(table))
    {
        source.actor = Some(format!("key:{key}"));
    }
    source
}

/// Says `record` was edited as it is written, where what is said of the
/// write is news of it (`typed::changed::not_news`): a change of what it
/// holds that its history tells, a move, a press; by whoever the first
/// such thing says did it, or the factory for what it says it was done for. A write that changes only what is kept on it
/// for whatever looks after it, or only where it sits, leaves when it was
/// last edited as it was.
pub(crate) fn edited(collection: &Collection, record: &mut Record, said: &[Say]) {
    if let Some(news) = said.iter().find(|one| !typed::changed::not_news(collection, &one.data)) {
        record.edited = record.updated;
        // Written while its table keeps no writer, a row has none: guarded later, nobody is taken to vouch for it.
        record.written_by = keeps_writer(collection)
            .then(|| {
                let approved = news.data["approved_by"].as_str().map(str::to_owned);
                approved.or_else(|| news.source.actor.clone())
            })
            .flatten();
        // The factory's, where it was its own doing (`typed::through`).
        record.edited_by = if keeps_writer(collection)
            && news.source.actor.as_deref().is_some_and(|actor| actor.starts_with("key:"))
        {
            news.source.actor.clone()
        } else {
            kernel::worded::credited(&news.data).or_else(|| news.source.actor.clone())
        };
    }
}

/// Says `record` was made, and last edited, by the factory, where what is
/// said of its making says it was the factory's own doing for something
/// (`typed::through`); by whoever made it otherwise, as it was given.
pub(crate) fn made(collection: &Collection, record: &mut Record, said: &[Say]) {
    if keeps_writer(collection) {
        record.written_by = record.edited_by.clone();
    }
    if let Some(credited) = said.first().and_then(|one| kernel::worded::credited(&one.data)) {
        if !record.edited_by.as_deref().is_some_and(|actor| actor.starts_with("key:")) {
            record.edited_by = Some(credited.clone());
        }
        record.created_by = credited;
    }
}
