//! A packed run read back: its row on the journal's thread, then the one
//! member its row names, read and inflated on a blocking thread, never the
//! journal's. Several asked for together, for who may read them
//! ([`Store::acted_in_packed`]), are read a member at a time.
//!
//! A part written again meanwhile has its old file removed once the rows
//! name the new one, so a reader that finds the file gone reads the row
//! again, and goes on so while what it names changes, a few times at most:
//! a row that names the same file twice running, and the file is not
//! there, is a member that cannot be read. That, or a broken one, gives
//! the row back with no steps and says why, never an error, so that
//! whatever reads a run goes on without them.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use journal::optional;
use kernel::{Error, Result, Source};
use serde_json::{Value, json};

use super::{Archive, Place, TRIES, UNREAD, member, project_of_run};
use crate::handed::{Places, places};
use crate::read::json;
use crate::store::{RUN_COLUMNS, RunInfo, StepInfo, StepStatus, Store, read_run};

/// The line of `run` in the member at `place` of the part in `folder`:
/// none where the member holds no line of it.
pub fn read_member(folder: &Path, place: &Place, run: &str) -> std::io::Result<Option<Value>> {
    let lines = member::member(&folder.join(place.file()), place.offset, place.length)?;
    for line in lines.lines() {
        let Ok(value) = serde_json::from_str::<Value>(line) else { continue };
        if value["run"] == run {
            return Ok(Some(value));
        }
    }
    Ok(None)
}

impl Store {
    /// A run's row without its steps, wherever its steps are: for whatever
    /// reads nothing else of it.
    pub async fn run_row(&self, id: &str) -> Result<Option<RunInfo>> {
        Ok(self.row_and_project(id).await?.map(|(run, _)| run))
    }

    /// A run's row, and the project its archive is of.
    pub(crate) async fn row_and_project(&self, id: &str) -> Result<Option<(RunInfo, String)>> {
        let id = id.to_string();
        self.db
            .call(move |connection| {
                optional(connection.query_row(
                    &format!("SELECT {RUN_COLUMNS}, {} FROM runs kept WHERE id = ?1", project_of_run()),
                    [&id],
                    |row| Ok((read_run(row)?, row.get::<_, String>(11)?)),
                ))
            })
            .await
    }

