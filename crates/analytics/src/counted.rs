//! Who did what to a table's records over a span of time: for each person
//! and agent a line of history is credited to, how many records they made,
//! moved, finished, changed and commented on, and how many lines in all.
//! Counted, and never scored: nothing here says who did well, and nothing
//! is ranked by a formula. Whoever reads it sorts it by what they like.

use rusqlite::types::Value as Sql;
use rusqlite::{Connection, params_from_iter};
use serde::Serialize;

use crate::feed::{BY_TABLE, CREDITED, KEPT};
use crate::kinds;

/// What one person or agent did, counted.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Counted {
    pub actor: String,
    /// By name, as their newest line has them.
    pub who: String,
    pub made: i64,
    pub moved: i64,
    /// Cards moved into the board's last column; nothing for a table that is no board.
    pub finished: i64,
    pub changed: i64,
    pub commented: i64,
    /// Every line credited to them.
    pub lines: i64,
    /// When they last did anything.
    pub last: i64,
}

/// The kinds counted, each a column of what is answered.
pub const COUNTED: &[&str] = &["made", "moved", "finished", "changed", "commented"];

/// What each person and agent did to the table `kept` between `since` and
/// `until`, read once over the lines of that span by the table's index.
/// `last` is the column a card is finished in, for a board. In the order of
/// who did anything last, newest first; that is no ranking.
pub fn counted(
    connection: &Connection,
    kept: &str,
    since: Option<i64>,
    until: Option<i64>,
    last: Option<&str>,
) -> rusqlite::Result<Vec<Counted>> {
    let sums: Vec<String> = COUNTED
        .iter()
        .map(|kind| {
            format!(
                "coalesce(sum({}), 0)",
                kinds::condition(kind).unwrap_or_else(|| "0".into()).replace("?last", "?2")
            )
        })
        .collect();
    // Who and when are those of each one's newest line: SQLite takes a bare
    // column of a group from the row its one `max` was found in.
    let sql = format!(
        "SELECT {CREDITED} AS credited, who, ts, max(seq), {}, count(*) \
         FROM record_history INDEXED BY {BY_TABLE} \
         WHERE {KEPT} = ?1 AND ts >= ?3 AND ts <= ?4 GROUP BY credited ORDER BY 3 DESC",
        sums.join(", ")
    );
    let bound = [
        Sql::Text(kept.to_string()),
        last.map_or(Sql::Null, |last| Sql::Text(last.to_string())),
        Sql::Integer(since.unwrap_or(i64::MIN)),
        Sql::Integer(until.unwrap_or(i64::MAX)),
    ];
    let mut statement = connection.prepare_cached(&sql)?;
    statement
        .query_map(params_from_iter(bound), |row| {
            Ok(Counted {
                actor: row.get(0)?,
                who: row.get(1)?,
                last: row.get(2)?,
                made: row.get(4)?,
                moved: row.get(5)?,
                finished: row.get(6)?,
                changed: row.get(7)?,
                commented: row.get(8)?,
                lines: row.get(9)?,
            })
        })?
        .collect()
}
