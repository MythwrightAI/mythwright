//! A part written again: what a removal's clearing does to the runs of a
//! part that hold a comment's words.
//!
//! The whole part is read, its lines changed, and written to the next
//! name (`<day>.<part>.<n+1>`), made durable, and named in one write that
//! waits for the disk: it renames only if every row of the part still
//! names the member that was read, and gives every run of the part its
//! new place, since every member after a changed one moves. A part is
//! never changed once it is named, so a reader with the old place reads
//! the old file until it is removed, after that write. Where the rows
//! changed meanwhile nothing is named, the new file is removed, and it is
//! done again, a few times at most. Whoever asks holds the project's lock.

use std::time::Instant;

use journal::Journal;
use kernel::{Error, Result};
use rusqlite::{Connection, params};
use serde_json::Value;

use super::member::{Writer, whole};
use super::{Archive, Halt, Place, TRIES, as_said, durable, project_of_run};

/// A line of a part, in hand to be changed.
pub struct Line {
    pub run: String,
    pub value: Value,
}

/// What writing a part again came to.
#[derive(Clone, Debug, Default)]
pub struct Rewritten {
    /// The part's new name, without `.gz`.
    pub stem: String,
    /// The runs of the part, and those whose lines were changed.
    pub runs: usize,
    pub changed: Vec<String>,
    /// How long the write that named it took, in milliseconds.
    pub write_ms: f64,
}

impl Archive {
    /// Writes the part `stem` of `project`'s archive again, each line
    /// handed to `change`, which says whether it changed it; and in the
    /// write that names it, does `also` for each run whose line changed.
    /// Nothing where no row names the part. The caller holds the lock.
    pub async fn rewrite<C, A>(
        &self,
        journal: &Journal,
        project: &str,
        stem: &str,
        change: C,
        also: A,
    ) -> Result<Option<Rewritten>>
    where
        C: Fn(&mut Line) -> bool + Send + Sync + Clone + 'static,
        A: Fn(&Connection, &str) -> rusqlite::Result<()> + Send + Sync + Clone + 'static,
    {
        let Some(folder) = self.folder(project) else { return Ok(None) };
        for _ in 0..TRIES {
            let rows = self.rows_of(journal, project, stem).await?;
            if rows.is_empty() {
                return Ok(None);
            }
            let old = folder.join(format!("{stem}.gz"));
            let new_stem = Place::next(stem);
            let new = folder.join(format!("{new_stem}.gz"));
            let (read, ids, change_now) =
                (old.clone(), rows.iter().map(|(id, _)| id.clone()).collect(), change.clone());
            let written = tokio::task::spawn_blocking(move || written_again(&read, &new, ids, change_now))
                .await
                .map_err(|err| Error::internal(format!("writing a part again crashed: {err}")))?;
            let (placed, changed) = written.map_err(|err| Error::from(err).context(old.display()))?;
            let new = folder.join(format!("{new_stem}.gz"));
            let halt = self.halt();
            if halt == Some(Halt::BeforeNaming) {
                return Err(Error::unavailable(
                    "the rewrite was stopped before the write that names its part",
                ));
            }
            let (also, renamed, cleared) = (also.clone(), rows.clone(), changed.clone());
            let new_places: Vec<(String, String)> = placed
                .into_iter()
                .map(|(run, offset, length)| (run, Place { stem: new_stem.clone(), offset, length }.said()))
                .collect();
            let writing = Instant::now();
            let named = journal.write_to_the_disk(move |writing| {
                let transaction = writing.transaction();
                for (id, place) in &renamed {
                    let now: Option<String> = journal::optional(transaction.query_row(
                        "SELECT archived FROM runs WHERE id = ?1",
                        [id],
                        |row| row.get(0),
                    ))?
                    .flatten();
                    if now.as_deref() != Some(place.as_str()) {
                        return Ok(false);
                    }
                }
                for (id, place) in &new_places {
                    transaction.execute("UPDATE runs SET archived = ?2 WHERE id = ?1", params![id, place])?;
                }
                for id in &cleared {
                    also(transaction, id)?;
                }
                if halt == Some(Halt::InNaming) {
                    return Err(rusqlite::Error::InvalidQuery);
                }
                Ok(true)
            });
            let named = match named.await {
                Ok((named, _)) => named,
                Err(_) if halt == Some(Halt::InNaming) => {
                    return Err(Error::unavailable(
                        "the write that names the part was lost, as it is to a stop",
                    ));
                }
                Err(err) => {
                    let _ = std::fs::remove_file(&new);
                    return Err(err);
                }
            };
            let write_ms = writing.elapsed().as_secs_f64() * 1000.0;
            journal.measure(
                "runs.rewrite.write",
                &[("project", super::folder_of(project))],
                write_ms / 1000.0,
                named,
            );
            if !named {
                let _ = std::fs::remove_file(&new);
                continue;
            }
            // Named, on the disk: the old file is no row's.
            let _ = std::fs::remove_file(&old);
            return Ok(Some(Rewritten { stem: new_stem, runs: rows.len(), changed, write_ms }));
        }
        Err(Error::unavailable(format!(
            "the part {stem} of {}'s archive changed each time it was written again; it is done again by the next pass",
            super::folder_of(project)
        )))
    }

    /// The runs whose rows name a member of the part `stem`, each with its place.
    async fn rows_of(&self, journal: &Journal, project: &str, stem: &str) -> Result<Vec<(String, String)>> {
        let (said, stem) = (as_said(project).to_string(), stem.to_string());
        journal
            .db()
            .call(move |connection| {
                connection
                    .prepare(&format!(
                        "SELECT id, archived FROM runs kept
                         WHERE substr(archived, 1, ?1) = ?2 AND substr(archived, ?1 + 1, 1) = '@' AND {} = ?3
                         ORDER BY archived",
                        project_of_run()
                    ))?
                    .query_map(params![stem.len() as i64, stem, said], |row| Ok((row.get(0)?, row.get(1)?)))?
                    .collect::<rusqlite::Result<_>>()
            })
            .await
    }
}

type Placed = (Vec<(String, u64, u64)>, Vec<String>);

/// Reads the part at `old` whole, hands each line of `runs` to `change`,
/// and writes them, in the order they were, to `new`: where each is now,
/// and the runs whose lines changed. A run the part holds no line of is
/// an error: its rows would name nothing.
fn written_again<C>(
    old: &std::path::Path,
    new: &std::path::Path,
    runs: Vec<String>,
    change: C,
) -> std::io::Result<Placed>
where
    C: Fn(&mut Line) -> bool,
{
    let text = whole(old)?;
    let mut lines: Vec<Line> = Vec::new();
    for line in text.lines() {
        let value: Value = serde_json::from_str(line).map_err(std::io::Error::other)?;
        let run = value["run"].as_str().unwrap_or_default().to_string();
        if runs.contains(&run) {
            lines.push(Line { run, value });
        }
    }
    if let Some(missing) = runs.iter().find(|run| !lines.iter().any(|line| &line.run == *run)) {
        return Err(std::io::Error::other(format!(
            "the part holds no line of the run `{missing}` its rows name"
        )));
    }
    let mut writer = Writer::default();
    let mut changed = Vec::new();
    for mut line in lines {
        if change(&mut line) {
            changed.push(line.run.clone());
        }
        writer.add(&line.run, &line.value.to_string())?;
    }
    let (bytes, placed) = writer.finish()?;
    durable(new, &bytes)?;
    Ok((placed, changed))
}