    /// A packed run with its steps and its event's data, read from the
    /// member its row names; `run` is its row as it was read. Nothing where
    /// it has been deleted since: its row alone, handed on, would say that it
    /// did nothing, and nothing of whose the event was that set it off.
    pub(crate) async fn unpacked(&self, mut run: RunInfo, project: String) -> Result<Option<RunInfo>> {
        let archive = Archive::of(&self.journal);
        let mut missing: Option<String> = None;
        for _ in 0..TRIES {
            let Some(archived) = run.archived.clone() else { return Ok(Some(run)) };
            let (Some(place), Some(folder)) = (Place::read(&archived.place), archive.folder(&project)) else {
                let why = "the archive it names is not one this factory keeps";
                return Ok(Some(self.unread(run, &project, why).await));
            };
            archive.held_at("read.member").await;
            let (asked, id) = (place.clone(), run.id.clone());
            let read = tokio::task::spawn_blocking(move || read_member(&folder, &asked, &id))
                .await
                .map_err(|err| Error::internal(format!("reading a packed run crashed: {err}")))?;
            match read {
                Ok(Some(line)) => {
                    whole(&mut run, line);
                    return Ok(Some(run));
                }
                Ok(None) => {
                    return Ok(Some(self.unread(run, &project, "its part holds no line of it").await));
                }
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                    if missing.as_deref() == Some(archived.place.as_str()) {
                        return Ok(Some(self.unread(run, &project, "its part is not in the archive").await));
                    }
                    missing = Some(archived.place);
                    // Written again meanwhile: what the row names now, where there still is one.
                    match self.row_and_project(&run.id).await? {
                        Some((again, _)) => run = again,
                        None => return Ok(None),
                    }
                }
                Err(err) => {
                    let why = format!("its part could not be read: {err}");
                    return Ok(Some(self.unread(run, &project, &why).await));
                }
            }
        }
        self.journal.measure("runs.read_busy", &[], 1.0, false);
        Err(Error::unavailable(format!(
            "the steps of run `{}` were being written again each time they were read; ask again",
            run.id
        )))
    }

    /// Where the steps of each packed run of `runs` acted, by run, with the
    /// event that set it off (`crate::handed::places`): a member that holds
    /// several of them is read and inflated once, and let go of before the
    /// next. Only what is found as its row names it now is here. Whatever is
    /// not (no longer there, not packed, written again meanwhile, or in a
    /// part that does not read) is for the caller to read alone
    /// ([`Store::run`]), which looks again and says why.
    pub async fn acted_in_packed(&self, runs: Vec<String>) -> Result<HashMap<String, Places>> {
        let mut found = HashMap::new();
        if runs.is_empty() {
            return Ok(found);
        }
        // As `RUN_COLUMNS`, but for what each run gave and why it failed, which says nothing of where it acted.
        let sql = format!(
            "SELECT id, instance, flow, revision, status, event, 'null', NULL, started, finished, archived, {} \
             FROM runs kept WHERE archived IS NOT NULL AND id IN ({})",
            project_of_run(),
            vec!["?"; runs.len()].join(", ")
        );
        let rows: Vec<(RunInfo, String)> = self
            .db
            .call(move |connection| {
                let mut asked = connection.prepare(&sql)?;
                let read = asked.query_map(rusqlite::params_from_iter(runs.iter()), |row| {
                    Ok((read_run(row)?, row.get::<_, String>(11)?))
                })?;
                read.collect()
            })
            .await?;
        // By the member that holds them.
        let mut members: BTreeMap<(String, String), HashMap<String, RunInfo>> = BTreeMap::new();
        for (run, project) in rows {
            let Some(archived) = &run.archived else { continue };
            let member = (project, archived.place.clone());
            members.entry(member).or_default().insert(run.id.clone(), run);
        }
        let archive = Archive::of(&self.journal);
        for ((project, place), mut held) in members {
            let (Some(place), Some(folder)) = (Place::read(&place), archive.folder(&project)) else {
                continue;
            };
            archive.held_at("read.member").await;
            let read = tokio::task::spawn_blocking(move || -> std::io::Result<Vec<(String, Places)>> {
                let lines = member::member(&folder.join(place.file()), place.offset, place.length)?;
                let mut acted = Vec::with_capacity(held.len());
                for line in lines.lines() {
                    let Ok(value) = serde_json::from_str::<Value>(line) else { continue };
                    let Some(mut run) = value["run"].as_str().and_then(|run| held.remove(run)) else {
                        continue;
                    };
                    whole(&mut run, value);
                    acted.push((run.id.clone(), places(&run)));
                    if held.is_empty() {
                        break;
                    }
                }
                Ok(acted)
            });
            let read =
                read.await.map_err(|err| Error::internal(format!("reading packed runs crashed: {err}")))?;
            found.extend(read.unwrap_or_default());
        }
        Ok(found)
    }

    /// The row of a run whose steps cannot be read, saying so: said once a
    /// day at most for its part.
    async fn unread(&self, mut run: RunInfo, project: &str, why: &str) -> RunInfo {
        let Some(archived) = run.archived.as_mut() else { return run };
        let reason = format!("its steps were packed into the archive on {}, and {why}", archived.day);
        archived.unread = Some(reason.clone());
        let part = Place::read(&archived.place).map(|place| place.file()).unwrap_or_default();
        let archive = Archive::of(&self.journal);
        if archive.says_unread(&part, &kernel::flags::day_of(self.journal.now_ms())) {
            let data = json!({
                "project": super::folder_of(project), "part": part, "run": run.id, "reason": reason,
            });
            let _ = self.journal.emit(UNREAD, Source::actor("system"), data).await;
        }
        run
    }
}

/// Gives a run what its line kept: its event's data and its steps.
fn whole(run: &mut RunInfo, line: Value) {
    if let Value::Object(event) = &mut run.event {
        event.insert("data".into(), line["data"].clone());
    }
    run.steps = line["steps"].as_array().into_iter().flatten().map(step).collect();
}

/// A step as its line kept it, read as its row is (`crate::read::read_step`).
fn step(kept: &Value) -> StepInfo {
    let text = |name: &str| kept[name].as_str().map(str::to_string);
    let number = |name: &str| kept[name].as_i64();
    StepInfo {
        run: text("run").unwrap_or_default(),
        step: text("step").unwrap_or_default(),
        status: StepStatus::parse(&text("status").unwrap_or_default()),
        attempt: number("attempt").unwrap_or_default() as u32,
        tolerated: number("tolerated").unwrap_or_default() != 0,
        output: json(text("output").unwrap_or_else(|| "null".into())),
        error: text("error"),
        saved: json(text("saved").unwrap_or_else(|| "null".into())),
        started: number("started").unwrap_or_default(),
        finished: number("finished"),
        decided: text("decided").and_then(|kept| serde_json::from_str(&kept).ok()),
    }
}
