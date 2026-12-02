//! What is kept of running blocks: the last run of each block of a page
//! by each who ran it, what each person allowed once, whether a project
//! keeps runs for all or each to who ran it, and a page's hidden tests. The factory's own
//! tables, never a project's: a page may be a topic, which is the factory's.

use journal::optional;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub(crate) const SCHEMA: &[&str] = &[
    "
    CREATE TABLE code_runs (
        page TEXT NOT NULL,
        block INTEGER NOT NULL,
        by TEXT NOT NULL,
        project TEXT,
        language TEXT NOT NULL,
        code TEXT NOT NULL,
        at INTEGER NOT NULL,
        outcome TEXT NOT NULL,
        PRIMARY KEY (page, block, by)
    ) WITHOUT ROWID;
    CREATE TABLE code_allowed (
        who TEXT NOT NULL,
        what TEXT NOT NULL,
        at INTEGER NOT NULL,
        PRIMARY KEY (who, what)
    ) WITHOUT ROWID;
    CREATE TABLE code_shown (
        project TEXT PRIMARY KEY,
        shown TEXT NOT NULL
    ) WITHOUT ROWID;
",
    "
    CREATE TABLE code_tests (
        page TEXT NOT NULL,
        name TEXT NOT NULL,
        tests TEXT NOT NULL,
        by TEXT NOT NULL,
        at INTEGER NOT NULL,
        PRIMARY KEY (page, name)
    ) WITHOUT ROWID;
",
];

/// How a project keeps the last run of each block: for whoever reads its
/// pages (`all`, the usual), or each to who ran it (`own`).
pub const SHOWN: &[&str] = &["all", "own"];
/// What a project keeps where nobody said.
pub const SHOWN_USUALLY: &str = "all";

/// How a run went.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {
    /// The runner's line that ran it.
    pub runner: String,
    /// Where it got to: `build` where it did not build, `run` otherwise.
    pub stage: String,
    pub output: String,
    pub errors: String,
    /// The code it ended with, where it ended by itself.
    pub exit: Option<i32>,
    /// The signal that ended it, where one did.
    pub signal: Option<i32>,
    /// How long it ran, and how long building it took, in milliseconds.
    pub ms: u64,
    pub built_ms: Option<u64>,
    /// Why it was stopped, in a sentence, where it was.
    pub stopped: Option<String>,
    /// More was printed than is kept.
    pub cut: bool,
    /// Whether a wall was held around it.
    pub walled: bool,
    /// The GPU it was given, by its name, where it was given one.
    pub gpu: Option<String>,
    /// How its hidden tests went, where it was run with some.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tests: Option<crate::tested::Tested>,
}

/// A run as it is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub page: String,
    pub block: i64,
    pub by: String,
    pub project: Option<String>,
    pub language: String,
    pub code: String,
    pub at: i64,
    pub outcome: Outcome,
}

impl Row {
    pub(crate) fn write(&self, connection: &Connection) -> rusqlite::Result<()> {
        let outcome = serde_json::to_string(&self.outcome).unwrap_or_default();
        connection.execute(
            "INSERT INTO code_runs (page, block, by, project, language, code, at, outcome)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT (page, block, by) DO UPDATE SET project = excluded.project, language = excluded.language,
             code = excluded.code, at = excluded.at, outcome = excluded.outcome",
            params![self.page, self.block, self.by, self.project, self.language, self.code, self.at, outcome],
        )?;
        Ok(())
    }
}

/// Every run kept of `page`, by everyone, newest first.
pub(crate) fn of_page(connection: &Connection, page: &str) -> rusqlite::Result<Vec<Row>> {
    let mut statement = connection.prepare(
        "SELECT page, block, by, project, language, code, at, outcome FROM code_runs WHERE page = ?1
         ORDER BY at DESC, by",
    )?;
    statement
        .query_map([page], |row| {
            let outcome: String = row.get(7)?;
            Ok(Row {
                page: row.get(0)?,
                block: row.get(1)?,
                by: row.get(2)?,
                project: row.get(3)?,
                language: row.get(4)?,
                code: row.get(5)?,
                at: row.get(6)?,
                outcome: serde_json::from_str(&outcome).unwrap_or_default(),
            })
        })?
        .collect()
}

