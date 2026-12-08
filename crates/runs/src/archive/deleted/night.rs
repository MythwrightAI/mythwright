//! A night's deleting of a project's runs, a batch at a time.
//!
//! The runs due are the packed runs that ended before the cut, oldest
//! first, but those something live still needs ([`held`]): the latest run
//! of every instance's main flow, which every reader of an old run reads
//! (applying again, a call that changed nothing, a carried instance, a
//! `wait` by key, a spawn's parent, each round of a file kept in sync);
//! the latest of them that ended well, which says the process ever stood;
//! and every run of an instance whose parent has a run under way, which
//! may be called or waited on; and every run of an instance that carries
//! one of the labels the caller says are held (what a comparison under
//! way counts: `runs` knows no comparison, and `conducting` asks them).
//! They are asked again inside the batch's write, since the files are
//! written between the choosing and that.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::time::Instant;

use journal::{Journal, Logs, optional};
use kernel::{Error, Result, Source};
use rusqlite::{Connection, params};
use serde_json::{Map, Value, json};

use super::super::member::{Writer, whole};
use super::super::{Archive, Halt, Place, TRIES, as_said, durable_new, folder_of, project_of_run};
use super::{BATCH_PARTS, BATCH_RUNS, DELETED, DELETIONS, forgotten, row_of, stem_of};

/// What a night deleted.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct Deleted {
    pub batches: usize,
    pub runs: usize,
    /// Parts written again without the runs deleted, and parts removed whole.
    pub parts: usize,
    /// The bytes of the deletions files written.
    pub bytes: u64,
    /// Runs due that were held, and left.
    pub held: usize,
    /// Files no row named, removed first, and logs a stop had left.
    pub swept: usize,
    pub forgotten: usize,
    /// The longest a batch's write took, in milliseconds.
    pub longest_write_ms: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stopped: Option<String>,
}

/// Where the choosing of the runs due has come to: the last run looked at.
type Cursor = (i64, String);

/// The runs of a batch as they were chosen, each with its place; how many
/// were held; and where the next choosing begins.
struct Chosen {
    runs: Vec<(String, String)>,
    held: usize,
    after: Cursor,
}

/// What one batch came to.
enum Batch {
    Done { held: usize },
    Deleted { runs: usize, parts: usize, bytes: u64, write_ms: f64, held: usize, after: Cursor },
    Stale,
}

/// What reading and writing a batch's files came to, off the journal's thread.
struct Written {
    /// The deletions file's stem and bytes, and where each deleted run's line is in it.
    stem: String,
    bytes: u64,
    gone: Vec<(String, String)>,
    /// The new parts, and where each run they keep is now.
    parts: Vec<std::path::PathBuf>,
    kept: Vec<(String, String)>,
    /// The parts read, to be removed once the write is on the disk.
    old: Vec<std::path::PathBuf>,
    logs: HashSet<String>,
}

impl Archive {
    /// Deletes the packed runs of `project` (the empty text for nobody's)
    /// that `journal` keeps and that ended before `cut`, but those held (and
    /// those of an instance carrying one of the labels `kept`), a batch at a time, into deletions files named by `night`, until none
    /// is left or `until` has come. Under the project's lock, from the
    /// sweep to the last batch.
    pub async fn delete(
        &self,
        (journal, logs): (&Journal, &Logs),
        (project, night): (&str, &str),
        (cut, kept): (i64, &[(String, String)]),
        until: Option<Instant>,
    ) -> Result<Deleted> {
        let Some(folder) = self.folder(project) else {
            return Err(Error::invalid("a factory kept in memory keeps no archive, and deletes no run"));
        };
        let started = Instant::now();
        let _held = self.lock(project).await;
        let mut deleted = Deleted::default();
        match self.sweep(journal, project).await? {
            Ok(swept) => deleted.swept = swept,
            Err(missing) => {
                deleted.stopped = Some(missing);
                return Ok(deleted);
            }
        }
        deleted.forgotten = self.forget_owed(journal, logs, project).await?;
        let (mut after, mut stale) = ((i64::MIN, String::new()), 0);
        let done = loop {
            if until.is_some_and(|until| Instant::now() >= until) {
                deleted.stopped =
                    Some("the time it was given came: what is left is deleted by the next pass".into());
                break Ok(());
            }
            match self.batch((journal, logs), (project, night), &folder, (cut, kept), after.clone()).await {
                Ok(Batch::Done { held }) => {
                    deleted.held += held;
                    break Ok(());
                }
                Ok(Batch::Deleted { runs, parts, bytes, write_ms, held, after: next }) => {
                    stale = 0;
                    after = next;
                    deleted.batches += 1;
                    deleted.runs += runs;
                    deleted.parts += parts;
                    deleted.bytes += bytes;
                    deleted.held += held;
                    deleted.longest_write_ms = deleted.longest_write_ms.max(write_ms);
                }
                Ok(Batch::Stale) if stale + 1 < TRIES => stale += 1,
                Ok(Batch::Stale) => {
                    deleted.stopped = Some(format!(
                        "its runs changed as they were deleted {TRIES} times running: what is left is deleted by the \
                         next pass"
                    ));
                    break Ok(());
                }
                Err(err) => break Err(err),
            }
        };
        let labels = [("project", folder_of(project))];
        journal.measure("runs.delete", &labels, started.elapsed().as_secs_f64(), done.is_ok());
        done.map(|()| deleted)
    }

