//! Runs deleted after the days their project keeps them, through the
//! Trash, and given back from there.
//!
//! Only a packed run is deleted, and only one that ended before the cut
//! and that nothing live needs ([`night`]'s holds). Each night deletes a
//! batch at a time, the runs of a few parts, under the project's archive
//! lock: the batch's deletions file (`deleted/<night>.<batch>.<n>.gz` of
//! the project's archive, a line a run with its row, its event's data, its
//! steps and its logs) is written and on the disk first, then every part
//! that keeps some of its runs is written again without them, and then
//! one write, waiting for the disk and checked, takes the runs' rows and
//! every row kept by run, writes where each went (`runs_gone`) and the
//! batch (`runs_deleted`), and names the rewritten parts for every run
//! they keep. Only then are the old parts removed, and the runs' logs. So
//! no stop leaves a deleted run's line in a part a row names; a file no
//! row names is swept by the next pass, and logs a stop left are taken by
//! it ([`Archive::forget_owed`]).
//!
//! The Trash lists a project's batches a night at a time, to its owner
//! alone ([`nights`]); giving them back ([`back`]) puts their lines into
//! new parts and their rows back, and emptying it ([`back`]) lets them go
//! for good. A removal of a comment's words reaches a deleted run through
//! its `run_named` rows and `runs_gone`, and writes its deletions file
//! again ([`again`]).
//!
//! Nothing is deleted before the day the factory first said it would
//! delete ([`deleting_from`]): fourteen days after the first night that
//! found runs due, told to its owner then.

mod again;
mod back;
mod night;

use std::collections::HashSet;
use std::path::PathBuf;

use journal::{Journal, Logs};
use kernel::Result;
use rusqlite::{Connection, params};
use serde_json::{Map, Value};

use super::{Archive, Place, as_said, project_of_run};

pub use back::GivenBack;
pub use night::Deleted;

/// The folder of a project's archive that keeps its deletions files.
pub const DELETIONS: &str = "deleted";
/// Said in the write that deletes a batch, that gives runs back, and that lets a night's runs go for good.
pub const DELETED: &str = "runs.deleted";
pub const GIVEN_BACK: &str = "runs.given_back";
pub const ERASED: &str = "runs.erased";
/// How many days after the first night that found runs due the first are deleted.
pub const WAIT_DAYS: i64 = 14;
/// How many parts' runs one batch deletes at most, and how many runs, a part's runs split between batches where
/// they come to more: what the one write that deletes them costs goes by its runs. Measured (`docs/design/runs-kept.md`,
/// §2, *Measured by K3*): eight parts of 8,000 telemetry runs, a batch's write 135 to 252 ms in four nights of
/// 8,000 a batch, the whole night 2.9 to 3.6 s; at 2,000 a batch 74 to 404 ms and a night twice as long, each part
/// written again four times.
pub const BATCH_PARTS: usize = 8;
pub const BATCH_RUNS: usize = super::PART_RUNS;
/// Where the day deleting begins is kept, of the factory's small durable state.
const BEGINS: (&str, &str) = ("runs.deleting", "from");

/// The day (milliseconds since 1970) from which the factory deletes runs:
/// none before a night first found some due.
pub async fn deleting_from(factory: &Journal) -> Result<Option<i64>> {
    Ok(factory.kv_get(BEGINS.0, BEGINS.1).await?.and_then(|from| from["from"].as_i64()))
}

/// Says that the factory deletes runs from `from`, where nothing said so
/// yet: true where this said it, false where it was said already.
pub async fn begin_deleting(factory: &Journal, from: i64) -> Result<bool> {
    let (began, _) = factory
        .write(move |writing| {
            if writing.kept(BEGINS.0, BEGINS.1)?.is_some() {
                return Ok(false);
            }
            writing.keep(BEGINS.0, BEGINS.1, &serde_json::json!({ "from": from }))?;
            Ok(true)
        })
        .await?;
    Ok(began)
}

/// A night's runs of a project in the Trash: its batches as one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Night {
    /// The project, the empty text for nobody's.
    pub project: String,
    pub night: String,
    pub batches: usize,
    pub runs: u64,
    /// When the first and the last of them ended.
    pub first: i64,
    pub last: i64,
    /// When they were deleted.
    pub at: i64,
}

impl Night {
    /// What the Trash knows it by: `runs:<project's folder>:<night>`.
    pub fn id(&self) -> String {
        format!("runs:{}:{}", super::folder_of(&self.project), self.night)
    }

    /// The project's folder and the night an id of the Trash names, where it is one of these.
    pub fn named(id: &str) -> Option<(String, String)> {
        let rest = id.strip_prefix("runs:")?;
        // A night has no colon in it; a project's folder has none either.
        let at = rest.rfind(':')?;
        Some((as_said(&rest[..at]).to_string(), rest[at + 1..].to_string()))
    }
}

/// Every night's runs in the Trash that `journal` keeps.
pub async fn nights(journal: &Journal) -> Result<Vec<Night>> {
    journal
        .db()
        .call(|connection| {
            if !connection.table_exists(None, "runs_deleted")? {
                return Ok(Vec::new());
            }
            connection
                .prepare(
                    "SELECT project, night, count(*), sum(runs), min(first), max(last), max(at) FROM runs_deleted
                     GROUP BY project, night ORDER BY max(at) DESC, project, night",
                )?
                .query_map([], |row| {
                    Ok(Night {
                        project: row.get(0)?,
                        night: row.get(1)?,
                        batches: row.get::<_, i64>(2)? as usize,
                        runs: row.get::<_, i64>(3)? as u64,
                        first: row.get(4)?,
                        last: row.get(5)?,
                        at: row.get(6)?,
                    })
                })?
                .collect()
        })
        .await
}

