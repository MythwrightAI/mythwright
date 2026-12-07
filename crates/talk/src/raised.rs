//! Which tellings a line of a box was raised by before the one it names.
//!
//! A line keeps which telling said it (`said_by`: a step of a run, or a
//! step's own words, `once ...`), so that the same telling done again,
//! the daemon having stopped in the middle of it, finds its line and
//! tells nothing. Another telling of the same thing for the same reason
//! raises the line and is then the one it names; the one before is kept
//! here, so that it too, done again, tells nothing (card 1007:
//! a card's wait told by `std/told` and by its chain's first rung, the
//! first done again after a stop, and told a third time).
//!
//! A row goes with its line: deleted with it where it goes for good, and
//! taken into the Trash with it as its channel is ([`take_of`], kept in
//! the channel's entry beside its lines), given back with it, and gone
//! with that entry once the Trash is emptied.

use rusqlite::{Connection, params};
use serde_json::{Value, json};

/// The step at the end of the inbox's tables that keeps them.
pub(crate) const STEP: &str = "
    CREATE TABLE IF NOT EXISTS inbox_raised (
        line TEXT NOT NULL,
        said_by TEXT NOT NULL,
        PRIMARY KEY (line, said_by)
    ) WITHOUT ROWID;
";

/// Whether `said_by` told the line `line` before another raised it.
pub(crate) fn told_before(
    connection: &Connection,
    line: &str,
    said_by: Option<&str>,
) -> rusqlite::Result<bool> {
    let Some(said_by) = said_by else { return Ok(false) };
    let found = connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM inbox_raised WHERE line = ?1 AND said_by = ?2)",
        params![line, said_by],
        |row| row.get(0),
    )?;
    Ok(found)
}

/// Keeps that `said_by`, which the line `line` names now, told it, as
/// another telling raises it.
pub(crate) fn keep(connection: &Connection, line: &str, said_by: Option<&str>) -> rusqlite::Result<()> {
    if let Some(said_by) = said_by {
        connection.execute(
            "INSERT OR IGNORE INTO inbox_raised (line, said_by) VALUES (?1, ?2)",
            params![line, said_by],
        )?;
    }
    Ok(())
}

/// Forgets what raised the lines `which` picks out of `inbox`, in the
/// write that takes them away for good: `which` is a condition on the
/// inbox's columns, with `?1` its one value.
pub(crate) fn forget(connection: &Connection, which: &str, value: &str) -> rusqlite::Result<usize> {
    connection.execute(
        &format!("DELETE FROM inbox_raised WHERE line IN (SELECT id FROM inbox WHERE {which})"),
        [value],
    )
}

/// Takes out what raised the lines that open `place`, for the Trash to
/// keep with them: each row as `{ line, said_by }`, as they are written
/// again when the lines are given back.
pub(crate) fn take_of(connection: &Connection, place: &str) -> rusqlite::Result<Value> {
    let rows: Vec<Value> = connection
        .prepare(
            "SELECT line, said_by FROM inbox_raised
             WHERE line IN (SELECT id FROM inbox WHERE place = ?1) ORDER BY line, said_by",
        )?
        .query_map([place], |row| {
            Ok(json!({ "line": row.get::<_, String>(0)?, "said_by": row.get::<_, String>(1)? }))
        })?
        .collect::<rusqlite::Result<_>>()?;
    forget(connection, "place = ?1", place)?;
    Ok(Value::Array(rows))
}
