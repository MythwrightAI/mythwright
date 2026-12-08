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

/// One window of rows past their keep to send to the Trash.
pub struct Expiring {
    /// The rows last written before this, in ms, go.
    pub cut: i64,
    /// At most so many rows, and so many bytes of their data, in the window.
    pub most: (usize, usize),
    /// The days its entry stays in the Trash, where the factory's own keep is not shorter.
    pub trash_days: u32,
    /// What is said of it in its write.
    pub also: Said,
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
        let at_once = keeping(self.factory()).await.at_once();
        let mut entry = new_entry(self.factory(), Kind::Record, "", &collection.project, by);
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
        let counting = self.counted.writing(&collection.project, &collection.name);
        let Expiring { cut, most: (rows, bytes), trash_days, also } = expiring;
        let written = self.rows(&collection.project).write(move |writing| {
            let asked = format!(
                "SELECT {RECORD} FROM records INDEXED BY records_numbered
                 WHERE project = ?1 AND collection = ?2 AND updated < ?3
                   AND NOT EXISTS (SELECT 1 FROM record_history AS said
                                   WHERE said.record = records.id AND json_extract(said.data, '$.{MENDED}'))
                 ORDER BY number LIMIT ?4"
            );
            let mut window: Vec<Record> = Vec::new();
            {
                let mut statement = writing.transaction().prepare(&asked)?;
                let found = statement
                    .query_map(rusqlite::params![table.project, table.name, cut, rows as i64], read_record)?;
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
                    entry.kept["days"] = json!(trash_days);
                    put_in(writing, &entry)?;
                    Some(entry.id.clone())
                }
            };
            also(writing, gone, trash.as_deref())?;
            let ids = if trash.is_some() { Vec::new() } else { ids };
            Ok((Expired { rows: gone, trash }, ids))
        });
        let ((expired, forgotten), _) = written.await?;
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
