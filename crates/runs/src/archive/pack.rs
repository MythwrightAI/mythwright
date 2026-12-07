//! Packing a project's ended runs into its archive, a part at a time.
//!
//! The runs that ended before the cut and are not packed are found
//! through `runs_finished`, oldest first, a day at a time. A part is
//! written to its file and made durable first, and only then named by
//! the rows, in one write that waits for the disk: it checks that each
//! run still reads as the line that was packed of it, sets `archived`,
//! writes the run's `run_named` rows, and takes its steps and its
//! event's data. A run changed meanwhile (a removal's clearing that did
//! not hold the lock) has the write make nothing and the part packed
//! again from the rows as they are. A stop anywhere leaves either the
//! run whole in the journal or a part the rows name; a file no row names
//! is swept by the next pass, under the lock, before it packs.

use std::collections::BTreeSet;
use std::time::Instant;

use behaviour::at::Days;
use journal::{Journal, optional};
use kernel::{Error, Result, Source};
use rusqlite::{Connection, params};
use serde_json::{Map, Value, json};

use super::member::Writer;
use super::{Archive, Halt, PACKED, PACKED_DATA, Place, TRIES, UNREAD, as_said, durable, project_of_run};

/// How many runs are read in one piece of the database's work.
const AT_A_TIME: i64 = 200;

/// What a pass packed.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct Packed {
    /// Parts written and named.
    pub parts: usize,
    pub runs: usize,
    pub steps: usize,
    /// The bytes of what was packed as lines, and of the parts they made.
    pub before: u64,
    pub after: u64,
    /// Files no row named, removed before anything was packed.
    pub swept: usize,
    /// The longest a write that named a part took, in milliseconds.
    pub longest_write_ms: f64,
    /// Why it stopped before it had packed everything due, where it did.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stopped: Option<String>,
}

/// A run as a part keeps it: its line, and what its row is to say once
/// the part is named.
pub(crate) struct Lined {
    pub(crate) id: String,
    pub(crate) finished: i64,
    pub(crate) line: String,
    pub(crate) steps: usize,
    /// Its event as its row keeps it, and as it is to keep it once packed.
    pub(crate) event: String,
    packed_event: String,
    /// The numbers it named, each with who said it (`run_named`).
    named: Vec<(u64, Option<String>)>,
}

impl Lined {
    /// What its naming writes, worked out off the journal's thread: the
    /// write only checks that the run still reads so.
    fn prepared(mut self) -> Lined {
        let line: Value = serde_json::from_str(&self.line).unwrap_or_default();
        let texts = searched(&line, &self.event);
        self.named =
            super::named::named(&texts.iter().map(String::as_str).collect::<Vec<_>>()).into_iter().collect();
        self.packed_event = without_data(&self.event);
        self
    }
}