    /// Deletes the next batch due: the runs of a few parts.
    async fn batch(
        &self,
        (journal, logs): (&Journal, &Logs),
        (project, night): (&str, &str),
        folder: &Path,
        (cut, kept): (i64, &[(String, String)]),
        after: Cursor,
    ) -> Result<Batch> {
        let said = as_said(project).to_string();
        let (asked, labels) = (said.clone(), kept.to_vec());
        let chosen =
            journal.db().call(move |connection| choose(connection, (&asked, &labels), cut, after)).await?;
        if chosen.runs.is_empty() {
            return Ok(Batch::Done { held: chosen.held });
        }
        // Every run of the parts the batch touches, with its place as it is read now.
        let mut parts: Vec<String> = chosen
            .runs
            .iter()
            .filter_map(|(_, place)| Place::read(place).map(|place| Place::part_of(&place.stem).to_string()))
            .collect();
        parts.dedup();
        let mut read: Vec<(String, String)> = Vec::new();
        for part in &parts {
            read.extend(self.rows_of(journal, project, part).await?);
        }
        let deleting: HashSet<String> = chosen.runs.iter().map(|(run, _)| run.clone()).collect();
        let ids: Vec<String> = deleting.iter().cloned().collect();
        let rows = journal
            .db()
            .call(move |connection| {
                let mut rows = BTreeMap::new();
                for id in ids {
                    if let Some(row) = row_of(connection, &id)? {
                        rows.insert(id, row);
                    }
                }
                Ok(rows)
            })
            .await?;
        let batch = next_batch(journal, &said, night, folder).await?;
        let (stem, at) = (stem_of(night, batch, 0), folder.to_path_buf());
        let (places, logs_now, wanted) = (read.clone(), logs.clone(), deleting.clone());
        let written =
            tokio::task::spawn_blocking(move || written(&at, &stem, &places, &wanted, rows, &logs_now))
                .await
                .map_err(|err| Error::internal(format!("deleting runs crashed: {err}")))?
                .map_err(|err| Error::from(err).context(folder.display()))?;
        self.held_at("delete.named").await;
        let halt = self.halt();
        if halt == Some(Halt::BeforeNaming) {
            return Err(Error::unavailable("the deleting was stopped before the write that names its files"));
        }
        let now = journal.now_ms();
        let parts_touched = parts.len();
        let data = json!({
            "project": folder_of(project), "night": night, "batch": batch, "runs": written.gone.len(),
            "parts": parts_touched, "bytes": written.bytes,
        });
        let (gone, kept, checked, file) =
            (written.gone.clone(), written.kept.clone(), read, written.stem.clone());
        let (night_now, said_now, count) = (night.to_string(), said.clone(), written.gone.len());
        let labels = kept.to_vec();
        let writing = Instant::now();
        let named = journal.write_to_the_disk(move |writing| {
            let transaction = writing.transaction();
            for (id, place) in &checked {
                if archived_of(transaction, id)?.as_deref() != Some(place.as_str()) {
                    return Ok(false);
                }
            }
            let mut asked = HashMap::new();
            let mut ended = Vec::new();
            for (id, _) in &gone {
                let Some((instance, finished)) = instance_of(transaction, id)? else { return Ok(false) };
                if held(transaction, (&mut asked, &labels), &instance, id)? {
                    return Ok(false);
                }
                ended.push(finished);
            }
            for (id, place) in &kept {
                transaction.execute("UPDATE runs SET archived = ?2 WHERE id = ?1", params![id, place])?;
            }
            for ((id, place), finished) in gone.iter().zip(&ended) {
                for table in ["steps", "step_elements", "under_way"] {
                    transaction.execute(&format!("DELETE FROM {table} WHERE run = ?1"), [id])?;
                }
                transaction.execute("DELETE FROM runs WHERE id = ?1", [id])?;
                transaction.execute(
                    "INSERT INTO runs_gone (run, project, night, batch, place, finished) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![id, said_now, night_now, batch, place, finished],
                )?;
            }
            let (first, last) = (ended.iter().min().copied(), ended.iter().max().copied());
            transaction.execute(
                "INSERT INTO runs_deleted (project, night, batch, file, runs, first, last, at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![said_now, night_now, batch, file, count as i64, first, last, now],
            )?;
            writing.say(DELETED, Source::actor("system"), data)?;
            if halt == Some(Halt::InNaming) {
                return Err(rusqlite::Error::InvalidQuery);
            }
            Ok(true)
        });
        let named = match named.await {
            Ok((named, _)) => named,
            Err(_) if halt == Some(Halt::InNaming) => {
                return Err(Error::unavailable(
                    "the write that deletes the batch was lost, as it is to a stop",
                ));
            }
            Err(err) => {
                remove(&written);
                return Err(err);
            }
        };
        let write_ms = writing.elapsed().as_secs_f64() * 1000.0;
        journal.measure("runs.delete.write", &[("project", folder_of(project))], write_ms / 1000.0, named);
        if !named {
            remove(&written);
            return Ok(Batch::Stale);
        }
        if halt == Some(Halt::AfterNaming) {
            return Err(Error::unavailable("the deleting was stopped after the write that names its files"));
        }
        // On the disk: the old parts are no row's, and the logs are in the deletions file.
        for old in &written.old {
            let _ = std::fs::remove_file(old);
        }
        logs.forget_runs(&written.logs);
        forgotten(journal, project, night, batch).await?;
        Ok(Batch::Deleted {
            runs: written.gone.len(),
            parts: parts_touched,
            bytes: written.bytes,
            write_ms,
            held: chosen.held,
            after: chosen.after,
        })
    }
}

