//! What each automation of a project did (`automation_acts`), and the
//! automations there are for a table, over the connection of a write: what
//! the write that keeps a row asks (`studio::automated`), and what reads
//! back when one last acted. A row is written with the event that says an
//! automation is due, and is the ticket it is done by: done, it says what
//! came of it, and a ticket nobody took (the daemon stopped) is still there.
//!
//! One row more for each automation that was held back says since when,
//! how often and why ([`held`]): past its limit in an hour, or at the end
//! of a chain.

use journal::copy::Connection;
use journal::optional;
use rusqlite::params;

/// The step that made the table: at the end of [`crate::tables::COLLECTIONS`].
pub const STEP: &str = "
    -- What each automation of a project's tables did (`crate::acts`), a
    -- row an acting: written in the write of the record that set it off,
    -- and what came of it once it is done. `automation` and `id` is the
    -- automation's row; `held` counts what one held back did not do.
    CREATE TABLE automation_acts (
        act TEXT PRIMARY KEY,
        project TEXT NOT NULL,
        automation TEXT NOT NULL,
        record TEXT NOT NULL,
        ts INTEGER NOT NULL,
        chain TEXT NOT NULL DEFAULT '[]',
        came TEXT,
        held INTEGER NOT NULL DEFAULT 0
    ) WITHOUT ROWID;
    CREATE INDEX automation_acts_of ON automation_acts (automation, ts);
    -- The tables of a project that keep automations, which every write of
    -- a row asks after: an index of those alone, so that a project with
    -- none is answered by finding none, however many tables it has.
    CREATE INDEX collections_automated ON collections (project) WHERE model = 'automation';
";

/// How far back a limit counts.
pub const HOUR: i64 = 3_600_000;

/// An acting, as it is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Act {
    pub act: String,
    pub automation: String,
    pub record: String,
    pub ts: i64,
    /// The automations that set one another off, this one last, as JSON.
    pub chain: String,
    /// What came of it: nothing until it is done, and empty where all of
    /// it went well.
    pub came: Option<String>,
    /// How many it did not do, where it was held back.
    pub held: i64,
}

const ACT: &str = "act, automation, record, ts, chain, came, held";

fn read(row: &rusqlite::Row<'_>) -> rusqlite::Result<Act> {
    Ok(Act {
        act: row.get(0)?,
        automation: row.get(1)?,
        record: row.get(2)?,
        ts: row.get(3)?,
        chain: row.get(4)?,
        came: row.get(5)?,
        held: row.get(6)?,
    })
}

/// The automations of `table` of `project` that are on: each row's id,
/// what it holds and who made it. The project's tables are read first, and
/// then the rows of one that keeps automations (`CROSS JOIN` holds the two
/// to that order): of a project with none, only that it has none, however
/// many rows its tables have.
pub fn rules(
    connection: &Connection,
    project: &str,
    table: &str,
) -> rusqlite::Result<Vec<(String, String, String)>> {
    let mut asked = connection.prepare_cached(
        "SELECT r.id, r.data, r.created_by FROM collections AS c INDEXED BY collections_automated
         CROSS JOIN records AS r ON r.project = c.project AND r.collection = c.name
         WHERE c.project = ?1 AND c.model = 'automation'
           AND json_extract(r.data, '$.table') = ?2 AND json_extract(r.data, '$.on') = 1
         ORDER BY r.number",
    )?;
    asked.query_map([project, table], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?.collect()
}

/// How often `automation` acted in the hour before `now`.
pub fn lately(connection: &Connection, automation: &str, now: i64) -> rusqlite::Result<i64> {
    let mut asked = connection.prepare_cached(
        "SELECT count(*) FROM automation_acts WHERE automation = ?1 AND ts > ?2 AND held = 0",
    )?;
    asked.query_row(params![automation, now - HOUR], |row| row.get(0))
}

/// Keeps that `automation` is due for `record`, as `act`, and lets go of
/// what it did more than an hour before: no limit counts it any more.
pub fn due(connection: &Connection, project: &str, act: &Act) -> rusqlite::Result<()> {
    connection.prepare_cached(
        "DELETE FROM automation_acts WHERE automation = ?1 AND ts <= ?2 AND held = 0 AND came IS NOT NULL",
    )?
    .execute(params![act.automation, act.ts - HOUR])?;
    connection.prepare_cached(
        "INSERT INTO automation_acts (act, project, automation, record, ts, chain) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )?
    .execute(params![act.act, project, act.automation, act.record, act.ts, act.chain])?;
    Ok(())
}

/// Keeps that `automation` was held back for `record` at `now`, and why:
/// whether that is news, nothing of it having been said in the hour before.
pub fn held(
    connection: &Connection,
    (project, automation, record): (&str, &str, &str),
    why: &str,
    now: i64,
) -> rusqlite::Result<bool> {
    let key = format!("held {automation}");
    let since: Option<i64> =
        optional(
            connection.query_row("SELECT ts FROM automation_acts WHERE act = ?1", [&key], |row| row.get(0)),
        )?;
    let news = since.is_none_or(|since| since <= now - HOUR);
    match news {
        true => connection.execute(
            "INSERT OR REPLACE INTO automation_acts (act, project, automation, record, ts, came, held) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1)",
            params![key, project, automation, record, now, why],
        )?,
        false => connection.execute(
            "UPDATE automation_acts SET held = held + 1, record = ?2, came = ?3 WHERE act = ?1",
            params![key, record, why],
        )?,
    };
    Ok(news)
}

/// The acting `act`, where it is there.
pub fn one(connection: &Connection, act: &str) -> rusqlite::Result<Option<Act>> {
    optional(connection.query_row(&format!("SELECT {ACT} FROM automation_acts WHERE act = ?1"), [act], read))
}

/// Says what came of `act`.
pub fn came(connection: &Connection, act: &str, came: &str) -> rusqlite::Result<()> {
    connection.execute("UPDATE automation_acts SET came = ?2 WHERE act = ?1", [act, came])?;
    Ok(())
}

/// The last each automation of `project` did, and of one held back in the
/// hour before `now` that too: at most one of each for each.
pub fn last(connection: &Connection, project: &str, now: i64) -> rusqlite::Result<Vec<Act>> {
    let mut asked = connection.prepare(&format!(
        "SELECT {ACT} FROM automation_acts WHERE project = ?1 AND (held = 0 OR ts > ?2) ORDER BY ts DESC, act DESC"
    ))?;
    let mut found: Vec<Act> = Vec::new();
    for act in asked.query_map(params![project, now - HOUR], read)? {
        let act = act?;
        if !found.iter().any(|one| one.automation == act.automation && (one.held > 0) == (act.held > 0)) {
            found.push(act);
        }
    }
    Ok(found)
}
