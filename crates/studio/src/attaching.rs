//! What is attached to a record: a picture, a video, a log, anything,
//! added by whoever may change the record and read by whoever may read
//! it. A card is a record, so this is a card's too.
//!
//! It is kept the way a channel's attachments are (`talk::attachments`):
//! a file of its own beside the database, in the same folder of the data
//! folder, under an id that is its alone, with its name, its kind, its
//! size and who added it in a row of `record_attachments`. The row is its
//! record's project's, and is kept where that project's records are
//! (`crate::apart`); added and taken away each in one write with what is
//! said of it (`record.attached`, `record.detached`), said as what is said
//! of the record is, so that of a table kept private only whoever may
//! read the table hears it.
//!
//! It is kept by its record's id, as a record's history is: a record in
//! the Trash keeps what is attached to it, which nothing reads while the
//! record is not there, and has it again when it is given back. A record
//! deleted for good, or at once where the factory keeps nothing that is
//! deleted, takes it away with it ([`Collections::forget_attached`]).
//! One taken away goes into the Trash, and is given back from there by
//! the `trash` crate (`trash::attached`).

use std::path::PathBuf;

use journal::{Journal, optional};
use kernel::{Error, Principal, Result};
use serde_json::json;

use crate::board::Through;
use crate::collections::{Collection, Collections, Record, Say, Store};
use crate::records::Records;
use crate::trash::{Kind, Trashed};

mod logs;
pub use logs::Notes;
pub(crate) use logs::target;
pub use windowed::attached::{
    ATTACHED, Attached, DETACHED, Log, MOST, Mark, PREFIX, attached_ids, is_of_a_record, put,
};
use windowed::attached::{COLUMNS, read};

/// Whose each file attached to a record is, all at once, in every journal that keeps records (`storage` asks it
/// before it walks the data folder): its record's project, and whether it is kept from some readers, which it is where
/// its table says what reading its rows takes (`reads`, `crate::closed`). Of a record in the Trash, which has its
/// attachments still, what its entry there says it took; and one whose record is found in neither is kept.
pub async fn whose(journal: &Journal) -> Result<Vec<kernel::storage::Whose>> {
    let mut all = Vec::new();
    for kept in journal.every_records() {
        let found = kept
            .db()
            .call(|connection| {
                let mut statement = connection.prepare(
                    "SELECT a.id, a.project, CASE WHEN r.id IS NOT NULL THEN c.reads IS NOT NULL
                         ELSE NOT EXISTS (SELECT 1 FROM trash t
                             WHERE t.kind = 'record' AND t.thing = a.record AND t.reads IS NULL) END
                     FROM record_attachments a
                     LEFT JOIN records r ON r.id = a.record
                     LEFT JOIN collections c ON c.project = r.project AND c.name = r.collection",
                )?;
                let rows = statement.query_map([], |row| {
                    Ok(kernel::storage::Whose::of(row.get(0)?, row.get(1)?, row.get(2)?))
                })?;
                rows.collect::<rusqlite::Result<Vec<_>>>()
            })
            .await?;
        all.extend(found);
    }
    Ok(all)
}

impl Collections {
    /// Where the files of what is attached are kept, as the studio was opened.
    pub fn attached_in(&self) -> Result<PathBuf> {
        self.attached.get().cloned().ok_or_else(|| Error::internal("the factory keeps nothing attached here"))
    }

    /// What is attached to `record` of `collection`, in the order it was added.
    pub(crate) async fn attached_to(&self, collection: &Collection, record: &str) -> Result<Vec<Attached>> {
        let record = record.to_string();
        let sql = format!("SELECT {COLUMNS} FROM record_attachments WHERE record = ?1 ORDER BY created, id");
        self.rows(&collection.project)
            .db()
            .call(move |connection| connection.prepare(&sql)?.query_map([&record], read)?.collect())
            .await
    }