/// Removes the files a batch wrote and nothing named.
fn remove(written: &Written) {
    for part in &written.parts {
        let _ = std::fs::remove_file(part);
    }
}

/// The next batch of `night` in a project's archive: one more than any a
/// row names or a file is called.
async fn next_batch(journal: &Journal, project: &str, night: &str, folder: &Path) -> Result<i64> {
    let (said, asked) = (project.to_string(), night.to_string());
    let named: Option<i64> = journal
        .db()
        .call(move |connection| {
            connection.query_row(
                "SELECT max(batch) FROM runs_deleted WHERE project = ?1 AND night = ?2",
                params![said, asked],
                |row| row.get(0),
            )
        })
        .await?;
    let there = super::super::pack::next_part(&folder.join(DELETIONS), night) as i64;
    Ok(named.map_or(0, |most| most + 1).max(there))
}

/// The runs due of a project, from `after`: the first parts' runs that
/// nothing holds, at most so many parts and runs, and how many were held.
fn choose(
    connection: &mut Connection,
    (project, labels): (&str, &[(String, String)]),
    cut: i64,
    mut after: Cursor,
) -> rusqlite::Result<Chosen> {
    let mut chosen = Chosen { runs: Vec::new(), held: 0, after: after.clone() };
    let mut parts: Vec<String> = Vec::new();
    let mut asked = HashMap::new();
    loop {
        let page: Vec<(String, String, String, i64)> = connection
            .prepare_cached(&format!(
                "SELECT id, archived, instance, finished FROM runs kept
                 WHERE finished < ?1 AND archived IS NOT NULL AND {} = ?2 AND (finished, id) > (?3, ?4)
                 ORDER BY finished, id LIMIT 500",
                project_of_run()
            ))?
            .query_map(params![cut, project, after.0, after.1], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })?
            .collect::<rusqlite::Result<_>>()?;
        if page.is_empty() {
            return Ok(chosen);
        }
        for (id, place, instance, finished) in page {
            let part = Place::read(&place).map(|place| Place::part_of(&place.stem).to_string());
            let Some(part) = part else { continue };
            let new = !parts.contains(&part);
            if chosen.runs.len() >= BATCH_RUNS || (new && parts.len() >= BATCH_PARTS) {
                return Ok(chosen);
            }
            after = (finished, id.clone());
            chosen.after = after.clone();
            if held(connection, (&mut asked, labels), &instance, &id)? {
                chosen.held += 1;
                continue;
            }
            if new {
                parts.push(part);
            }
            chosen.runs.push((id, place));
        }
    }
}

/// What holds runs of an instance: its latest main run, its latest main
/// run that ended well, and whether every run of it is held (its parent
/// has a run under way, or it carries a label said to be held).
type Holds = (Option<String>, Option<String>, bool);

