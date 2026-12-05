//! A row's relations to its own table kept in step with their reverses
//! (`typed::depends`), in the write that keeps the row.
//!
//! A row that comes to name another in a field with a reverse is named
//! back in that one's reverse, and one it stops naming is no longer, each
//! other row written and said in the same transaction as the row: stopped
//! anywhere, both sides are kept or neither is. They are read inside the
//! transaction, as they are then, so a change made to one meanwhile is
//! never written over; and a write that does not say it changed such a
//! field (a move, a press) keeps what the row holds there now, which a
//! reverse may have changed since whoever writes read it.
//!
//! A change that would have a row wait, through what it waits on, on
//! itself is refused with nothing written ([`Kept::Ring`]). A row taken
//! away is left named where it was: given back from the Trash, it is
//! whole again, and what names one that is gone reads it as nothing, as
//! any relation does.

use journal::Writing;
use kernel::Source;
use serde_json::{Map, Value, json};
use typed::depends;

use crate::collections::{Collection, Record, Say};

/// What keeping a row's reverses in step came to.
pub(crate) enum Kept {
    /// The other rows to write, each with what is said of it.
    Others(Vec<(Record, Map<String, Value>, Say)>),
    /// The ring of rows the change would close, from the row back to it.
    Ring(Vec<String>),
}

/// The ids `field` of `data` names.
fn named(data: &Map<String, Value>, field: &str) -> Vec<String> {
    match data.get(field) {
        Some(Value::Array(ids)) => ids.iter().filter_map(Value::as_str).map(str::to_string).collect(),
        Some(Value::String(id)) if !id.is_empty() => vec![id.clone()],
        _ => Vec::new(),
    }
}

/// A row of the table as it is in this transaction.
fn row_of(writing: &Writing<'_>, id: &str) -> rusqlite::Result<Option<Record>> {
    journal::optional(writing.transaction().query_row(
        &format!("SELECT {} FROM records WHERE id = ?1", windowed::RECORD),
        [id],
        windowed::read_record,
    ))
}

/// Whether what is said of a write says it changed `field`.
fn says_changed(says: &[Say], field: &str) -> bool {
    says.iter().any(|said| {
        said.data["changed"]
            .as_array()
            .is_some_and(|changed| changed.iter().any(|one| one.as_str() == Some(field)))
    })
}