    /// Whether anything is attached to the record `id`, asked of the
    /// journal of each project the id may be of and of nothing else, with
    /// nothing asked of whose it is: for what is told of a record on the
    /// way of a factory at work (an agent's turn on a card), which reads
    /// the record and who may read it only where something is attached.
    pub async fn any_attached(&self, id: &str) -> Result<bool> {
        let dashes = id.match_indices('-').map(|(at, _)| &id[..at]);
        let mut asked: Vec<Journal> = Vec::new();
        for journal in dashes.map(|project| self.rows(project)) {
            if asked.iter().any(|one| one.name() == journal.name()) {
                continue;
            }
            let record = id.to_string();
            let sql = "SELECT EXISTS (SELECT 1 FROM record_attachments WHERE record = ?1)";
            if journal
                .db()
                .call(move |connection| connection.query_row(sql, [&record], |row| row.get(0)))
                .await?
            {
                return Ok(true);
            }
            asked.push(journal);
        }
        Ok(false)
    }

    /// Takes away what is attached to the documents and the mockups whose
    /// files are `path` of `project` or are under it, a folder, saying
    /// nothing: for a file or a folder deleted for good, or at once. A
    /// file inside a mockup's folder is no mockup, and takes nothing away.
    /// Which file a record is, is asked of its table, and whether it is
    /// under `path` of `kernel::whole::within`, a part of a path at a time.
    pub async fn forget_attached_at(&self, project: &str, path: &str) -> Result<usize> {
        let deleted = std::path::PathBuf::from(path.trim_end_matches('/'));
        let tables = self.list(Some(project)).await?;
        let owner = project.to_string();
        let records: Vec<String> = self
            .rows(project)
            .db()
            .call(move |connection| {
                let sql = "SELECT DISTINCT record FROM record_attachments WHERE project = ?1";
                connection.prepare(sql)?.query_map([&owner], |row| row.get(0))?.collect()
            })
            .await?;
        let mut forgotten = 0;
        for record in records {
            let file = tables.iter().find_map(|table| match table.store {
                Store::Documents => crate::documents::path_of(table, &record)
                    .map(|path| crate::documents::file_of(table, &path)),
                Store::Mockups => crate::mockups::name_of(table, &record)
                    .map(|name| crate::mockups::folder_of(table, &name)),
                _ => None,
            });
            if file.is_some_and(|file| kernel::whole::within(std::path::Path::new(&file), &deleted)) {
                forgotten += self.forget_attached(project, &record).await?;
            }
        }
        Ok(forgotten)
    }

    /// Takes away everything attached to the records of `project`, its rows
    /// and its files, saying nothing: for a project deleted for good, from
    /// the Trash or at once, whose other files go with it.
    pub async fn forget_project_attached(&self, project: &str) -> Result<usize> {
        let mut gone: Vec<String> = Vec::new();
        let journals = [self.rows(project), self.factory().clone()];
        for (at, journal) in journals.iter().enumerate() {
            if at > 0 && journal.name() == journals[0].name() {
                continue;
            }
            let project = project.to_string();
            gone.extend(
                journal
                    .db()
                    .call(move |connection| {
                        let ids: Vec<String> = connection
                            .prepare("SELECT id FROM record_attachments WHERE project = ?1")?
                            .query_map([&project], |row| row.get(0))?
                            .collect::<rusqlite::Result<_>>()?;
                        connection
                            .execute("DELETE FROM record_attachments WHERE project = ?1", [&project])?;
                        Ok(ids)
                    })
                    .await?,
            );
        }
        if let Ok(dir) = self.attached_in() {
            for id in &gone {
                let _ = std::fs::remove_file(dir.join(id));
            }
        }
        Ok(gone.len())
    }

    /// Takes away what is attached to `record` of `project`, its rows and
    /// its files, saying nothing: for a record that is gone for good,
    /// which said so itself.
    pub async fn forget_attached(&self, project: &str, record: &str) -> Result<usize> {
        let record = record.to_string();
        let gone: Vec<String> = self
            .rows(project)
            .db()
            .call(move |connection| {
                let ids: Vec<String> = connection
                    .prepare("SELECT id FROM record_attachments WHERE record = ?1")?
                    .query_map([&record], |row| row.get(0))?
                    .collect::<rusqlite::Result<_>>()?;
                connection.execute("DELETE FROM record_attachments WHERE record = ?1", [&record])?;
                Ok(ids)
            })
            .await?;
        if let Ok(dir) = self.attached_in() {
            for id in &gone {
                let _ = std::fs::remove_file(dir.join(id));
            }
        }
        Ok(gone.len())
    }
}

