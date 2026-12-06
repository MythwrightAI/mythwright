//! Each time a form was sent (`form_sent`, card 926, F4): who sent which form of which table, and when, and nothing
//! of what they answered. Counted and written in the write that keeps the row a send adds, under the turn every new
//! row of the table takes, so two sends at once are counted one after the other and never both let past a limit of
//! one. A send is kept whether or not its form has a limit, so that a limit said later counts the sends already
//! made in its span.

use journal::copy::Connection;
use rusqlite::params;

/// The step that made the table: at the end of [`crate::tables::COLLECTIONS`].
pub const STEP: &str = "
    -- Each time a form was sent (`crate::sent`): which form of which table,
    -- by whom, and when, written in the write of the row it added. What was
    -- answered is the row's, and is not here.
    CREATE TABLE form_sent (
        project TEXT NOT NULL,
        collection TEXT NOT NULL,
        form TEXT NOT NULL,
        actor TEXT NOT NULL,
        at INTEGER NOT NULL
    );
    CREATE INDEX form_sent_by ON form_sent (project, collection, form, actor, at);
    CREATE INDEX form_sent_at ON form_sent (project, collection, form, at);
";

/// Which form a send is of: its project, its table and its id.
pub type Of<'a> = (&'a str, &'a str, &'a str);

/// How many times the form was sent since `since` (exclusive), by `actor` alone where one is said; and the earliest
/// of those, from which the span is counted.
pub fn counted(
    connection: &Connection,
    (project, collection, form): Of<'_>,
    actor: Option<&str>,
    since: i64,
) -> rusqlite::Result<(i64, Option<i64>)> {
    let (count, first) = match actor {
        Some(actor) => connection
            .prepare_cached(
                "SELECT count(*), min(at) FROM form_sent INDEXED BY form_sent_by
                 WHERE project = ?1 AND collection = ?2 AND form = ?3 AND actor = ?4 AND at > ?5",
            )?
            .query_row(params![project, collection, form, actor, since], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })?,
        None => connection
            .prepare_cached(
                "SELECT count(*), min(at) FROM form_sent INDEXED BY form_sent_at
                 WHERE project = ?1 AND collection = ?2 AND form = ?3 AND at > ?4",
            )?
            .query_row(params![project, collection, form, since], |row| Ok((row.get(0)?, row.get(1)?)))?,
    };
    Ok((count, first))
}

/// Keeps that `actor` sent the form at `at`.
pub fn sent(
    connection: &Connection,
    (project, collection, form): Of<'_>,
    actor: &str,
    at: i64,
) -> rusqlite::Result<()> {
    connection
        .prepare_cached(
            "INSERT INTO form_sent (project, collection, form, actor, at) VALUES (?1, ?2, ?3, ?4, ?5)",
        )?
        .execute(params![project, collection, form, actor, at])?;
    Ok(())
}
