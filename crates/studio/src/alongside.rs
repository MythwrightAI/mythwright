//! A library's documents' own fields kept beside the files, in the
//! factory's own data, where the library says so (`fields_kept: beside`);
//! and what each has of a page (its summary, icon, cover and discussion,
//! `typed::documents::PAGE`), whatever the library says.
//!
//! A library's files may be somebody else's to show as they are: the
//! guides of a repository, read on its host's pages, where a block of
//! settings at the head of a file is drawn as a table above it. So a
//! library can keep what its documents say beyond their title, their text
//! and where they are (tags, and any field its table declares) here, and
//! write nothing into a file for it.
//!
//! Each document that has any is a row of the project's `records`, by the
//! document's id, of its library, holding those fields and nothing else:
//! where a table's rows are, so that it goes wherever the project's
//! records go (a project's own journal, a copy of the factory), and is
//! written in the one write that says it was ([`journal::Journal::write`]).
//! A file read again is the same document, and has them still; a file
//! moved is another document, and they stay with the id it had, as its
//! history and what was said on it do. A file taken away leaves its row:
//! given back from the Trash, or written there again, it has them again.
//!
//! What a file's own block of settings says is the file's, and stands over
//! the row: it is read from there and written there, so a document that
//! had a block before its library kept its fields beside it goes on as it
//! was. The mark that says a document is public is the file's too
//! ([`::pages::document::MARK`]): it is how a repository says it.

use std::collections::HashMap;

use journal::optional;
use kernel::Result;
use rusqlite::params;
use serde_json::{Map, Value};

use crate::collections::{Collection, Collections, Record};
use crate::whole::Say;

