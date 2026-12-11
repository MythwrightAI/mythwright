//! A night's runs given back from the Trash, or let go for good.
//!
//! Given back, each run's line goes into a new part of its project (a part
//! of the day it was packed by, as packing writes one), and in one write,
//! waiting for the disk and checked, its row comes back naming it, its
//! `runs_gone` row goes, and so does the night's batch, where all of its
//! runs came back; where only some did (those the spans said now would not
//! delete again the next night), its deletions file is written again
//! without them and the batch names that. Their logs are written back
//! before that write, the batch first said to owe them (`forgotten` 0),
//! so that a stop between has the next night take them again. The old
//! deletions files are removed after. So a removal of a comment's words
//! finds every run given back in its part, and no line of one is left
//! in a file a row names.
//!
//! Let go, one write waiting for the disk takes the night's batches, its
//! runs' `runs_gone` and `run_named` rows; the files go after, and one a
//! stop left is swept.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use journal::{Journal, Logs};
use kernel::{Error, Result, Source};
use rusqlite::params;
use serde_json::{Map, Value, json};

use super::super::member::{Writer, whole};
use super::super::pack::next_part;
use super::super::{Archive, Place, as_said, durable_new, folder_of};
use super::{DELETIONS, ERASED, GIVEN_BACK, gone_of, stem_of};

/// What giving a night's runs back came to.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct GivenBack {
    /// The runs given back, and those left in the Trash since the spans said now would delete them again.
    pub runs: Vec<String>,
    pub left: usize,
}

/// A batch of the night as it was read: its number, the stem its row names, and its runs with their places.
type Batch = (i64, String, Vec<(String, String)>);

impl Archive {
    /// Gives back the runs of `project` deleted on `night` that ended at
    /// or after `cut` (all of them with none): those before it would be
    /// deleted again the next night. Refused, saying so, where none would
    /// come back. Under the project's lock.
    pub async fn give_back(
        &self,
        (journal, logs): (&Journal, &Logs),
        (project, night): (&str, &str),
        cut: Option<i64>,
    ) -> Result<GivenBack> {
        let Some(folder) = self.folder(project) else {
            return Err(Error::invalid("a factory kept in memory keeps no archive"));
        };
        let _held = self.lock(project).await;
        let batches = read_night(journal, project, night).await?;
        if batches.is_empty() {
            return Err(Error::not_found(format!(
                "there are no runs of {} deleted on {night}",
                folder_of(project)
            )));
        }
        let (at, read, asked) = (folder.clone(), batches.clone(), night.to_string());
        let written = tokio::task::spawn_blocking(move || back_written(&at, &asked, &read, cut))
            .await
            .map_err(|err| Error::internal(format!("giving runs back crashed: {err}")))?
            .map_err(|err| Error::from(err).context(folder.display()))?;
        if written.back.is_empty() {
            remove_all(&written.files);
            return Err(Error::invalid(format!(
                "every run of {} deleted on {night} ended before the days it keeps runs now, and would be deleted \
                 again the next night: say a longer span first (`logs --runs-deleted`, or the project's \
                 `/runs-deleted`), or `never`",
                folder_of(project)
            )));
        }
        // Their logs are put back first, the batches owing them until the write.
        let (said, owing, night_now) = (
            as_said(project).to_string(),
            batches.iter().map(|(batch, ..)| *batch).collect::<Vec<_>>(),
            night.to_string(),
        );
        journal
            .write(move |writing| {
                for batch in &owing {
                    writing.transaction().execute(
                        "UPDATE runs_deleted SET forgotten = 0 WHERE project = ?1 AND night = ?2 AND batch = ?3",
                        params![said, night_now, batch],
                    )?;
                }
                Ok(())
            })
            .await?;
        for (name, text) in &written.logs {
            logs.put_back(name, text).map_err(|err| Error::from(err).context(name))?;
        }
        let back: Vec<String> = written.back.iter().map(|(run, ..)| run.clone()).collect();
        let data = json!({
            "project": folder_of(project), "night": night, "runs": back.len(), "left": written.left.len(),
        });
        let (said, night_now, plan) = (as_said(project).to_string(), night.to_string(), written.clone());
        let named = journal.write_to_the_disk(move |writing| {
            let transaction = writing.transaction();
            for (_, _, runs) in &batches {
                for (run, place) in runs {
                    let now: Option<String> = journal::optional(transaction.query_row(
                        "SELECT place FROM runs_gone WHERE run = ?1",
                        [run],
                        |row| row.get(0),
                    ))?;
                    if now.as_deref() != Some(place.as_str()) {
                        return Ok(false);
                    }
                }
            }
            for (run, row, place) in &plan.back {
                let there: bool =
                    transaction.query_row("SELECT EXISTS (SELECT 1 FROM runs WHERE id = ?1)", [run], |one| one.get(0))?;
                if there {
                    return Ok(false);
                }
                insert_row(transaction, row, place, &said)?;
                transaction.execute("DELETE FROM runs_gone WHERE run = ?1", [run])?;
            }
            for (batch, left) in &plan.batches {
                match left {
                    None => {
                        transaction.execute(
                            "DELETE FROM runs_deleted WHERE project = ?1 AND night = ?2 AND batch = ?3",
                            params![said, night_now, batch],
                        )?;
                    }
                    Some((stem, places)) => {
                        for (run, place) in places {
                            transaction.execute("UPDATE runs_gone SET place = ?2 WHERE run = ?1", params![run, place])?;
                        }
                        transaction.execute(
                            "UPDATE runs_deleted SET file = ?4, forgotten = 1,
                                runs = (SELECT count(*) FROM runs_gone WHERE project = ?1 AND night = ?2 AND batch = ?3),
                                first = (SELECT min(finished) FROM runs_gone WHERE project = ?1 AND night = ?2 AND batch = ?3),
                                last = (SELECT max(finished) FROM runs_gone WHERE project = ?1 AND night = ?2 AND batch = ?3)
                             WHERE project = ?1 AND night = ?2 AND batch = ?3",
                            params![said, night_now, batch, stem],
                        )?;
                    }
                }
            }
            writing.say(GIVEN_BACK, Source::actor("system"), data)?;
            Ok(true)
        });
        match named.await {
            Ok((true, _)) => {}
            Ok((false, _)) => {
                remove_all(&written.files);
                return Err(Error::unavailable("the runs changed as they were given back; ask again"));
            }
            Err(err) => {
                remove_all(&written.files);
                return Err(err);
            }
        }
        remove_all(&written.old);
        Ok(GivenBack { runs: back, left: written.left.len() })
    }

