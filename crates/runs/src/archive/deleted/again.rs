//! A deletions file written again: what a removal's clearing does to the
//! lines of runs deleted that hold a comment's words.
//!
//! As a part is written again (`super::super::rewrite`): the whole file
//! read, the lines changed, written to the next name, and named in one
//! write that waits for the disk and renames only if every run of the
//! batch still says the place that was read; it gives each its new place
//! and the batch its new file, so that the sweep, which goes by the
//! batch's file, keeps the new one. The old file is removed after. Whoever
//! asks holds the project's lock.

use journal::Journal;
use kernel::{Error, Result};
use rusqlite::{Connection, params};

use super::super::member::{Writer, whole};
use super::super::rewrite::Line;
use super::super::{Archive, Place, TRIES, as_said, durable_new};
use super::gone_of;

impl Archive {
    /// Writes again the deletions file of the batch that keeps the deleted
    /// run `run` of `project`, each of its lines handed to `change`, which
    /// says whether it changed it; and in the write that names it, does
    /// `also` for each run whose line changed. Nothing where the run is not
    /// deleted. The caller holds the lock.
    pub async fn rewrite_deleted<C, A>(
        &self,
        journal: &Journal,
        project: &str,
        run: &str,
        change: C,
        also: A,
    ) -> Result<bool>
    where
        C: Fn(&mut Line) -> bool + Send + Sync + Clone + 'static,
        A: Fn(&Connection, &str) -> rusqlite::Result<()> + Send + Sync + Clone + 'static,
    {
        let Some(folder) = self.deletions(project) else { return Ok(false) };
        let said = as_said(project).to_string();
        for _ in 0..TRIES {
            let (asked, one) = (said.clone(), run.to_string());
            let batch = journal
                .db()
                .call(move |connection| {
                    let found: Option<(String, i64, String)> = journal::optional(connection.query_row(
                        "SELECT gone.night, gone.batch, deleted.file FROM runs_gone gone
                         JOIN runs_deleted deleted ON deleted.project = gone.project AND deleted.night = gone.night
                                                  AND deleted.batch = gone.batch
                         WHERE gone.run = ?1 AND gone.project = ?2",
                        params![one, asked],
                        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                    ))?;
                    let Some((night, batch, file)) = found else { return Ok(None) };
                    let runs = gone_of(connection, (&asked, &night, batch))?;
                    Ok(Some((night, batch, file, runs)))
                })
                .await?;
            let Some((night, batch, stem, runs)) = batch else { return Ok(false) };
            let (at, from, read, change_now) = (folder.clone(), stem.clone(), runs.clone(), change.clone());
            let written = tokio::task::spawn_blocking(move || again(&at, &from, &read, change_now))
                .await
                .map_err(|err| Error::internal(format!("writing a deletions file again crashed: {err}")))?
                .map_err(|err| Error::from(err).context(folder.display()))?;
            let (new_stem, placed, changed) = written;
            let new = folder.join(format!("{new_stem}.gz"));
            let (also, said_now, file) = (also.clone(), said.clone(), new_stem.clone());
            let named = journal.write_to_the_disk(move |writing| {
                let transaction = writing.transaction();
                for (id, place) in &runs {
                    let now: Option<String> = journal::optional(transaction.query_row(
                        "SELECT place FROM runs_gone WHERE run = ?1",
                        [id],
                        |row| row.get(0),
                    ))?;
                    if now.as_deref() != Some(place.as_str()) {
                        return Ok(false);
                    }
                }
                for (id, place) in &placed {
                    transaction
                        .execute("UPDATE runs_gone SET place = ?2 WHERE run = ?1", params![id, place])?;
                }
                transaction.execute(
                    "UPDATE runs_deleted SET file = ?4 WHERE project = ?1 AND night = ?2 AND batch = ?3",
                    params![said_now, night, batch, file],
                )?;
                for id in &changed {
                    also(transaction, id)?;
                }
                Ok(true)
            });
            match named.await {
                Ok((true, _)) => {
                    let _ = std::fs::remove_file(folder.join(format!("{stem}.gz")));
                    return Ok(true);
                }
                Ok((false, _)) => {
                    let _ = std::fs::remove_file(&new);
                }
                Err(err) => {
                    let _ = std::fs::remove_file(&new);
                    return Err(err);
                }
            }
        }
        Err(Error::unavailable(format!(
            "the deletions file of run `{run}` changed each time it was written again; it is done again by the next look"
        )))
    }
}

type Again = (String, Vec<(String, String)>, Vec<String>);

/// Reads the deletions file `stem` whole, hands each line of `runs` to
/// `change`, and writes them to the first name after it that no file has.
fn again<C>(
    folder: &std::path::Path,
    stem: &str,
    runs: &[(String, String)],
    change: C,
) -> std::io::Result<Again>
where
    C: Fn(&mut Line) -> bool,
{
    let text = whole(&folder.join(format!("{stem}.gz")))?;
    let mut writer = Writer::default();
    let mut changed = Vec::new();
    for line in text.lines() {
        let value: serde_json::Value = serde_json::from_str(line).map_err(std::io::Error::other)?;
        let run = value["run"].as_str().unwrap_or_default().to_string();
        if !runs.iter().any(|(one, _)| *one == run) {
            continue;
        }
        let mut line = Line { run, value };
        if change(&mut line) {
            changed.push(line.run.clone());
        }
        writer.add(&line.run, &line.value.to_string())?;
    }
    let (bytes, placed) = writer.finish()?;
    if placed.len() != runs.len() {
        return Err(std::io::Error::other(format!(
            "the deletions file {stem} holds no line of a run its rows name"
        )));
    }
    let mut new_stem = Place::next(stem);
    while !durable_new(&folder.join(format!("{new_stem}.gz")), &bytes)? {
        new_stem = Place::next(&new_stem);
    }
    let places = placed
        .into_iter()
        .map(|(run, offset, length)| (run, Place { stem: new_stem.clone(), offset, length }.said()))
        .collect();
    Ok((new_stem, places, changed))
}