/// Whether the run `run` of `instance` is held by something live.
fn held(
    connection: &Connection,
    (asked, kept): (&mut HashMap<String, Holds>, &[(String, String)]),
    instance: &str,
    run: &str,
) -> rusqlite::Result<bool> {
    if !asked.contains_key(instance) {
        let latest = |ok: &str| {
            optional(connection.query_row(
                &format!(
                    "SELECT id FROM runs INDEXED BY runs_instance WHERE instance = ?1 AND flow = 'main' {ok}
                     ORDER BY started DESC, rowid DESC LIMIT 1"
                ),
                [instance],
                |row| row.get::<_, String>(0),
            ))
        };
        let called: bool = connection.query_row(
            "SELECT EXISTS (SELECT 1 FROM instances child JOIN under_way ON under_way.instance = child.parent
                            WHERE child.id = ?1)",
            [instance],
            |row| row.get(0),
        )?;
        let labelled = !kept.is_empty() && {
            let labels: Option<String> = optional(connection.query_row(
                "SELECT labels FROM instances WHERE id = ?1",
                [instance],
                |row| row.get(0),
            ))?;
            let labels: Value =
                labels.and_then(|labels| serde_json::from_str(&labels).ok()).unwrap_or_default();
            kept.iter().any(|(key, value)| labels.get(key).and_then(Value::as_str) == Some(value.as_str()))
        };
        asked.insert(instance.to_string(), (latest("")?, latest("AND status = 'ok'")?, called || labelled));
    }
    let (latest, stood, called) = &asked[instance];
    Ok(*called || latest.as_deref() == Some(run) || stood.as_deref() == Some(run))
}

fn archived_of(connection: &Connection, run: &str) -> rusqlite::Result<Option<String>> {
    Ok(optional(connection.query_row("SELECT archived FROM runs WHERE id = ?1", [run], |row| row.get(0)))?
        .flatten())
}

fn instance_of(connection: &Connection, run: &str) -> rusqlite::Result<Option<(String, i64)>> {
    optional(connection.query_row("SELECT instance, finished FROM runs WHERE id = ?1", [run], |row| {
        Ok((row.get(0)?, row.get::<_, Option<i64>>(1)?.unwrap_or_default()))
    }))
}

/// Reads every part the rows `places` name, and writes the batch's
/// deletions file (the lines of `deleting`, each with its row and its
/// logs) and each part again without them, to names no file has.
fn written(
    folder: &Path,
    stem: &str,
    places: &[(String, String)],
    deleting: &HashSet<String>,
    mut rows: BTreeMap<String, Map<String, Value>>,
    logs: &Logs,
) -> std::io::Result<Written> {
    let mut by_part: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (run, place) in places {
        if let Some(place) = Place::read(place) {
            by_part.entry(place.stem).or_default().push(run.clone());
        }
    }
    let mut deletions = Writer::default();
    let mut done = Written {
        stem: String::new(),
        bytes: 0,
        gone: Vec::new(),
        parts: Vec::new(),
        kept: Vec::new(),
        old: Vec::new(),
        logs: HashSet::new(),
    };
    for (part, runs) in &by_part {
        let old = folder.join(format!("{part}.gz"));
        let text = whole(&old)?;
        let mut kept = Writer::default();
        let mut seen = 0;
        for line in text.lines() {
            let mut value: Value = serde_json::from_str(line).map_err(std::io::Error::other)?;
            let run = value["run"].as_str().unwrap_or_default().to_string();
            if !runs.contains(&run) {
                continue;
            }
            seen += 1;
            if deleting.contains(&run) {
                value["row"] = Value::Object(rows.remove(&run).unwrap_or_default());
                let kept_logs: Map<String, Value> =
                    logs.of_run(&run).into_iter().map(|(name, text)| (name, json!(text))).collect();
                value["logs"] = Value::Object(kept_logs);
                deletions.add(&run, &value.to_string())?;
                done.logs.insert(run);
            } else {
                kept.add(&run, line)?;
            }
        }
        if seen != runs.len() {
            return Err(std::io::Error::other(format!(
                "the part {part} holds no line of a run its rows name"
            )));
        }
        let (bytes, placed) = kept.finish()?;
        if !placed.is_empty() {
            let mut new_stem = Place::next(part);
            while !durable_new(&folder.join(format!("{new_stem}.gz")), &bytes)? {
                new_stem = Place::next(&new_stem);
            }
            done.parts.push(folder.join(format!("{new_stem}.gz")));
            done.kept.extend(
                placed.into_iter().map(|(run, offset, length)| {
                    (run, Place { stem: new_stem.clone(), offset, length }.said())
                }),
            );
        }
        done.old.push(old);
    }
    let (bytes, placed) = deletions.finish()?;
    let into = folder.join(DELETIONS);
    let mut stem = stem.to_string();
    while !durable_new(&into.join(format!("{stem}.gz")), &bytes)? {
        stem = Place::next(&stem);
    }
    done.parts.push(into.join(format!("{stem}.gz")));
    done.gone = placed
        .into_iter()
        .map(|(run, offset, length)| (run, Place { stem: stem.clone(), offset, length }.said()))
        .collect();
    done.bytes = bytes.len() as u64;
    done.stem = stem;
    Ok(done)
}