/// Keeps `row`'s reverses in step, `before` being what the row held, as
/// this transaction reads it, and `says` what is said of the write.
pub(crate) fn in_step(
    writing: &Writing<'_>,
    table: &Collection,
    row: &mut Record,
    before: Option<&Map<String, Value>>,
    says: &[Say],
) -> rusqlite::Result<Kept> {
    let pairs = depends::reversed(&table.fields);
    // A field this write does not say it changed is what the row holds now.
    if let Some(before) = before {
        for (field, _) in &pairs {
            if !says_changed(says, field) {
                match before.get(field) {
                    Some(held) => row.data.insert(field.clone(), held.clone()),
                    None => row.data.remove(field),
                };
            }
        }
    }
    let was = before.cloned().unwrap_or_default();
    // Each other row, and what it is to name the row by now.
    let mut others: Vec<(Record, Map<String, Value>)> = Vec::new();
    let mut dependent: Vec<(String, Vec<String>)> = Vec::new();
    for (field, reverse) in &pairs {
        let (added, taken) = depends::changed(&named(&was, field), &named(&row.data, field));
        for (id, names) in added.iter().map(|id| (id, true)).chain(taken.iter().map(|id| (id, false))) {
            if *id == row.id {
                continue;
            }
            let at = match others.iter().position(|(other, _)| other.id == *id) {
                Some(at) => at,
                None => match row_of(writing, id)? {
                    Some(other) if other.project == table.project && other.collection == table.name => {
                        let held = other.data.clone();
                        others.push((other, held));
                        others.len() - 1
                    }
                    _ => continue,
                },
            };
            let other = &mut others[at].0;
            let now = depends::kept(&named(&other.data, reverse), &row.id, names);
            other.data.insert(reverse.clone(), json!(now));
            if table.field(reverse).is_some_and(|field| field.depends) {
                dependent.push((id.clone(), now));
            }
        }
    }
    // What each row waits on once this is written, the row's own and
    // those it named back included: a ring through the row is refused.
    if let Some(pair) = depends::pair(&table.fields) {
        let mut ahead: Vec<(String, Vec<String>)> = dependent;
        ahead.push((row.id.clone(), named(&row.data, &pair.by)));
        let changed = |(field, _): &(String, String)| named(&was, field) != named(&row.data, field);
        if pairs.iter().any(changed) {
            let mut failed = None;
            let found = depends::ring(&row.id, |id| match ahead.iter().find(|(one, _)| one == id) {
                Some((_, waits)) => waits.clone(),
                None => match row_of(writing, id) {
                    Ok(Some(other)) => named(&other.data, &pair.by),
                    Ok(None) => Vec::new(),
                    Err(err) => {
                        failed = Some(err);
                        Vec::new()
                    }
                },
            });
            if let Some(err) = failed {
                return Err(err);
            }
            if let Some(found) = found {
                return Ok(Kept::Ring(found));
            }
        }
    }
    let source = says.first().map_or_else(Source::default, |said| said.source.clone());
    let mut kept = Vec::new();
    for (mut other, held) in others {
        let changed: Vec<String> = pairs
            .iter()
            .map(|(_, reverse)| reverse.clone())
            .filter(|reverse| named(&held, reverse) != named(&other.data, reverse))
            .collect();
        if changed.is_empty() {
            continue;
        }
        other.updated = row.updated;
        let mut data = match table.name == crate::board::BOARD {
            true => json!({
                "id": other.id, "project": other.project, "title": other.data.get("title"), "by": source.actor.clone().unwrap_or_else(|| "system".into()),
                "status": other.data.get("status"), "assignee": other.data.get("assignee"),
                "changed": changed, "reworded": false,
            }),
            false => {
                json!({ "id": other.id, "project": other.project, "collection": other.collection, "changed": changed })
            }
        };
        typed::changed::carry(table, &changed, &held, &other.data, &mut data);
        let topic = if table.name == crate::board::BOARD { "board.item.updated" } else { "record.updated" };
        let said = Say::new(topic, (source.clone(), data)).carrying(table, &other.data);
        kept.push((other, held, said));
    }
    Ok(Kept::Others(kept))
}

/// What a ring refused says, the rows by their ids.
pub(crate) fn ring_refused(ring: &[String]) -> kernel::Error {
    kernel::Error::conflict(depends::ring_said(ring, str::to_string))
}

/// Gives each row of `project`'s table `name` what its fields with a reverse newly paired
/// (`newly`) come to: each row a row names is made to name it back, and the
/// other way, as a table that kept one side before it was paired holds it.
/// Asked in the write that pairs them; nothing is said of the rows, which
/// are as they meant.
pub(crate) fn paired(
    connection: &rusqlite::Connection,
    (project, name): (&str, &str),
    newly: &[(String, String)],
) -> rusqlite::Result<usize> {
    if newly.is_empty() {
        return Ok(0);
    }
    let mut read = connection.prepare(&format!(
        "SELECT {} FROM records WHERE project = ?1 AND collection = ?2",
        windowed::RECORD
    ))?;
    let mut rows: Vec<Record> =
        read.query_map([project, name], windowed::read_record)?.collect::<rusqlite::Result<_>>()?;
    let held: Vec<Map<String, Value>> = rows.iter().map(|row| row.data.clone()).collect();
    for (field, reverse) in newly {
        for (from, to) in [(field, reverse), (reverse, field)] {
            let ties: Vec<(String, String)> = held
                .iter()
                .zip(&rows)
                .flat_map(|(data, row)| named(data, from).into_iter().map(|id| (id, row.id.clone())))
                .collect();
            for (id, back) in ties {
                if let Some(other) = rows.iter_mut().find(|other| other.id == id) {
                    let now = depends::kept(&named(&other.data, to), &back, true);
                    other.data.insert(to.clone(), json!(now));
                }
            }
        }
    }
    let mut written = 0;
    for (row, was) in rows.iter().zip(&held) {
        if row.data != *was {
            written += windowed::put_record(connection, row, true)?;
        }
    }
    Ok(written)
}