/// A run's line as it would be packed now: none where it is packed, has
/// not ended, or is not there.
pub(crate) fn line_of(connection: &Connection, id: &str) -> rusqlite::Result<Option<Lined>> {
    let row: Option<(String, Option<i64>, Option<String>)> = optional(connection.query_row(
        "SELECT event, finished, archived FROM runs WHERE id = ?1",
        [id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    ))?;
    let Some((kept, Some(finished), None)) = row else { return Ok(None) };
    let event: Value = serde_json::from_str(&kept).unwrap_or_default();
    let mut steps = Vec::new();
    let mut asked = connection
        .prepare_cached(&format!("SELECT * FROM steps WHERE run = ?1 ORDER BY {}", crate::runs::IN_ORDER))?;
    let names: Vec<String> = asked.column_names().map(str::to_string).collect();
    let mut rows = asked.query([id])?;
    while let Some(row) = rows.next()? {
        let mut step = Map::new();
        for (at, name) in names.iter().enumerate() {
            step.insert(name.clone(), column(row.get_ref(at)?));
        }
        steps.push(Value::Object(step));
    }
    let count = steps.len();
    let line =
        json!({ "run": id, "data": event.get("data").cloned().unwrap_or(Value::Null), "steps": steps });
    Ok(Some(Lined {
        id: id.to_string(),
        finished,
        line: line.to_string(),
        steps: count,
        event: kept,
        packed_event: String::new(),
        named: Vec::new(),
    }))
}

/// A column as a line keeps it: as it is in the row.
pub(crate) fn column(value: rusqlite::types::ValueRef<'_>) -> Value {
    use rusqlite::types::ValueRef;
    match value {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(number) => json!(number),
        ValueRef::Real(number) => json!(number),
        ValueRef::Text(text) | ValueRef::Blob(text) => json!(String::from_utf8_lossy(text)),
    }
}

/// The texts of a line a removal searches: its event as it was, and its steps' outputs.
pub(crate) fn searched(line: &Value, event: &str) -> Vec<String> {
    let mut texts = vec![event.to_string()];
    for step in line["steps"].as_array().into_iter().flatten() {
        texts.extend(step["output"].as_str().map(str::to_string));
    }
    texts
}

/// A run's event as it is kept once it is packed: without its data.
pub(crate) fn without_data(event: &str) -> String {
    match serde_json::from_str::<Value>(event) {
        Ok(Value::Object(mut event)) => {
            event.insert("data".into(), serde_json::from_str(PACKED_DATA).unwrap_or_default());
            Value::Object(event).to_string()
        }
        _ => event.to_string(),
    }
}

/// What one part came to.
enum Part {
    /// Nothing more is due.
    Done,
    /// Named, with the runs, steps and bytes it took and how long its write took.
    Named { runs: usize, steps: usize, before: u64, after: u64, write_ms: f64 },
    /// The rows changed between its reading and its write: nothing was named.
    Stale,
}

impl Archive {
    /// Packs the runs of `project` (the empty text for runs of no project)
    /// that `journal` keeps and that ended before `cut`, a part at a time,
    /// oldest first, until none is left or `until` has come; each part of
    /// one day of `days`, and named by it. Under the project's lock, which
    /// is held from the sweep to the last write.
    pub async fn pack(
        &self,
        journal: &Journal,
        (project, days): (&str, &Days),
        cut: i64,
        until: Option<Instant>,
    ) -> Result<Packed> {
        let Some(folder) = self.folder(project) else {
            return Err(Error::invalid("a factory kept in memory keeps no archive, and packs no run"));
        };
        let started = Instant::now();
        let _held = self.lock(project).await;
        let mut packed = Packed::default();
        match self.sweep(journal, project).await? {
            Ok(swept) => packed.swept = swept,
            Err(missing) => {
                packed.stopped = Some(missing);
                return Ok(packed);
            }
        }
        let mut stale = 0;
        let done = loop {
            if until.is_some_and(|until| Instant::now() >= until) {
                packed.stopped =
                    Some("the time it was given came: what is left is packed by the next pass".into());
                break Ok(());
            }
            match self.part(journal, (project, days), &folder, cut).await {
                Ok(Part::Done) => break Ok(()),
                Ok(Part::Named { runs, steps, before, after, write_ms }) => {
                    stale = 0;
                    packed.parts += 1;
                    packed.runs += runs;
                    packed.steps += steps;
                    packed.before += before;
                    packed.after += after;
                    packed.longest_write_ms = packed.longest_write_ms.max(write_ms);
                }
                Ok(Part::Stale) if stale + 1 < TRIES => stale += 1,
                Ok(Part::Stale) => {
                    packed.stopped = Some(format!(
                        "its runs changed as it was packed {TRIES} times running: what is left is packed by the next pass"
                    ));
                    break Ok(());
                }
                Err(err) => break Err(err),
            }
        };
        let labels = [("project", super::folder_of(project))];
        journal.measure("runs.pack", &labels, started.elapsed().as_secs_f64(), done.is_ok());
        done.map(|()| packed)
    }

    /// Writes and names the next part due: the oldest day's runs, as many
    /// as a part holds.
    async fn part(
        &self,
        journal: &Journal,
        (project, days): (&str, &Days),
        folder: &std::path::Path,
        cut: i64,
    ) -> Result<Part> {
        let said = as_said(project).to_string();
        let first = journal.db().call({
            let said = said.clone();
            move |connection| {
                optional(connection.query_row(
                    &format!(
                        "SELECT finished FROM runs kept
                         WHERE finished < ?1 AND archived IS NULL AND {} = ?2 ORDER BY finished LIMIT 1",
                        project_of_run()
                    ),
                    params![cut, said],
                    |row| row.get::<_, i64>(0),
                ))
            }
        });
        let Some(first) = first.await? else { return Ok(Part::Done) };
        let Some((day, day_begins, ends)) = days.day(first) else {
            return Err(Error::internal(format!("{first} is no moment a day of the calendar holds")));
        };
        let ends = ends.min(cut);
        let mut writer = Writer::default();
        let mut lined: Vec<Lined> = Vec::new();
        let mut after = (day_begins - 1, String::new());
        'reading: loop {
            let (said, from) = (said.clone(), after.clone());
            let piece = journal.db().call(move |connection| {
                let ids: Vec<String> = connection
                    .prepare_cached(&format!(
                        "SELECT id FROM runs kept
                         WHERE finished >= ?1 AND finished < ?2 AND archived IS NULL AND {} = ?3
                           AND (finished, id) > (?4, ?5)
                         ORDER BY finished, id LIMIT ?6",
                        project_of_run()
                    ))?
                    .query_map(params![day_begins, ends, said, from.0, from.1, AT_A_TIME], |row| row.get(0))?
                    .collect::<rusqlite::Result<_>>()?;
                let mut lines = Vec::new();
                for id in ids {
                    lines.extend(line_of(connection, &id)?);
                }
                Ok(lines)
            });
            let piece = piece.await?;
            if piece.is_empty() {
                break;
            }
            for one in piece {
                let one = one.prepared();
                after = (one.finished, one.id.clone());
                writer.add(&one.id, &one.line).map_err(Error::from)?;
                lined.push(one);
                if writer.full() {
                    break 'reading;
                }
            }
        }
        if lined.is_empty() {
            return Ok(Part::Done);
        }
        let (bytes, placed) = writer.finish().map_err(Error::from)?;
        let stem = format!("{day}.{}.0", next_part(folder, &day));
        let file = folder.join(format!("{stem}.gz"));
        durable(&file, &bytes).map_err(|err| Error::from(err).context(file.display()))?;
        let before: u64 = lined.iter().map(|one| one.line.len() as u64).sum();
        let (runs, steps) = (lined.len(), lined.iter().map(|one| one.steps).sum::<usize>());
        self.held_at("pack.named").await;
        let halt = self.halt();
        if halt == Some(Halt::BeforeNaming) {
            return Err(Error::unavailable("the pack was stopped before the write that names its part"));
        }
        let places: Vec<(Lined, Place)> = lined
            .into_iter()
            .zip(placed)
            .map(|(one, (_, offset, length))| (one, Place { stem: stem.clone(), offset, length }))
            .collect();
        let data = json!({
            "project": super::folder_of(project), "day": day, "part": stem, "runs": runs, "steps": steps,
            "before": before, "after": bytes.len(),
        });
        let writing = Instant::now();
        let named = journal.write_to_the_disk(move |writing| {
            let transaction = writing.transaction();
            // Every run reads as it was packed, or nothing is named.
            for (one, _) in &places {
                if line_of(transaction, &one.id)?
                    .is_none_or(|now| now.line != one.line || now.event != one.event)
                {
                    return Ok(false);
                }
            }
            for (one, place) in &places {
                name(transaction, one, place)?;
            }
            writing.say(PACKED, Source::actor("system"), data)?;
            if halt == Some(Halt::InNaming) {
                // As the write lost with the power: nothing of it is kept.
                return Err(rusqlite::Error::InvalidQuery);
            }
            Ok(true)
        });
        let named = match named.await {
            Ok((named, _)) => named,
            Err(_) if halt == Some(Halt::InNaming) => {
                return Err(Error::unavailable("the write that names the part was lost, as it is to a stop"));
            }
            Err(err) => {
                let _ = std::fs::remove_file(&file);
                return Err(err);
            }
        };
        let write_ms = writing.elapsed().as_secs_f64() * 1000.0;
        journal.measure(
            "runs.pack.write",
            &[("project", super::folder_of(project))],
            write_ms / 1000.0,
            named,
        );
        if !named {
            let _ = std::fs::remove_file(&file);
            return Ok(Part::Stale);
        }
        Ok(Part::Named { runs, steps, before, after: bytes.len() as u64, write_ms })
    }

    /// Removes the files of a project's archive that no row names, under
    /// its lock: parts whose write never came, and parts written again
    /// whose old file was not yet removed. Removes nothing while a row
    /// names a file that is not there: that is said, and why is given back.
    pub(crate) async fn sweep(
        &self,
        journal: &Journal,
        project: &str,
    ) -> Result<std::result::Result<usize, String>> {
        let Some(folder) = self.folder(project) else { return Ok(Ok(0)) };
        let named = self.named_files(journal, project).await?;
        let there: BTreeSet<String> = std::fs::read_dir(&folder)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| entry.path().is_file())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        if let Some(missing) = named.iter().find(|file| !there.contains(*file)) {
            let why = format!(
                "the part {missing} of {}'s archive of runs is not there, and its rows name it: nothing of the \
                 archive is packed or swept until it is put back, or the runs it held are said to be lost",
                super::folder_of(project)
            );
            let today = kernel::flags::day_of(journal.now_ms());
            if self.says_unread(missing, &today) {
                let data = json!({ "project": super::folder_of(project), "part": missing, "reason": why });
                let _ = journal.emit(UNREAD, Source::actor("system"), data).await;
            }
            return Ok(Err(why));
        }
        let mut swept = 0;
        for file in there.iter().filter(|file| file.ends_with(".gz") && !named.contains(*file)) {
            if std::fs::remove_file(folder.join(file)).is_ok() {
                swept += 1;
            }
        }
        // And the deletions files no batch names (`super::deleted`).
        swept += self.sweep_deleted(journal, project).await?;
        Ok(Ok(swept))
    }

    /// The files of a project's archive its rows name.
    pub(crate) async fn named_files(&self, journal: &Journal, project: &str) -> Result<BTreeSet<String>> {
        let said = as_said(project).to_string();
        journal
            .db()
            .call(move |connection| {
                let stems: Vec<String> = connection
                    .prepare(&format!(
                        "SELECT DISTINCT substr(archived, 1, instr(archived, '@') - 1) FROM runs kept
                         WHERE archived IS NOT NULL AND {} = ?1",
                        project_of_run()
                    ))?
                    .query_map([said], |row| row.get(0))?
                    .collect::<rusqlite::Result<_>>()?;
                Ok(stems.into_iter().map(|stem| format!("{stem}.gz")).collect())
            })
            .await
    }
}

/// The next part of `day` in `folder`: one more than any there.
pub(crate) fn next_part(folder: &std::path::Path, day: &str) -> u64 {
    let there = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let parts = there.filter_map(|entry| {
        let name = entry.file_name().to_string_lossy().into_owned();
        let rest = name.strip_prefix(day)?.strip_prefix('.')?;
        rest.split('.').next()?.parse::<u64>().ok()
    });
    parts.max().map_or(0, |most| most + 1)
}

/// What the write that names a part writes of one of its runs.
fn name(connection: &Connection, one: &Lined, place: &Place) -> rusqlite::Result<()> {
    let mut insert = connection
        .prepare_cached("INSERT OR IGNORE INTO run_named (seq, run, said_by) VALUES (?1, ?2, ?3)")?;
    for (seq, said_by) in &one.named {
        insert.execute(params![*seq as i64, one.id, said_by])?;
    }
    connection.execute(
        "UPDATE runs SET archived = ?2, event = ?3 WHERE id = ?1",
        params![one.id, place.said(), one.packed_event],
    )?;
    connection.execute("DELETE FROM steps WHERE run = ?1", [&one.id])?;
    Ok(())
}
