//! Rows past their keep (card 951 O4, `docs/design/otel.md` §6): a window of the rows of a table last written before a
//! cut, sent to the Trash in one write as one entry (the first row, the others with it, as a page's pages go), given
//! back whole from there as any record is (`trash::restore_record`), and gone for good after the days the entry keeps
//! (`kept.days`) or the factory's own keep where that is shorter. Where the factory keeps nothing deleted, they go at
//! once, with no entry.
//!
//! A row a person mended by hand over what keeps the table (`?override=true`, said `mended` in its history) is never
//! sent: their change is theirs to take away. Nothing is said of each row: a window of telemetry is a thousand rows.
//! What asks says the window, in the same write ([`Expiring::also`]).

use kernel::{Principal, Result};
use serde_json::{Value, json};

use crate::collections::{Collection, Collections, RECORD, Record, read_record};
use crate::trash::{Kind, keeping, new_entry, put_in};
use ::typed::kept::MENDED;

/// What is said of a window as it goes, in its write: how many rows went, and its entry in the Trash where it has one.
pub type Said = Box<
    dyn for<'a, 'b> FnOnce(&'a mut journal::Writing<'b>, usize, Option<&str>) -> rusqlite::Result<()> + Send,
>;

/// What makes a row past its keep.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Past {
    /// Last written before this, in ms (a contract's `[keep]`).
    Written(i64),
    /// Made before this, in ms (a retention pipeline that ages rows by when each was made, card 887).
    Made(i64),
    /// Its date field `field` says a day before `day` (`2026-11-12`): a row whose field says no date stays.
    Dated { field: String, day: String },
}

impl Past {
    /// What a row is held to in SQL, beside its table: the condition, and the one value it takes as `?3`.
    fn condition(&self) -> (String, rusqlite::types::Value) {
        use rusqlite::types::Value as Sql;
        match self {
            Past::Written(cut) => ("updated < ?3".into(), Sql::Integer(*cut)),
            Past::Made(cut) => ("created < ?3".into(), Sql::Integer(*cut)),
            // A field's name is lowercase letters, digits and `_` (`typed::contract`), so it is written in whole.
            Past::Dated { field, day } => {
                let field: String = field
                    .chars()
                    .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_')
                    .collect();
                let said = format!("json_extract(data, '$.{field}')");
                (
                    format!(
                        "typeof({said}) = 'text' AND length({said}) >= 10 AND substr({said}, 1, 10) < ?3"
                    ),
                    Sql::Text(day.clone()),
                )
            }
        }
    }
}

/// One window of rows past their keep to send to the Trash.
pub struct Expiring {
    /// Which rows go.
    pub past: Past,
    /// At most so many rows, and so many bytes of their data, in the window.
    pub most: (usize, usize),
    /// The days its entry stays in the Trash, where the factory's own keep is not shorter; the factory's own keep
    /// where none is said.
    pub trash_days: Option<u32>,
    /// What is said of it in its write.
    pub also: Said,
    /// Whether they are let go for good, with no entry in the Trash, whatever the factory keeps (a retention pipeline
    /// that says so).
    pub forever: bool,
    /// Who the entry says took them away where it was the factory's own doing for something (`system:Build samples`,
    /// `kernel::worded::credited`): whoever asks where none is said.
    pub credit: Option<String>,
}

/// What a window came to: how many rows went, and its entry in the Trash where it has one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Expired {
    pub rows: usize,
    pub trash: Option<String>,
}

