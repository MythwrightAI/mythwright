//! The events that answer an operation, found by the operation they name.
//!
//! A wait that names an operation (`replies_to`) looks here first for an
//! answer said before it waited, in each journal it may hear, and then
//! follows from where it looked. The rows are kept by the database itself
//! from the events (the journal's last table step): written in the write
//! that keeps an event whose data says `replies_to`, and taken out in the
//! write that takes the event out. The journal knows no operation and no
//! runner: it only finds an event by the text it names.
//!
//! An event let go of for its age ([`Journal::prune_events`],
//! [`Journal::let_go_of`]) leaves its row said `gone`, for as long again
//! as events are kept, so that a wait that comes to it says its answer
//! expired rather than waiting for one that was said. One forgotten for
//! what it said ([`Journal::forget_events`]) takes its row with it.

use kernel::Result;
use serde_json::json;

use crate::Journal;

/// An event that answers an operation, as its row says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    pub seq: u64,
    pub ts: i64,
    /// When the event was let go of for its age, where it was: the row
    /// is then all there is of it.
    pub gone: Option<i64>,
}

impl Journal {
    /// The events of this journal that answer `operation`, numbered at or
    /// below `upto`, in the order they were said.
    pub async fn replies(&self, operation: &str, upto: u64) -> Result<Vec<Reply>> {
        let (operation, upto) = (operation.to_string(), i64::try_from(upto).unwrap_or(i64::MAX));
        self.inner
            .db
            .call(move |connection| {
                let mut statement = connection.prepare_cached(
                    "SELECT seq, ts, gone FROM replies WHERE operation = ?1 AND seq <= ?2 ORDER BY seq",
                )?;
                let rows = statement.query_map(rusqlite::params![operation, upto], |row| {
                    Ok(Reply { seq: row.get::<_, i64>(0)? as u64, ts: row.get(1)?, gone: row.get(2)? })
                })?;
                rows.collect::<rusqlite::Result<Vec<_>>>()
            })
            .await
    }
}

/// Takes out the rows said gone before `before`, which have been there as
/// long again as the events are kept; and says the rows of the events
/// numbered at or below `last` and said before `before` gone at `now`, as
/// those events are let go of for their age in this write.
pub(crate) fn expire_old(
    transaction: &rusqlite::Connection,
    (last, before): (i64, i64),
    now: i64,
) -> rusqlite::Result<()> {
    // Those said gone by an earlier round first: one said gone now stays until a later round.
    transaction.execute("DELETE FROM replies WHERE gone IS NOT NULL AND gone < ?1", [before])?;
    transaction.execute(
        "UPDATE replies SET gone = ?3 WHERE gone IS NULL AND seq <= ?1 AND ts < ?2",
        rusqlite::params![last, before, now],
    )?;
    Ok(())
}

/// Says the rows of the events `seqs` gone at `now`, as they are let go
/// of in this write.
pub(crate) fn expire(transaction: &rusqlite::Connection, seqs: &[i64], now: i64) -> rusqlite::Result<()> {
    transaction.execute(
        "UPDATE replies SET gone = ?2 WHERE gone IS NULL AND seq IN (SELECT value FROM json_each(?1))",
        rusqlite::params![json!(seqs).to_string(), now],
    )?;
    Ok(())
}
