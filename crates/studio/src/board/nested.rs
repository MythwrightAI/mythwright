//! A board's hierarchy of card kinds held at every door (card 1032).
//!
//! Each of a board's kinds may say the kinds a card of it may be part of
//! (its `parents`, `work::nested`); a board whose kinds say none is held to
//! nothing, as every board was before. A write of a card that changes what
//! it is part of, or its kind, is refused with nothing written where it
//! would go against that, in the transaction that keeps the card, as a
//! circle of parts is ([`super::closes`]): what it is part of must be of a
//! kind its own kind lets it be part of, and a card whose kind changes must
//! still be what each of its parts may be part of. A write that leaves
//! both as they were is let through, so a card made before its board said
//! a rule is still moved and changed; a card given back from the Trash
//! comes back as it was.

use std::collections::BTreeMap;

use kernel::nested::{self, Kind};
use serde_json::{Map, Value};

use super::PART_OF;
use super::parts::parted_board;
use crate::collections::{Collection, Record};

/// The field of a card that names its kind, of the table beside the board.
pub const KIND: &str = "kind";

/// The field of a kind that names the kinds a card of it may be part of.
pub const PARENTS: &str = "parents";

/// What a card's field `name` says, where it says something.
fn said<'a>(data: &'a Map<String, Value>, name: &str) -> Option<&'a str> {
    data.get(name).and_then(Value::as_str).map(str::trim).filter(|said| !said.is_empty())
}

/// Every kind of `table`'s board, by id, as this transaction reads them.
fn kinds_of(
    transaction: &rusqlite::Connection,
    project: &str,
    kinds: &str,
) -> rusqlite::Result<BTreeMap<String, Kind>> {
    let mut read = transaction.prepare(
        "SELECT id, json_extract(data, '$.title'), json_extract(data, '$.parents') FROM records \
         WHERE project = ?1 AND collection = ?2",
    )?;
    let rows = read.query_map([project, kinds], |found| {
        let parents: Option<String> = found.get(2)?;
        let parents: Vec<String> =
            parents.and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default();
        Ok((
            found.get::<_, String>(0)?,
            Kind { title: found.get::<_, Option<String>>(1)?.unwrap_or_default(), parents },
        ))
    })?;
    rows.collect()
}

/// The kind of card `id` of `table`, as this transaction reads it.
fn kind_of(
    transaction: &rusqlite::Connection,
    table: &Collection,
    id: &str,
) -> rusqlite::Result<Option<String>> {
    let read = transaction.query_row(
        "SELECT json_extract(data, '$.kind') FROM records WHERE id = ?1 AND project = ?2 AND collection = ?3",
        [id, &table.project, &table.name],
        |found| found.get::<_, Option<String>>(0),
    );
    Ok(journal::optional(read)?.flatten().filter(|kind| !kind.trim().is_empty()))
}

/// The cards of `table` part of card `id`, each with its kind.
fn parts_of(
    transaction: &rusqlite::Connection,
    table: &Collection,
    id: &str,
) -> rusqlite::Result<Vec<(String, Option<String>)>> {
    let mut read = transaction.prepare(
        "SELECT id, json_extract(data, '$.kind') FROM records WHERE project = ?1 AND collection = ?2 \
         AND json_extract(data, '$.part_of') = ?3 AND id != ?3 ORDER BY number",
    )?;
    let rows =
        read.query_map([&table.project, &table.name, id], |found| Ok((found.get(0)?, found.get(1)?)))?;
    rows.collect()
}

/// Why `row` may not be written as it is, by what its board's kinds say
/// of which may be part of which; nothing where it may, where it is of no
/// board with kinds, or where it leaves what it is part of and its kind
/// as they were (`before`).
pub(crate) fn refused(
    transaction: &rusqlite::Connection,
    table: &Collection,
    row: &Record,
    before: Option<&Map<String, Value>>,
) -> rusqlite::Result<Option<String>> {
    if !parted_board(table) {
        return Ok(None);
    }
    let Some(kinds_table) = table.field(KIND).and_then(|field| field.points_at()) else { return Ok(None) };
    let (kind, parent) = (said(&row.data, KIND), said(&row.data, PART_OF));
    let (kind_was, parent_was) =
        (before.and_then(|was| said(was, KIND)), before.and_then(|was| said(was, PART_OF)));
    let rekinded = before.is_some() && kind != kind_was;
    if kind == kind_was && parent == parent_was {
        return Ok(None);
    }
    let all = kinds_of(transaction, &table.project, kinds_table)?;
    // A board whose kinds say no rule is held to nothing, and asked nothing more.
    if all.values().all(|one| nested::rule_of(one, &|id: &str| all.get(id).cloned()).is_empty()) {
        return Ok(None);
    }
    let kinds = |id: &str| all.get(id).cloned();
    if let Some(parent) = parent.filter(|parent| *parent != row.id) {
        let parent_kind = kind_of(transaction, table, parent)?;
        let refused = nested::up_refused((&row.id, kind), (parent, parent_kind.as_deref()), &kinds);
        if refused.is_some() {
            return Ok(refused);
        }
    }
    if rekinded {
        for (part, part_kind) in parts_of(transaction, table, &row.id)? {
            let refused = nested::down_refused((&row.id, kind), (&part, part_kind.as_deref()), &kinds);
            if refused.is_some() {
                return Ok(refused);
            }
        }
    }
    Ok(None)
}
