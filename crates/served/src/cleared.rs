//! A run that ended cleared of a removal's words where it is now: in the
//! journal, or in a part of its project's archive (`runs::archive`).
//!
//! Packing takes the steps a clearing clears, so the clearing holds the
//! project's archive lock from reading where the run is to its last write,
//! and goes by what the row says then. Not packed, its rows are cleared,
//! in a write that clears them only while the row still says they are
//! here, and otherwise writes nothing and goes the part's way: so a
//! missed lock is a second way, never words left behind and a removal
//! said done. Packed, its part is written again with the run's line
//! cleared, and in the write that names the new part its row is cleared
//! as an unpacked one's is and the numbers it named that the removal
//! cleared are taken from `run_named`, so that a later look does not
//! read its member again. The old part is removed after, and is in no
//! Trash.

use std::collections::BTreeSet;

use journal::Journal;
use kernel::Result;
use runs::archive::{Archive, Line, Place};
use rusqlite::{Connection, params};
use serde_json::{Value, json};

use crate::holding::holds;

/// The columns of a step a clearing clears, of a step's row and of its line in a part.
const CLEARED: [&str; 5] = ["output", "error", "saved", "hooks", "decided"];

/// Clears `words` from the run `run` of `project`, which has ended, where
/// it is now, under the project's archive lock.
pub(crate) async fn clear(
    journal: &Journal,
    project: &str,
    run: &str,
    words: &[String],
    seqs: &BTreeSet<u64>,
) -> Result<()> {
    let archive = Archive::of(journal);
    let _held = archive.lock(project).await;
    archive.held_at("clear.locked").await;
    let (asked, words_now) = (run.to_string(), words.to_vec());
    let (packed, _) =
        journal.write(move |writing| clear_run(writing.transaction(), &asked, &words_now)).await?;
    let Some(place) = packed.as_deref().and_then(Place::read) else { return Ok(()) };
    let (one, words_line) = (run.to_string(), words.to_vec());
    let change = move |line: &mut Line| {
        if line.run != one {
            return false;
        }
        clear_line(&mut line.value, &words_line);
        true
    };
    let (words_row, seqs) = (words.to_vec(), json!(seqs).to_string());
    let also = move |connection: &Connection, id: &str| {
        clear_row(connection, id, &words_row)?;
        connection.execute(
            "DELETE FROM run_named WHERE run = ?1 AND seq IN (SELECT value FROM json_each(?2))",
            params![id, seqs],
        )?;
        Ok(())
    };
    archive.rewrite(journal, project, &place.stem, change, also).await?;
    Ok(())
}

/// Clears the words from what a run that has ended kept here: of its steps
/// first, its own row last. Writes nothing of a run that is packed, and
/// gives back where it is.
pub(crate) fn clear_run(
    transaction: &rusqlite::Savepoint<'_>,
    run: &str,
    words: &[String],
) -> rusqlite::Result<Option<String>> {
    let archived: Option<String> =
        journal::optional(
            transaction.query_row("SELECT archived FROM runs WHERE id = ?1", [run], |row| row.get(0)),
        )?
        .flatten();
    if archived.is_some() {
        return Ok(archived);
    }
    type Step = (String, String, Option<String>, String, Option<String>, Option<String>);
    let steps: Vec<Step> = transaction
        .prepare("SELECT step, output, error, saved, hooks, decided FROM steps WHERE run = ?1")?
        .query_map([run], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?))
        })?
        .collect::<rusqlite::Result<_>>()?;
    for (step, output, error, saved, hooks, decided) in steps {
        transaction.execute(
            "UPDATE steps SET output = ?3, error = ?4, saved = ?5, hooks = ?6, decided = ?7 WHERE run = ?1 AND step = ?2",
            params![
                run,
                step,
                cleared(&output, words),
                error.map(|text| cleared(&text, words)),
                cleared(&saved, words),
                hooks.map(|text| cleared(&text, words)),
                decided.map(|text| cleared(&text, words)),
            ],
        )?;
    }
    clear_row(transaction, run, words)?;
    Ok(None)
}

/// Clears the words from a run's own row: its event, what it gave, its error and its hooks.
fn clear_row(connection: &Connection, run: &str, words: &[String]) -> rusqlite::Result<()> {
    let (event, outputs, error, hooks): (String, String, Option<String>, Option<String>) = connection
        .query_row("SELECT event, outputs, error, hooks FROM runs WHERE id = ?1", [run], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?;
    connection.execute(
        "UPDATE runs SET event = ?2, outputs = ?3, error = ?4, hooks = ?5 WHERE id = ?1",
        params![
            run,
            cleared(&event, words),
            cleared(&outputs, words),
            error.map(|text| cleared(&text, words)),
            hooks.map(|text| cleared(&text, words)),
        ],
    )?;
    Ok(())
}

/// Clears the words from a run's line in a part: its event's data, and
/// each of its steps as a step's row is cleared.
fn clear_line(line: &mut Value, words: &[String]) {
    line["data"] = without(&line["data"], words);
    for step in line["steps"].as_array_mut().into_iter().flatten() {
        for column in CLEARED {
            if let Some(text) = step[column].as_str() {
                step[column] = json!(cleared(text, words));
            }
        }
    }
}

/// A kept text without the words: a value written as JSON with each of its
/// texts that holds them emptied, or a plain text emptied.
pub(crate) fn cleared(kept: &str, words: &[String]) -> String {
    match serde_json::from_str::<Value>(kept) {
        Ok(value) => without(&value, words).to_string(),
        Err(_) if holds(kept, words) => String::new(),
        Err(_) => kept.to_string(),
    }
}

fn without(value: &Value, words: &[String]) -> Value {
    match value {
        Value::String(text) if holds(text, words) => json!(""),
        Value::Array(all) => Value::Array(all.iter().map(|one| without(one, words)).collect()),
        Value::Object(map) => {
            Value::Object(map.iter().map(|(name, one)| (name.clone(), without(one, words))).collect())
        }
        other => other.clone(),
    }
}
