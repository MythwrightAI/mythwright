//! A library's documents' own fields kept beside the files, in the
//! factory's own data, where the library says so (`fields_kept: beside`).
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
    /// that has anything kept, by its id; nothing, for a library that
    /// keeps its fields in its files.
    pub(crate) async fn beside_all(
        &self,
        collection: &Collection,
    ) -> Result<HashMap<String, Map<String, Value>>> {
        if collection.fields_kept.in_file() {
            return Ok(HashMap::new());
        }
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
        if collection.fields_kept.in_file() {
            return Ok(None);
        }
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
    /// gives), and says `say` of it, as one write. A document with
    /// nothing kept beside it has no row. A library that keeps its fields
    /// in its files keeps nothing here, and `say` is said after its file
    /// was written.
    pub(crate) async fn keep_beside(
        &self,
        collection: &Collection,
        record: &Record,
        kept: Map<String, Value>,
        say: Vec<Say>,
    ) -> Result<()> {
        if collection.fields_kept.in_file() {
            self.say_after(say).await;
            return Ok(());
        }
        let row = record.clone();
        self.rows(&collection.project)
            .write(move |writing| {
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
                Ok(())
            })
            .await?;
        Ok(())
    }
}
