//! What a search reads of the runner's rows to find instances and runs by
//! what they are called: of each instance with no parent, its id, its
//! behaviour, its key, its project and when it was made; of each run, its
//! id, its instance and when it began. The search asks it at every
//! keystroke (card 1344), so nothing else of a row is read: an instance's
//! whole row carries its text, its params and its state, and a run's what
//! set it off and what it gave, many times the size of what it is called.

use kernel::Result;
use rusqlite::Row;

use crate::store::{Store, collect};

/// An instance with no parent as a search finds it by name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Called {
    pub id: String,
    pub behaviour: String,
    pub key: String,
    pub project: Option<String>,
    pub created: i64,
}

/// A run as a search finds it by its id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunCalled {
    pub id: String,
    pub instance: String,
    pub started: i64,
}

fn read_called(row: &Row<'_>) -> rusqlite::Result<Called> {
    Ok(Called {
        id: row.get(0)?,
        behaviour: row.get(1)?,
        key: row.get(2)?,
        project: row.get(3)?,
        created: row.get(4)?,
    })
}

fn read_run_called(row: &Row<'_>) -> rusqlite::Result<RunCalled> {
    Ok(RunCalled { id: row.get(0)?, instance: row.get(1)?, started: row.get(2)? })
}

impl Store {
    /// The `limit` newest instances with no parent, a project's where one
    /// is named, as [`Store::processes`] would list them asked for roots
    /// alone, with only what they are called. Handed to the database's
    /// thread as it is asked, so that many asked one after the other are
    /// worked on at once.
    pub fn called(
        &self,
        project: Option<String>,
        limit: usize,
        opened: Option<String>,
    ) -> impl Future<Output = Result<Vec<Called>>> + Send + use<> {
        self.db.call(move |connection| match (project, opened) {
            (None, Some(opened)) => collect(
                connection,
                &format!(
                    "SELECT id, behaviour, key, project, created FROM instances
                     WHERE parent IS NULL AND (project IS NULL OR project IN (SELECT value FROM json_each(?1)))
                     ORDER BY rowid DESC LIMIT {limit}"
                ),
                [opened],
                read_called,
            ),
            (None, None) => collect(
                connection,
                &format!(
                    "SELECT id, behaviour, key, project, created FROM instances
                         WHERE parent IS NULL ORDER BY rowid DESC LIMIT {limit}"
                ),
                [],
                read_called,
            ),
            (Some(project),_) => collect(
                connection,
                &format!(
                    "SELECT id, behaviour, key, project, created FROM instances
                         WHERE parent IS NULL AND project = ?1 ORDER BY rowid DESC LIMIT {limit}"
                ),
                [&project],
                read_called,
            ),
        })
    }

    /// The `limit` most recent runs, of those applied for a project where
    /// one is named, as [`Store::recent_runs`] would list them, with only
    /// what they are called, handed to the database's thread as it is asked.
    pub fn runs_called(
        &self,
        project: Option<String>,
        limit: usize,
        opened: Option<String>,
    ) -> impl Future<Output = Result<Vec<RunCalled>>> + Send + use<> {
        self.db.call(move |connection| match (project, opened) {
            (None, Some(opened)) => collect(
                connection,
                &format!(
                    "SELECT id, instance, started FROM runs
                     WHERE instance IN (SELECT id FROM instances WHERE project IS NULL
                        OR project IN (SELECT value FROM json_each(?1)))
                     ORDER BY rowid DESC LIMIT {limit}"
                ),
                [opened],
                read_run_called,
            ),
            (None, None) => collect(
                connection,
                &format!("SELECT id, instance, started FROM runs ORDER BY rowid DESC LIMIT {limit}"),
                [],
                read_run_called,
            ),
            (Some(project), _) => collect(
                connection,
                &format!(
                    "SELECT id, instance, started FROM runs
                         WHERE instance IN (SELECT id FROM instances WHERE project = ?1)
                         ORDER BY rowid DESC LIMIT {limit}"
                ),
                [&project],
                read_run_called,
            ),
        })
    }
}
