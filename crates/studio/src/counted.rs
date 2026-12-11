//! How many records a table kept in this database has, kept by the daemon.
//!
//! Counted by a statement it walks every row of the table's index to
//! answer, which for a table of a million rows is a million steps; and it
//! is asked each time the table is declared again. So it is counted once,
//! the first time it is asked after the daemon starts, and from then moved
//! by the daemon's own writes that add a row or take one away (`whole`,
//! `trash`), each by what that write found and did in its own transaction.
//! It is kept in memory and nowhere else: a daemon started again, a copy
//! of a factory and a project moved to a journal of its own (which is done
//! with the factory stopped) each count it again from the rows.
//!
//! A count is kept only where nothing that could move it was under way
//! between asking for it and having it: a write that had begun and not
//! ended, or one that ended meanwhile, leaves it to be counted again next
//! time. A write that ends with nothing known of what it did (it failed,
//! or whoever waited for it went away) forgets what was kept.
//!
//! What is kept is this `Collections`' own: rows written by anything else
//! than it (a test's statement, a second studio opened over the same
//! journal) are not known to it until the daemon starts again.

use kernel::Result;
use rusqlite::params;

use crate::collections::{Collection, Collections, Store};

pub(crate) use windowed::counted::Counted;

impl Collections {
    /// How many records `table` has: kept, for one kept in this database,
    /// and counted where they are kept for any other.
    pub async fn count(&self, table: &Collection) -> Result<usize> {
        if table.store != Store::Local {
            return Ok(self.records(table).await?.len());
        }
        let key = (table.project.clone(), table.name.clone());
        let asked = self.counted.with(&key, |kept| match kept.count {
            Some(count) => Err(count),
            None => Ok((kept.writing, kept.turns)),
        });
        let (writing, turns) = match asked {
            Err(count) => return Ok(count as usize),
            Ok(asked) => asked,
        };
        let (project, name) = key.clone();
        let counted: i64 = self
            .rows(&table.project)
            .db()
            .call(move |connection| {
                connection.query_row(
                    "SELECT count(*) FROM records WHERE project = ?1 AND collection = ?2",
                    params![project, name],
                    |row| row.get(0),
                )
            })
            .await?;
        self.counted.with(&key, |kept| {
            if writing == 0 && kept.writing == 0 && kept.turns == turns {
                kept.count = Some(counted);
            }
        });
        Ok(counted as usize)
    }
}
