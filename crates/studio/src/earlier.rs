//! The earlier text of a record's long fields (`typed::earlier`), kept in
//! the write that changes them: what each held before, under the number
//! of the event that says the change, which is the number of the line of
//! the record's history that says it, and which says which fields it kept
//! (`earlier`). Nothing is kept of a record made, of a field kept for
//! itself, or of a table kept anywhere but the factory's database, whose
//! writes are not the journal's.

use journal::Writing;
use kernel::Result;
use serde_json::{Map, Value, json};
use typed::earlier::{KEY, at, changed, kept};

use crate::collections::{Collection, Collections, Record, Say};

/// Whether anything of `say` changes a record's fields: what it held
/// before is then read in the write, for what is kept of it.
pub(crate) fn asks(say: &[Say]) -> bool {
    say.iter().any(|one| !changed(&one.data).is_empty())
}

/// Says `say` of `row` of `collection` in `writing`, keeping beside each
/// change of a field of words what it held `before` (the row in the
/// write, before it was written again), under the event's number, which
/// the event names.
pub(crate) fn said(
    writing: &mut Writing<'_>,
    collection: &Collection,
    row: &Record,
    before: Option<&Map<String, Value>>,
    say: Vec<Say>,
) -> rusqlite::Result<()> {
    let fields = collection.fields_and_page();
    for Say { topic, source, mut data } in say {
        let earlier = kept(&fields, &changed(&data), before, &row.data);
        if !earlier.is_empty() {
            data[KEY] = json!(earlier.iter().map(|(name, _)| name).collect::<Vec<_>>());
        }
        let seq = writing.say(&topic, source, data)?;
        for (field, was) in earlier {
            writing.transaction().execute(
                "INSERT OR REPLACE INTO record_earlier (record, seq, field, was, ts) VALUES (?1, ?2, ?3, ?4, ?5)",
                rusqlite::params![row.id, seq as i64, field, was, row.updated],
            )?;
        }
    }
    Ok(())
}

impl Collections {
    /// What each field whose earlier text was kept with the change said
    /// at `seq` of the record `id` said before and after it: by field,
    /// `{ field, was, now }`. The record is read as whoever asks has
    /// already been let read it; one gone has its last text as nothing.
    pub async fn earlier(&self, id: &str, seq: u64) -> Result<Vec<Value>> {
        let mut kept: Vec<(String, u64, String)> = Vec::new();
        for journal in self.may_keep(id) {
            let record = id.to_string();
            let rows: Vec<(String, u64, String)> = journal
                .db()
                .call(move |connection| {
                    connection
                        .prepare_cached("SELECT field, seq, was FROM record_earlier WHERE record = ?1")?
                        .query_map([&record], |row| {
                            Ok((row.get(0)?, row.get::<_, i64>(1)? as u64, row.get(2)?))
                        })?
                        .collect()
                })
                .await?;
            kept.extend(rows);
        }
        let now = self.record(id).await.ok().map(|(_, record)| record.data).unwrap_or_default();
        Ok(at(&kept, seq, &now))
    }
}