impl Records {
    /// The record `id` and its table, for `by`, who is told nothing of
    /// one where they may neither read nor change that kind of record,
    /// and is told that there is none where they do not open where it is:
    /// something attached is named by an id of its own, which the layer
    /// before the routes holds to no record.
    async fn found(&self, id: &str, by: &Principal) -> Result<(Collection, Record)> {
        let read = ["board:read", "board:write", "records:read", "records:write"];
        if !read.iter().any(|scope| by.can(scope)) {
            by.require("records:read")?;
        }
        self.collections.record_opened(id, by).await
    }

    /// What is said of something attached, as what is said of its record is.
    pub fn said(
        (collection, record): (&Collection, &Record),
        attached: &Attached,
        by: &Principal,
        through: Option<&Through>,
    ) -> Say {
        let mut data = json!({
            "id": attached.record, "project": collection.project, "collection": collection.name,
            "attachment": attached.id, "name": attached.name, "media": attached.media, "size": attached.size,
            "by": attached.by,
        });
        // A page's says its place, by which it is told (decision 0012, D6), as what is said of its record is.
        if let Some(place) = Records::about(record).get("place") {
            data["place"] = place.clone();
        }
        let (source, data) = crate::board::told(by, through, data);
        Say { topic: String::new(), source: source.taking(collection.reads.as_deref()), data }
    }

    /// Attaches a file to the record `id`, for `by`, who may change it:
    /// its name, what it says it is where it says, and what it holds.
    pub async fn attach(
        &self,
        id: &str,
        (name, media): (&str, Option<&str>),
        bytes: Vec<u8>,
        by: &Principal,
        through: Option<&Through>,
    ) -> Result<Attached> {
        self.attach_log(id, (name, media), bytes, by, through, Notes::default()).await
    }

    /// The record `id` and its table, where `by` may attach something to it
    /// now: what is asked before anything is read of the file that is to be
    /// attached, so that a record they are not shown is refused as one that
    /// is not there, whatever file they name.
    pub async fn may_attach(&self, id: &str, by: &Principal) -> Result<(Collection, Record)> {
        let (collection, record) = self.found(id, by).await?;
        collection.may_change(by)?;
        ::typed::models::not_held(&collection, &record.id, &record.data)?;
        Ok((collection, record))
    }

    pub async fn attach_log(
        &self,
        id: &str,
        (name, media): (&str, Option<&str>),
        bytes: Vec<u8>,
        by: &Principal,
        through: Option<&Through>,
        notes: Notes,
    ) -> Result<Attached> {
        let (collection, record) = self.may_attach(id, by).await?;
        if bytes.is_empty() {
            return Err(Error::invalid("there is nothing in that file to attach"));
        }
        let most = talk::attachments::MAX_ATTACHMENT_BYTES;
        if bytes.len() > most {
            return Err(Error::invalid(format!(
                "that is too large to attach: the most is {} MB. Put it in the project and say where it is",
                most / (1024 * 1024)
            )));
        }
        let collections = &self.collections;
        let _turn = collections.changing(&record.id).await;
        if collections.attached_to(&collection, &record.id).await?.len() >= MOST {
            return Err(Error::invalid(format!(
                "`{}` carries {MOST} attachments, which is the most a record carries: take one away first",
                record.id
            )));
        }
        let name = talk::attachments::plain_name(name);
        let said = media
            .map(|media| media.split(';').next().unwrap_or_default().trim())
            .filter(|media| !media.is_empty() && *media != "application/octet-stream");
        let journal = &self.journal;
        let attached = Attached {
            id: journal.new_id(PREFIX),
            record: record.id.clone(),
            media: said.map_or_else(|| talk::attachments::media_of(&name).to_string(), str::to_string),
            size: bytes.len() as u64,
            name,
            by: match (through, &by.key) {
                (None, Some(key)) => format!("key:{key}"),
                _ => by.actor(),
            },
            who: by.name.clone(),
            at: journal.now_ms(),
            log: notes.index(&bytes)?,
        };
        let file = collections.attached_in()?.join(&attached.id);
        std::fs::write(&file, bytes)?;
        let say =
            Self::said((&collection, &record), &attached, by, through).carrying(&collection, &record.data);
        let (row, project) = (attached.clone(), collection.project.clone());
        let written = collections.rows(&collection.project).write(move |writing| {
            put(writing, &project, &row)?;
            writing.say("record.attached", say.source.clone(), say.data.clone())?;
            for mark in row.log.iter().flat_map(|log| &log.marks) {
                logs::announce(writing, &say, mark, false)?;
            }
            Ok(())
        });
        if let Err(error) = written.await {
            let _ = std::fs::remove_file(&file);
            return Err(error);
        }
        Ok(attached)
    }