    /// Lets go for good of the runs of `project` deleted on `night`: what
    /// the Trash's emptying and its deleting for good do. Under the lock.
    pub async fn erase(&self, journal: &Journal, (project, night): (&str, &str)) -> Result<usize> {
        let Some(folder) = self.deletions(project) else { return Ok(0) };
        let _held = self.lock(project).await;
        let batches = read_night(journal, project, night).await?;
        let runs: usize = batches.iter().map(|(_, _, runs)| runs.len()).sum();
        let (said, night_now) = (as_said(project).to_string(), night.to_string());
        let data = json!({ "project": folder_of(project), "night": night, "runs": runs });
        journal
            .write_to_the_disk(move |writing| {
                let transaction = writing.transaction();
                let night = params![said, night_now];
                transaction.execute(
                    "DELETE FROM run_named WHERE run IN (SELECT run FROM runs_gone WHERE project = ?1 AND night = ?2)",
                    night,
                )?;
                transaction.execute("DELETE FROM runs_gone WHERE project = ?1 AND night = ?2", night)?;
                transaction.execute("DELETE FROM runs_deleted WHERE project = ?1 AND night = ?2", night)?;
                writing.say(ERASED, Source::actor("system"), data)?;
                Ok(())
            })
            .await?;
        for (_, stem, _) in &batches {
            let _ = std::fs::remove_file(folder.join(format!("{stem}.gz")));
        }
        Ok(runs)
    }
}

