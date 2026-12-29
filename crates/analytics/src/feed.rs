//! Every line of history of a table's records, newest first, read a
//! window at a time by the database: the board's whole history, or any
//! other table's, held to who did it, what kind of change it was, which
//! record and a span of time.
//!
//! What history keeps is read where it is kept (`record_history`, in the
//! journal that keeps the project's records) by two indexes the studio's
//! tables are made with: the table a line is of as its record's id says
//! it ([`KEPT`]), then when, and the same with who it is credited to
//! between ([`CREDITED`]). So a window costs the same however long the
//! history is, and nothing is kept for it that history does not keep
//! already. A line is never changed, so a window that began at a line
//! goes on from it whatever has been written since.

use rusqlite::types::Value as Sql;
use rusqlite::{Connection, params_from_iter};
use serde::Serialize;
use serde_json::Value;

use crate::history::Placed;
use crate::kinds;

/// The table a line of history is of, as its record's id says: a card's
/// `shop-3` is `shop-`, a record's `shop-notes-3` is `shop-notes-`, and a
/// document's `shop-docs:guide:intro` is `shop-docs:`. Word for word the
/// expression the indexes were made over, or the database cannot use them.
pub const KEPT: &str = "(CASE WHEN instr(record, ':') > 0 THEN substr(record, 1, instr(record, ':')) ELSE rtrim(record, '0123456789') END)";

/// Whom a line is credited to, as an actor: what a blueprint's step did is
/// the agent's whose decision it was (`decided`), else the factory's bot
/// (`system`); anything else is whoever did it. As `kernel::worded::as_called`
/// says it, and word for word the expression the second index was made over.
pub const CREDITED: &str = "(CASE WHEN json_valid(data) AND coalesce(json_extract(data, '$.through'), '') <> '' THEN \
     (CASE WHEN json_extract(data, '$.decided') GLOB 'agent:?*' THEN json_extract(data, '$.decided') ELSE 'system' END) \
     ELSE coalesce(actor, 'system') END)";

/// The index of [`KEPT`], then when.
pub const BY_TABLE: &str = "record_history_kept";
/// The index of [`KEPT`], then [`CREDITED`], then when.
pub const BY_WHO: &str = "record_history_credited";

/// The most lines a window holds, and how many where nothing is said.
pub const MOST: usize = 200;
pub const USUAL: usize = 50;

/// What a window is held to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Held {
    /// Only what was done by this actor (`user:…`, `agent:…`, `system`).
    pub by: Option<String>,
    /// Only lines of these kinds ([`kinds::KINDS`]), a line of any of them;
    /// every line where none is said.
    pub kinds: Vec<String>,
    /// Only the lines of this record.
    pub record: Option<String>,
    /// Only what happened at or after this time.
    pub since: Option<i64>,
    /// Only what happened at or before this time.
    pub until: Option<i64>,
    /// Only what happened to a row at one of these places, where the
    /// table's rows are each held to theirs.
    pub placed: Option<Placed>,
}

/// Where a window begins: after the line at this time and number, newest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct After {
    pub ts: i64,
    pub seq: i64,
}

impl After {
    /// As it is handed out: `<ts>.<seq>`.
    pub fn said(&self) -> String {
        format!("{}.{}", self.ts, self.seq)
    }

    /// Read back from [`After::said`].
    pub fn read(said: &str) -> Result<After, String> {
        let wrong =
            || format!("`{said}` is no place in a history: give back the `next` a window was answered with");
        let (ts, seq) = said.split_once('.').ok_or_else(wrong)?;
        Ok(After { ts: ts.parse().map_err(|_| wrong())?, seq: seq.parse().map_err(|_| wrong())? })
    }
}

/// One line, as the feed hands it out.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Line {
    pub seq: i64,
    pub ts: i64,
    pub record: String,
    /// What the record is called now, where it still is and has a title.
    pub title: Option<String>,
    pub topic: String,
    /// The kind it is, the most exact that fits ([`kinds::kind_of`]).
    pub kind: &'static str,
    /// Whom it is credited to, as an actor ([`CREDITED`]).
    pub actor: String,
    /// Whom, by name, as the line has them.
    pub who: String,
    pub said: String,
    /// What the event said of itself, as the line keeps it.
    #[serde(skip)]
    pub data: Value,
}

/// A window of lines, and where the next begins: nothing where it is the last.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Window {
    pub lines: Vec<Line>,
    pub next: Option<String>,
}