impl Collections {
    /// What is kept beside the files of every document of `collection`
    /// that has anything kept, by its id.
    pub(crate) async fn beside_all(
        &self,
        collection: &Collection,
    ) -> Result<HashMap<String, Map<String, Value>>> {
        let (project, name) = (collection.project.clone(), collection.name.clone());
        self.rows(&collection.project)
            .db()
            .call(move |connection| {
                let mut statement = connection
                    .prepare_cached("SELECT id, data FROM records WHERE project = ?1 AND collection = ?2")?;
                let rows = statement.query_map(params![project, name], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                })?;
                let mut found = HashMap::new();
                for row in rows {
                    let (id, data) = row?;
                    found.insert(id, serde_json::from_str(&data).unwrap_or_default());
                }
                Ok(found)
            })
            .await
    }

    /// What is kept beside the file of the document `id`, if anything is.
    pub(crate) async fn beside_one(
        &self,
        collection: &Collection,
        id: &str,
    ) -> Result<Option<Map<String, Value>>> {
        let (project, name, id) = (collection.project.clone(), collection.name.clone(), id.to_string());
        let data: Option<String> = self
            .rows(&collection.project)
            .db()
            .call(move |connection| {
                optional(connection.query_row(
                    "SELECT data FROM records WHERE id = ?1 AND project = ?2 AND collection = ?3",
                    params![id, project, name],
                    |row| row.get(0),
                ))
            })
            .await?;
        Ok(data.map(|data| serde_json::from_str(&data).unwrap_or_default()))
    }

    /// Keeps beside the document's file what of `record` its file does not
    /// keep (`kept`: that of it, which [`crate::documents::beside_of`]
    /// gives), and says `say` of it, as one write, after its file was
    /// written. A document with nothing kept beside it has no row.
    pub(crate) async fn keep_beside(
        &self,
        collection: &Collection,
        record: &Record,
        kept: Map<String, Value>,
        say: Vec<Say>,
    ) -> Result<()> {
        let row = record.clone();
        // What the keeper of pages says of a change of how a document stands (its status, its discussion), in this
        // write, from what was kept beside its file before.
        let model = self.also_for(collection, say.first().map(|said| &said.source));
        self.rows(&collection.project)
            .write(move |writing| {
                let before = match model.is_some() {
                    true => crate::factory::before(writing, &row.id)?,
                    false => None,
                };
                let transaction = writing.transaction();
                match kept.is_empty() {
                    true => {
                        transaction.execute(
                            "DELETE FROM records WHERE id = ?1 AND project = ?2 AND collection = ?3",
                            params![row.id, row.project, row.collection],
                        )?;
                    }
                    // Made once, and changed after: when it was first given a field stays.
                    false => {
                        transaction.execute(
                            "INSERT INTO records (id, project, collection, number, data, position, created_by, created, updated)
                             VALUES (?1, ?2, ?3, 0, ?4, 0, ?5, ?6, ?6)
                             ON CONFLICT (id) DO UPDATE SET data = excluded.data, updated = excluded.updated",
                            params![row.id, row.project, row.collection, Value::Object(kept).to_string(), row.created_by, row.updated],
                        )?;
                    }
                }
                for Say { topic, source, data } in say {
                    writing.say(&topic, source, data)?;
                }
                if let Some(model) = model {
                    model(writing, &row, Some(before.unwrap_or_default()))?;
                }
                Ok(())
            })
            .await?;
        Ok(())
    }

    /// Carries what each document of `collection` had under the id it had to the id it has now that its file
    /// moved (`moved`, each was and is; card 735), saying `say` (a `document.moved` of each): what it keeps beside its
    /// file goes with it at once. The lines of its history go when the keeper of histories comes to what was said
    /// ([`Collections::carry_lines`]), which is after every line said of it before.
    pub async fn carry(
        &self,
        collection: &Collection,
        moved: Vec<(String, String)>,
        say: Vec<Say>,
    ) -> Result<()> {
        let (project, name) = (collection.project.clone(), collection.name.clone());
        self.rows(&collection.project)
            .write(move |writing| {
                // A row is never given another id (`records_project_stays`): it is written again under the new one,
                // over what a file once there left, and the old one goes.
                for (was, is) in &moved {
                    let transaction = writing.transaction();
                    transaction.execute(
                        "DELETE FROM records WHERE id = ?1 AND project = ?2 AND collection = ?3",
                        params![is, project, name],
                    )?;
                    transaction.execute(
                        "INSERT INTO records (id, project, collection, number, data, position, created_by, created, updated)
                         SELECT ?2, project, collection, number, data, position, created_by, created, updated
                         FROM records WHERE id = ?1 AND project = ?3 AND collection = ?4",
                        params![was, is, project, name],
                    )?;
                    transaction.execute(
                        "DELETE FROM records WHERE id = ?1 AND project = ?2 AND collection = ?3",
                        params![was, project, name],
                    )?;
                }
                for Say { topic, source, data } in say {
                    writing.say(&topic, source, data)?;
                }
                Ok(())
            })
            .await?;
        Ok(())
    }

    /// Keeps the lines of the history of a document that moved (`was`) under the id it has now (`is`) too, as they
    /// are, with what its words were before each change: what was said on it is read with it where it is now.
    /// Nothing of those lines is changed or taken away under the old id. Asked by the keeper of histories as it comes
    /// to the move, so that every line said before it is there to be carried, however quickly the move followed.
    pub(crate) async fn carry_lines(&self, was: &str, is: &str) -> Result<()> {
        for journal in self.may_keep(was) {
            let (was, is) = (was.to_string(), is.to_string());
            journal
                .write(move |writing| {
                    let transaction = writing.transaction();
                    transaction.execute(
                        "INSERT OR IGNORE INTO record_history (record, seq, ts, topic, actor, who, said, data)
                         SELECT ?2, seq, ts, topic, actor, who, said, data FROM record_history WHERE record = ?1",
                        params![was, is],
                    )?;
                    transaction.execute(
                        "INSERT OR IGNORE INTO record_earlier (record, seq, field, was, ts)
                         SELECT ?2, seq, field, was, ts FROM record_earlier WHERE record = ?1",
                        params![was, is],
                    )?;
                    Ok(())
                })
                .await?;
        }
        Ok(())
    }
}