/// How many packed runs of each project ended before `cut`: those a night
/// would delete were nothing held, with about how many bytes they keep.
pub async fn due(journal: &Journal, cut: i64) -> Result<Vec<(String, u64, u64)>> {
    journal
        .db()
        .call(move |connection| {
            if !connection.table_exists(None, "runs_gone")? {
                return Ok(Vec::new());
            }
            let rows: Vec<(String, String, i64)> = connection
                .prepare(&format!(
                    "SELECT {}, archived, count(*) FROM runs kept
                     WHERE finished < ?1 AND archived IS NOT NULL GROUP BY 1, 2",
                    project_of_run()
                ))?
                .query_map([cut], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
                .collect::<rusqlite::Result<_>>()?;
            let mut due: Vec<(String, u64, u64)> = Vec::new();
            for (project, member, runs) in rows {
                let length = Place::read(&member).map_or(0, |place| place.length);
                match due.iter_mut().find(|(one, ..)| *one == project) {
                    Some((_, count, bytes)) => (*count, *bytes) = (*count + runs as u64, *bytes + length),
                    None => due.push((project, runs as u64, length)),
                }
            }
            Ok(due)
        })
        .await
}

impl Archive {
    /// The folder of a project's deletions files.
    pub fn deletions(&self, project: &str) -> Option<PathBuf> {
        Some(self.folder(project)?.join(DELETIONS))
    }

    /// Removes the deletions files of a project that no batch names: a
    /// batch whose write never came, whose runs are still rows in their
    /// parts, or a file written again since. Under the project's lock.
    pub(crate) async fn sweep_deleted(&self, journal: &Journal, project: &str) -> Result<usize> {
        let Some(folder) = self.deletions(project) else { return Ok(0) };
        if !folder.is_dir() {
            return Ok(0);
        }
        let said = as_said(project).to_string();
        let named: HashSet<String> = journal
            .db()
            .call(move |connection| {
                connection
                    .prepare("SELECT file FROM runs_deleted WHERE project = ?1")?
                    .query_map([said], |row| row.get::<_, String>(0))?
                    .map(|stem| stem.map(|stem| format!("{stem}.gz")))
                    .collect()
            })
            .await?;
        let mut swept = 0;
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.ends_with(".gz") && !named.contains(&name) && std::fs::remove_file(entry.path()).is_ok() {
                swept += 1;
            }
        }
        Ok(swept)
    }

    /// Takes away the logs of the runs of every batch of a project whose
    /// logs a stop left in the logs' folder, and says them gone. Under the
    /// project's lock. Gives back how many files went.
    pub(crate) async fn forget_owed(&self, journal: &Journal, logs: &Logs, project: &str) -> Result<usize> {
        let said = as_said(project).to_string();
        let owed: Vec<(String, i64, HashSet<String>)> = journal
            .db()
            .call(move |connection| {
                let batches: Vec<(String, i64)> = connection
                    .prepare("SELECT night, batch FROM runs_deleted WHERE project = ?1 AND forgotten = 0")?
                    .query_map([&said], |row| Ok((row.get(0)?, row.get(1)?)))?
                    .collect::<rusqlite::Result<_>>()?;
                let mut owed = Vec::new();
                for (night, batch) in batches {
                    let runs = gone_of(connection, (&said, &night, batch))?;
                    owed.push((night, batch, runs.into_iter().map(|(run, _)| run).collect()));
                }
                Ok(owed)
            })
            .await?;
        let mut gone = 0;
        for (night, batch, runs) in owed {
            gone += logs.forget_runs(&runs);
            forgotten(journal, project, &night, batch).await?;
        }
        Ok(gone)
    }
}

/// Says the logs of a batch's runs are gone from the logs' folder.
pub(crate) async fn forgotten(journal: &Journal, project: &str, night: &str, batch: i64) -> Result<()> {
    let (said, night) = (as_said(project).to_string(), night.to_string());
    journal
        .write(move |writing| {
            writing.transaction().execute(
                "UPDATE runs_deleted SET forgotten = 1 WHERE project = ?1 AND night = ?2 AND batch = ?3",
                params![said, night, batch],
            )?;
            Ok(())
        })
        .await?;
    Ok(())
}

/// The runs of a batch, each with where its line is.
pub(crate) fn gone_of(
    connection: &Connection,
    (project, night, batch): (&str, &str, i64),
) -> rusqlite::Result<Vec<(String, String)>> {
    connection
        .prepare_cached(
            "SELECT run, place FROM runs_gone WHERE project = ?1 AND night = ?2 AND batch = ?3 ORDER BY place",
        )?
        .query_map(params![project, night, batch], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect()
}

/// A run's row whole, each column as it is: what its line in a deletions
/// file keeps of it, to be written back as it was.
pub(crate) fn row_of(connection: &Connection, run: &str) -> rusqlite::Result<Option<Map<String, Value>>> {
    let mut asked = connection.prepare_cached("SELECT * FROM runs WHERE id = ?1")?;
    let names: Vec<String> = asked.column_names().map(str::to_string).collect();
    let mut rows = asked.query([run])?;
    let Some(row) = rows.next()? else { return Ok(None) };
    let mut kept = Map::new();
    for (at, name) in names.iter().enumerate() {
        kept.insert(name.clone(), super::pack::column(row.get_ref(at)?));
    }
    Ok(Some(kept))
}

/// The stem of a batch's deletions file: `<night>.<batch>.<n>`.
pub(crate) fn stem_of(night: &str, batch: i64, n: u64) -> String {
    format!("{night}.{batch}.{n}")
}