    /// What is attached to the record `id`, for `by`, who may read it.
    pub async fn attachments(&self, id: &str, by: &Principal) -> Result<Vec<Attached>> {
        let (collection, record) = self.found(id, by).await?;
        collection.may_read(by)?;
        self.collections.attached_to(&collection, &record.id).await
    }

    /// Something attached to a record, by its id, and where its file is,
    /// for `by`, who may read the record. One of a record that is not
    /// there (in the Trash, or gone) answers as one that is not.
    pub async fn attachment(&self, id: &str, by: &Principal) -> Result<(Attached, PathBuf)> {
        let missing = || Error::not_found(format!("there is nothing attached called `{id}`"));
        let mut found = None;
        for journal in self.journal.every_records() {
            let lookup = id.to_string();
            let sql = format!("SELECT {COLUMNS} FROM record_attachments WHERE id = ?1");
            found = journal
                .db()
                .call(move |connection| optional(connection.query_row(&sql, [&lookup], read)))
                .await?;
            if found.is_some() {
                break;
            }
        }
        let attached = found.ok_or_else(missing)?;
        let (collection, _) = self.found(&attached.record, by).await.map_err(|err| match err.kind {
            kernel::ErrorKind::NotFound => missing(),
            _ => err,
        })?;
        collection.may_read(by)?;
        let file = self.collections.attached_in()?.join(&attached.id);
        Ok((attached, file))
    }

    /// Takes something attached to the record `record` away, for `by`, who
    /// may change it.
    pub async fn detach(
        &self,
        record: &str,
        id: &str,
        by: &Principal,
        through: Option<&Through>,
    ) -> Result<(Attached, Option<String>)> {
        let (collection, found) = self.found(record, by).await?;
        collection.may_change(by)?;
        let collections = &self.collections;
        let _turn = collections.changing(&found.id).await;
        let attached = collections.attached_to(&collection, &found.id).await?;
        let attached = attached
            .into_iter()
            .find(|one| one.id == id)
            .ok_or_else(|| Error::not_found(format!("`{}` has nothing attached called `{id}`", found.id)))?;
        let mut say =
            Self::said((&collection, &found), &attached, by, through).carrying(&collection, &found.data);
        let file = collections.attached_in()?.join(&attached.id);
        // Into the Trash where the factory keeps what is deleted: its row
        // there with what is said in one write, and then its file moved
        // into the entry's folder, so that a stop between leaves it where
        // it was, which giving it back and deleting it for good look in too.
        let folder = collections.projects().trash_folder();
        let keeps = !crate::trash::keeping(collections.factory()).await.at_once();
        let entry = folder.as_ref().filter(|_| keeps).map(|folder| {
            let at = self.journal.now_ms();
            let mut entry = Trashed::new(
                self.journal.new_id("trash"),
                Kind::Attachment,
                &found.id,
                &collection.project,
                &by.actor(),
                at,
            );
            entry.table = Some(collection.name.clone());
            entry.called = attached.name.clone();
            entry.reads = collection.reads.clone();
            entry.kept = json!(attached);
            (entry, folder.clone())
        });
        if let Some((entry, _)) = &entry {
            say.data["trash"] = json!(entry.id);
            say.data["into"] = json!("the Trash");
        }
        let (gone, put) = (attached.id.clone(), entry.as_ref().map(|(entry, _)| entry.clone()));
        let written = collections.rows(&collection.project).write(move |writing| {
            writing.transaction().execute("DELETE FROM record_attachments WHERE id = ?1", [&gone])?;
            writing.say("record.detached", say.source, say.data)?;
            match &put {
                Some(entry) => crate::trash::put_in(writing, entry),
                None => Ok(()),
            }
        });
        written.await?;
        match entry {
            Some((entry, folder)) => {
                let kept = folder.join(&entry.id);
                std::fs::create_dir_all(&kept)?;
                std::fs::rename(&file, kept.join(crate::trash::KEPT))?;
                Ok((attached, Some(entry.id)))
            }
            None => {
                let _ = std::fs::remove_file(&file);
                Ok((attached, None))
            }
        }
    }
}