impl Collections {
    /// Sends a window of the rows of `collection` last written before the cut to the Trash, in one write: none where
    /// none is past it. A table people write by hand is not asked of here: its asker passes it over.
    pub async fn expire(
        &self,
        collection: &Collection,
        expiring: Expiring,
        by: &Principal,
    ) -> Result<Expired> {
        let began = std::time::Instant::now();
        let Expiring { past, most: (rows, bytes), trash_days, also, forever, credit } = expiring;
        let at_once = forever || keeping(self.factory()).await.at_once();
        let mut entry = new_entry(self.factory(), Kind::Record, "", &collection.project, by);
        if let Some(credit) = credit {
            entry.by = credit;
        }
        entry.table = Some(collection.name.clone());
        entry.reads = collection.reads.clone();
        let table = collection.clone();
        // Called by its title, as the Trash shows it: "1,000 rows of Spans past their keep".
        let titles = [&collection.shown.title_chosen, &collection.shown.title].into_iter().flatten();
        let called = titles
            .into_iter()
            .find(|title| !title.trim().is_empty())
            .cloned()
            .unwrap_or(collection.name.clone());
        let (condition, value) = past.condition();
        // The rows the window would take are read first, and their turns held until it is written: a change of one
        // read before and written after would write back a row that is gone.
        let (project, name, asked) = (collection.project.clone(), collection.name.clone(), condition.clone());
        let given = value.clone();
        let ids: Vec<String> = self
            .rows(&collection.project)
            .db()
            .call(move |connection| {
                let mut statement = connection.prepare_cached(&format!(
                    "SELECT id FROM records INDEXED BY records_numbered
                     WHERE project = ?1 AND collection = ?2 AND {asked}
                       AND NOT EXISTS (SELECT 1 FROM record_history AS said
                                       WHERE said.record = records.id AND json_extract(said.data, '$.{MENDED}'))
                     ORDER BY number LIMIT ?4"
                ))?;
                let found = statement
                    .query_map(rusqlite::params![project, name, given, rows as i64], |row| row.get(0))?;
                found.collect()
            })
            .await?;
        if ids.is_empty() {
            return Ok(Expired::default());
        }
        let _turns = self.changing_all(&[], &ids).await;
        let counting = self.counted.writing(&collection.project, &collection.name);
        let chosen = serde_json::to_string(&ids).unwrap_or_default();
        let written = self.rows(&collection.project).write(move |writing| {
            // Read again under their turns: a row changed meanwhile is held to what it says now.
            let asked = format!(
                "SELECT {RECORD} FROM records
                 WHERE project = ?1 AND collection = ?2 AND {condition}
                   AND id IN (SELECT value FROM json_each(?4))
                 ORDER BY number"
            );
            let mut window: Vec<Record> = Vec::new();
            {
                let mut statement = writing.transaction().prepare(&asked)?;
                let found = statement
                    .query_map(rusqlite::params![table.project, table.name, value, chosen], read_record)?;
                let mut held = 0;
                for record in found {
                    let record = record?;
                    held += serde_json::to_string(&record.data).map_or(0, |text| text.len());
                    // The first is taken whatever its size, so that a window always takes one.
                    if !window.is_empty() && held > bytes {
                        break;
                    }
                    window.push(record);
                }
            }
            if window.is_empty() {
                return Ok((Expired::default(), Vec::new()));
            }
            let mut gone = 0;
            for record in &window {
                gone += writing.transaction().execute("DELETE FROM records WHERE id = ?1", [&record.id])?;
            }
            let ids: Vec<String> = window.iter().map(|record| record.id.clone()).collect();
            let trash = match at_once {
                true => None,
                false => {
                    let mut rest = window;
                    let first = rest.remove(0);
                    entry.thing = first.id.clone();
                    entry.called = match rest.len() {
                        0 => format!("1 row of {called} past its keep"),
                        more => format!("{} rows of {called} past their keep", more + 1),
                    };
                    entry.kept = json!(first);
                    entry.kept["with"] = json!(rest);
                    if let Some(days) = trash_days {
                        entry.kept["days"] = json!(days);
                    }
                    put_in(writing, &entry)?;
                    Some(entry.id.clone())
                }
            };
            also(writing, gone, trash.as_deref())?;
            let ids = if trash.is_some() { Vec::new() } else { ids };
            Ok((Expired { rows: gone, trash }, ids))
        });
        let written = written.await;
        // Each window measured, as anything slow is: how long its rows' turns were held, and how many went.
        let labels = [("project", collection.project.as_str())];
        let took = began.elapsed().as_secs_f64() * 1000.0;
        self.factory().measure("records.expired", &labels, took, written.is_ok());
        let ((expired, forgotten), _) = written?;
        self.factory().measure("records.expired_rows", &labels, expired.rows as f64, true);
        counting.moved(Some(-(expired.rows as i64)));
        // Gone at once: what was attached to each goes with it, as it would from the Trash.
        for id in &forgotten {
            self.forget_attached(&collection.project, id).await?;
        }
        Ok(expired)
    }
}

/// The days an entry of rows past their keep stays in the Trash, where it says so: the factory's own keep where that
/// is shorter, or where it says nothing.
pub fn kept_days(kept: &Value, factory: Option<u32>) -> Option<u32> {
    match (kept.get("days").and_then(Value::as_u64), factory) {
        (Some(days), Some(factory)) => Some((days as u32).min(factory)),
        (Some(days), None) => Some(days as u32),
        (None, factory) => factory,
    }
}