/// Of a page's runs (newest first), what is shown to `asker`: the last of
/// each block by anybody where its project keeps runs for all, and their
/// own last where it keeps each to who ran it.
pub fn shown_to(rows: Vec<Row>, shown: &str, asker: &str) -> Vec<Row> {
    let mut seen = std::collections::BTreeSet::new();
    let mut kept: Vec<Row> = rows
        .into_iter()
        .filter(|row| shown != "own" || row.by == asker)
        .filter(|row| seen.insert(row.block))
        .collect();
    kept.sort_by_key(|row| row.block);
    kept
}

/// What `who` allowed once, of `what`.
pub(crate) fn allowed(connection: &Connection, who: &str, what: &str) -> rusqlite::Result<bool> {
    let found: Option<i64> = optional(connection.query_row(
        "SELECT at FROM code_allowed WHERE who = ?1 AND what = ?2",
        params![who, what],
        |row| row.get(0),
    ))?;
    Ok(found.is_some())
}

/// Keeps that `who` allowed `what`; whether it was not kept already.
pub(crate) fn allow(connection: &Connection, who: &str, what: &str, at: i64) -> rusqlite::Result<bool> {
    let added = connection.execute(
        "INSERT INTO code_allowed (who, what, at) VALUES (?1, ?2, ?3) ON CONFLICT (who, what) DO NOTHING",
        params![who, what, at],
    )?;
    Ok(added > 0)
}

/// How `project` keeps runs: as it was set, or as it is where nobody set it.
pub(crate) fn shown(connection: &Connection, project: Option<&str>) -> rusqlite::Result<String> {
    let Some(project) = project else { return Ok(SHOWN_USUALLY.into()) };
    let found: Option<String> = optional(connection.query_row(
        "SELECT shown FROM code_shown WHERE project = ?1",
        [project],
        |row| row.get(0),
    ))?;
    Ok(found.unwrap_or_else(|| SHOWN_USUALLY.into()))
}

pub(crate) fn set_shown(connection: &Connection, project: &str, shown: &str) -> rusqlite::Result<bool> {
    if self::shown(connection, Some(project))? == shown {
        return Ok(false);
    }
    connection.execute(
        "INSERT INTO code_shown (project, shown) VALUES (?1, ?2)
         ON CONFLICT (project) DO UPDATE SET shown = excluded.shown",
        params![project, shown],
    )?;
    Ok(true)
}

/// A run as it is handed out.
pub fn said(row: &Row, who: &str) -> Value {
    serde_json::json!({
        "page": row.page,
        "block": row.block,
        "by": row.by,
        "who": who,
        "at": row.at,
        "language": row.language,
        "code": row.code,
        "project": row.project,
        "outcome": row.outcome,
    })
}

/// A page's hidden tests of one name, as they are kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hidden {
    pub name: String,
    pub tests: String,
    pub by: String,
    pub at: i64,
}

/// The hidden tests of `page`, each by its name; of one name where `name` says it.
pub(crate) fn tests_of(
    connection: &Connection,
    page: &str,
    name: Option<&str>,
) -> rusqlite::Result<Vec<Hidden>> {
    let mut statement = connection.prepare(
        "SELECT name, tests, by, at FROM code_tests WHERE page = ?1 AND (?2 IS NULL OR name = ?2) ORDER BY name",
    )?;
    statement
        .query_map(params![page, name], |row| {
            Ok(Hidden { name: row.get(0)?, tests: row.get(1)?, by: row.get(2)?, at: row.get(3)? })
        })?
        .collect()
}

/// Keeps `page`'s hidden tests called `hidden.name`, or takes them away where
/// they are empty; whether anything changed.
pub(crate) fn set_tests(connection: &Connection, page: &str, hidden: &Hidden) -> rusqlite::Result<bool> {
    if hidden.tests.trim().is_empty() {
        let taken = connection
            .execute("DELETE FROM code_tests WHERE page = ?1 AND name = ?2", params![page, hidden.name])?;
        return Ok(taken > 0);
    }
    let was = tests_of(connection, page, Some(&hidden.name))?;
    if was.first().is_some_and(|was| was.tests == hidden.tests) {
        return Ok(false);
    }
    connection.execute(
        "INSERT INTO code_tests (page, name, tests, by, at) VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT (page, name) DO UPDATE SET tests = excluded.tests, by = excluded.by, at = excluded.at",
        params![page, hidden.name, hidden.tests, hidden.by, hidden.at],
    )?;
    Ok(true)
}
