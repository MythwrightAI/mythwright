//! A project's tables and which of its tables are in the Trash, read in one
//! piece of work.
//!
//! Putting a table in the Trash takes its row out of `collections` and
//! puts it in `trash` in one write, and giving it back does the opposite in
//! one write (`trash::tabled`). Read as two reads, one of each, a write
//! between them can be missed by both: the table read before it is given
//! back, and the Trash after, and it is in neither. The keeper of the
//! projects' parts took a table's row away so, though the table was only
//! ever in one place or the other, and gave it a new row (B3,
//! `topics::partrows`). One call on the journal's thread, which writes go
//! through too, sees the one or the other.

use journal::Journal;
use kernel::Result;
use kernel::trash::Kind;

use crate::collections::{COLLECTION, Collections, read_collection};
use ::typed::Collection;

impl Collections {
    /// The tables of `project`, and the names of those of its tables in the Trash, as of one moment.
    pub async fn tables_and_trashed(&self, project: &str) -> Result<(Vec<Collection>, Vec<String>)> {
        let journal: Journal = self.rows(project);
        let project = project.to_string();
        let (tables, trashed) = journal
            .db()
            .call(move |connection| {
                let mut tables = connection.prepare_cached(&format!(
                    "SELECT {COLLECTION} FROM collections WHERE project = ?1 ORDER BY project, name"
                ))?;
                let tables =
                    tables.query_map([&project], read_collection)?.collect::<rusqlite::Result<Vec<_>>>()?;
                let mut trashed =
                    connection.prepare_cached("SELECT thing FROM trash WHERE kind = ?1 AND project = ?2")?;
                let trashed = trashed
                    .query_map([Kind::Table.as_str(), project.as_str()], |row| row.get(0))?
                    .collect::<rusqlite::Result<Vec<String>>>()?;
                Ok((tables, trashed))
            })
            .await?;
        Ok((tables.into_iter().map(|table| self.known(table)).collect(), trashed))
    }
}