/// The beginning of the ids of `collection`'s records, as [`KEPT`] says it.
pub fn kept_as(project: &str, collection: &str, documents: bool) -> String {
    match (collection, documents) {
        (_, true) => format!("{project}-{collection}:"),
        ("board", false) => format!("{project}-"),
        _ => format!("{project}-{collection}-"),
    }
}

/// The statement of a window and what it is bound with: the lines of the
/// table `kept`, newest first, as `held` says, after `after`.
pub fn statement(
    kept: &str,
    held: &Held,
    after: Option<After>,
    last: Option<&str>,
    limit: usize,
) -> (String, Vec<Sql>) {
    let index = match (&held.record, &held.by) {
        // A record's own lines are read by the history's key.
        (Some(_), _) => String::new(),
        (None, Some(_)) => format!(" INDEXED BY {BY_WHO}"),
        (None, None) => format!(" INDEXED BY {BY_TABLE}"),
    };
    let mut sql = format!(
        "SELECT seq, ts, record, topic, {CREDITED}, who, said, data, \
         (SELECT coalesce(json_extract(kept.data, '$.title'), json_extract(kept.data, '$.name')) \
          FROM records kept WHERE kept.id = record_history.record) \
         FROM record_history{index} WHERE {KEPT} = ?"
    );
    let mut bound: Vec<Sql> = vec![Sql::Text(kept.to_string())];
    if let Some(by) = &held.by {
        sql.push_str(&format!(" AND {CREDITED} = ?"));
        bound.push(Sql::Text(by.clone()));
    }
    if let Some(record) = &held.record {
        sql.push_str(" AND record = ?");
        bound.push(Sql::Text(record.clone()));
    }
    // A walk down the index from the newest, never a row value.
    let until = match (held.until, after) {
        (Some(until), Some(after)) => Some(until.min(after.ts)),
        (until, after) => until.or(after.map(|after| after.ts)),
    };
    if let Some(until) = until {
        sql.push_str(" AND ts <= ?");
        bound.push(Sql::Integer(until));
    }
    if let Some(since) = held.since {
        sql.push_str(" AND ts >= ?");
        bound.push(Sql::Integer(since));
    }
    if let Some(after) = after {
        sql.push_str(" AND NOT (ts = ? AND seq >= ?)");
        bound.extend([Sql::Integer(after.ts), Sql::Integer(after.seq)]);
    }
    let conditions: Vec<String> =
        held.kinds.iter().map(String::as_str).filter_map(kinds::condition).collect();
    if !conditions.is_empty() {
        let condition = conditions.join(" OR ");
        // `?last` is the one bound by name in what a kind says; bound here by place.
        let uses = condition.matches("?last").count();
        sql.push_str(&format!(" AND ({})", condition.replace("?last", "?")));
        bound.extend((0..uses).map(|_| last.map_or(Sql::Null, |last| Sql::Text(last.to_string()))));
    }
    if let Some(placed) = &held.placed {
        let (condition, places) = placed.condition("record_history.record");
        sql.push_str(&format!(" AND {condition}"));
        bound.extend(places);
    }
    sql.push_str(" ORDER BY ts DESC, seq DESC LIMIT ?");
    bound.push(Sql::Integer(limit as i64 + 1));
    (sql, bound)
}

/// A window of the lines of the table `kept`, read where they are kept.
/// `last` is the column a card is finished in, for a board.
pub fn read(
    connection: &Connection,
    kept: &str,
    held: &Held,
    after: Option<After>,
    last: Option<&str>,
    limit: usize,
) -> rusqlite::Result<Window> {
    let limit = limit.clamp(1, MOST);
    let (sql, bound) = statement(kept, held, after, last, limit);
    let mut statement = connection.prepare_cached(&sql)?;
    let mut lines: Vec<Line> = statement
        .query_map(params_from_iter(bound), |row| {
            let topic: String = row.get(3)?;
            let data: Value = serde_json::from_str(&row.get::<_, String>(7)?).unwrap_or(Value::Null);
            Ok(Line {
                seq: row.get(0)?,
                ts: row.get(1)?,
                record: row.get(2)?,
                title: row.get(8)?,
                kind: kinds::kind_of(&topic, &data, last),
                topic,
                actor: row.get(4)?,
                who: row.get(5)?,
                said: row.get(6)?,
                data,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    let next = (lines.len() > limit).then(|| {
        lines.truncate(limit);
        lines.last().map(|line| After { ts: line.ts, seq: line.seq }.said())
    });
    Ok(Window { lines, next: next.flatten() })
}