/// Every batch of a project's night, with its runs.
async fn read_night(journal: &Journal, project: &str, night: &str) -> Result<Vec<Batch>> {
    let (said, night) = (as_said(project).to_string(), night.to_string());
    journal
        .db()
        .call(move |connection| {
            let rows: Vec<(i64, String)> = connection
                .prepare(
                    "SELECT batch, file FROM runs_deleted WHERE project = ?1 AND night = ?2 ORDER BY batch",
                )?
                .query_map(params![said, night], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<rusqlite::Result<_>>()?;
            let mut batches = Vec::new();
            for (batch, stem) in rows {
                batches.push((batch, stem, gone_of(connection, (&said, &night, batch))?));
            }
            Ok(batches)
        })
        .await
}

/// Writes back a run's row as it was kept, naming `place`: of its project
/// as it was told, where a program from before wrote none.
fn insert_row(
    connection: &rusqlite::Connection,
    row: &Map<String, Value>,
    place: &str,
    project: &str,
) -> rusqlite::Result<()> {
    let columns: Vec<String> = connection
        .prepare_cached("SELECT name FROM pragma_table_info('runs')")?
        .query_map([], |one| one.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let mut names = Vec::new();
    let mut values: Vec<rusqlite::types::Value> = Vec::new();
    for column in &columns {
        let value = match (column.as_str(), row.get(column)) {
            ("archived", _) => rusqlite::types::Value::Text(place.to_string()),
            ("project", None | Some(Value::Null)) => rusqlite::types::Value::Text(project.to_string()),
            (_, None) => continue,
            (_, Some(Value::Null)) => rusqlite::types::Value::Null,
            (_, Some(Value::Number(number))) if number.is_i64() => {
                rusqlite::types::Value::Integer(number.as_i64().unwrap_or_default())
            }
            (_, Some(Value::Number(number))) => {
                rusqlite::types::Value::Real(number.as_f64().unwrap_or_default())
            }
            (_, Some(Value::String(text))) => rusqlite::types::Value::Text(text.clone()),
            (_, Some(other)) => rusqlite::types::Value::Text(other.to_string()),
        };
        names.push(column.clone());
        values.push(value);
    }
    let marks: Vec<String> = (1..=names.len()).map(|at| format!("?{at}")).collect();
    connection.execute(
        &format!("INSERT INTO runs ({}) VALUES ({})", names.join(", "), marks.join(", ")),
        rusqlite::params_from_iter(values),
    )?;
    Ok(())
}

/// A batch's deletions file written again with the runs left, and where each of them is now.
type Stays = (String, Vec<(String, String)>);

/// What giving back writes, before the write that names it.
#[derive(Clone, Default)]
struct Back {
    /// Each run given back: its row as it was, and its place in a new part.
    back: Vec<(String, Map<String, Value>, String)>,
    left: Vec<String>,
    /// Each batch: none where every run came back, else its rewritten file and the places of the runs left.
    batches: Vec<(i64, Option<Stays>)>,
    logs: Vec<(String, String)>,
    /// The files written, and those to remove once the write is on the disk.
    files: Vec<PathBuf>,
    old: Vec<PathBuf>,
}

fn back_written(folder: &Path, night: &str, batches: &[Batch], cut: Option<i64>) -> std::io::Result<Back> {
    let mut done = Back::default();
    let mut by_day: BTreeMap<String, Vec<(String, Value)>> = BTreeMap::new();
    let deletions = folder.join(DELETIONS);
    for (batch, stem, runs) in batches {
        let ours: HashSet<&str> = runs.iter().map(|(run, _)| run.as_str()).collect();
        let text = whole(&deletions.join(format!("{stem}.gz")))?;
        let mut left = Writer::default();
        for line in text.lines() {
            let value: Value = serde_json::from_str(line).map_err(std::io::Error::other)?;
            let run = value["run"].as_str().unwrap_or_default().to_string();
            if !ours.contains(run.as_str()) {
                continue;
            }
            let finished = value["row"]["finished"].as_i64().unwrap_or_default();
            if cut.is_some_and(|cut| finished < cut) {
                left.add(&run, line)?;
                done.left.push(run);
                continue;
            }
            let day = value["row"]["archived"]
                .as_str()
                .and_then(Place::read)
                .map_or_else(|| night.to_string(), |place| place.day().to_string());
            by_day.entry(day).or_default().push((run, value));
        }
        let (bytes, placed) = left.finish()?;
        let stays = if placed.is_empty() {
            None
        } else {
            let mut new_stem = Place::next(stem);
            while !durable_new(&deletions.join(format!("{new_stem}.gz")), &bytes)? {
                new_stem = Place::next(&new_stem);
            }
            done.files.push(deletions.join(format!("{new_stem}.gz")));
            let places = placed
                .into_iter()
                .map(|(run, offset, length)| (run, Place { stem: new_stem.clone(), offset, length }.said()))
                .collect();
            Some((new_stem, places))
        };
        done.batches.push((*batch, stays));
        done.old.push(deletions.join(format!("{stem}.gz")));
    }
    for (day, lines) in by_day {
        let mut part = Writer::default();
        for (run, value) in &lines {
            let line = json!({ "run": run, "data": value["data"], "steps": value["steps"] });
            part.add(run, &line.to_string())?;
        }
        let (bytes, placed) = part.finish()?;
        let mut stem = stem_of(&day, next_part(folder, &day) as i64, 0);
        while !durable_new(&folder.join(format!("{stem}.gz")), &bytes)? {
            stem = Place::next(&stem);
        }
        done.files.push(folder.join(format!("{stem}.gz")));
        for ((run, value), (_, offset, length)) in lines.into_iter().zip(placed) {
            let place = Place { stem: stem.clone(), offset, length }.said();
            for (name, text) in value["logs"].as_object().into_iter().flatten() {
                done.logs.push((name.clone(), text.as_str().unwrap_or_default().to_string()));
            }
            done.back.push((run, value["row"].as_object().cloned().unwrap_or_default(), place));
        }
    }
    Ok(done)
}

fn remove_all(files: &[PathBuf]) {
    for file in files {
        let _ = std::fs::remove_file(file);
    }
}
