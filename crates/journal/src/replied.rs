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
//! as events are kept, with what of the event says who may hear it
//! ([`Gone`]): a wait that could have heard the event says its answer
//! expired rather than waiting for one that was said, and any other
//! passes it over. One forgotten for what it said
//! ([`Journal::forget_events`]) takes its row with it.
//!
//! A row and its event are read in one statement ([`Journal::answers`]),
//! so that what is let go of between two reads is never taken for a row
//! whose event was lost.

use kernel::{Event, Result, Source};
use serde_json::{Value, json};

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

    /// The same, each with its event read in the same statement: the
    /// event where it is there, or what the row kept of it where it was
    /// let go of for its age. A row with neither is this journal at odds
    /// with itself, and nothing a prune or a forgetting under way leaves.
    pub async fn answers(&self, operation: &str, upto: u64) -> Result<Vec<Answer>> {
        let (operation, upto) = (operation.to_string(), i64::try_from(upto).unwrap_or(i64::MAX));
        self.inner
            .db
            .call(move |connection| {
                let mut statement = connection.prepare_cached(
                    "SELECT r.seq, r.ts, r.gone, r.topic, r.project, r.instance, r.takes,
                            e.seq, e.ts, e.topic, e.device, e.instance, e.run, e.step, e.actor, e.data, e.takes, e.sender,
                            e.operation
                     FROM replies r LEFT JOIN events e ON e.seq = r.seq
                     WHERE r.operation = ?1 AND r.seq <= ?2 ORDER BY r.seq",
                )?;
                let rows = statement.query_map(rusqlite::params![operation, upto], |row| {
                    let event = match row.get::<_, Option<i64>>(7)? {
                        None => None,
                        Some(seq) => Some(Event {
                            seq: seq as u64,
                            ts: row.get(8)?,
                            topic: row.get(9)?,
                            source: Source {
                                device: row.get(10)?,
                                instance: row.get(11)?,
                                run: row.get(12)?,
                                step: row.get(13)?,
                                actor: row.get(14)?,
                                takes: row.get(16)?,
                                from: row.get(17)?,
                                operation: row.get(18)?,
                            },
                            data: serde_json::from_str(&row.get::<_, String>(15)?).unwrap_or(Value::Null),
                        }),
                    };
                    let gone = match row.get::<_, Option<i64>>(2)? {
                        None => None,
                        Some(at) => Some(Gone {
                            at,
                            topic: row.get(3)?,
                            project: row.get(4)?,
                            instance: row.get(5)?,
                            takes: row.get(6)?,
                        }),
                    };
                    Ok(Answer { seq: row.get::<_, i64>(0)? as u64, ts: row.get(1)?, event, gone })
                })?;
                rows.collect::<rusqlite::Result<Vec<_>>>()
            })
            .await
    }
}

/// An event that answers an operation, read with its row ([`Journal::answers`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    pub seq: u64,
    pub ts: i64,
    /// The event, where it is there.
    pub event: Option<Event>,
    /// What the row kept of the event, where it was let go of for its age.
    pub gone: Option<Gone>,
}

/// What a row keeps of an event let go of for its age: what says who may
/// hear it, so that a wait that would not have been handed the event is
/// not ended by its row either.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gone {
    /// When it was let go of.
    pub at: i64,
    pub topic: Option<String>,
    /// The project its data named, where it named one as a text.
    pub project: Option<String>,
    /// The process that said it.
    pub instance: Option<String>,
    /// What hearing it took, besides its topic.
    pub takes: Option<String>,
}

impl Gone {
    /// The event as far as the row tells it: enough to ask whether a wait
    /// would have been handed it, and nothing it said beside.
    pub fn as_told(&self, seq: u64, ts: i64) -> Option<Event> {
        let topic = self.topic.clone()?;
        let data = match &self.project {
            Some(project) => json!({ "project": project }),
            None => json!({}),
        };
        let source =
            Source { instance: self.instance.clone(), takes: self.takes.clone(), ..Source::default() };
        Some(Event { seq, ts, topic, source, data })
    }
}

/// What of an event says who may hear it, written onto its row as it is said gone.
const KEPT: &str = "topic = events.topic, project = CASE json_type(events.data, '$.project') WHEN 'text' \
                    THEN json_extract(events.data, '$.project') END, instance = events.instance, takes = events.takes";

/// Takes out the rows said gone before `before`, which have been there as
/// long again as the events are kept; and says the rows of the events
/// numbered at or below `last` and said before `before` gone at `now`, with
/// what of each event says who may hear it, as those events are let go of
/// for their age in this write.
pub(crate) fn expire_old(
    transaction: &rusqlite::Connection,
    (last, before): (i64, i64),
    now: i64,
) -> rusqlite::Result<()> {
    // Those said gone by an earlier round first: one said gone now stays until a later round.
    transaction.execute("DELETE FROM replies WHERE gone IS NOT NULL AND gone < ?1", [before])?;
    transaction.execute(
        &format!(
            "UPDATE replies SET gone = ?3, {KEPT} FROM events
             WHERE events.seq = replies.seq AND replies.gone IS NULL AND replies.seq <= ?1 AND replies.ts < ?2"
        ),
        rusqlite::params![last, before, now],
    )?;
    Ok(())
}

/// Says the rows of the events `seqs` gone at `now`, with what of each
/// event says who may hear it, as they are let go of in this write.
pub(crate) fn expire(transaction: &rusqlite::Connection, seqs: &[i64], now: i64) -> rusqlite::Result<()> {
    transaction.execute(
        &format!(
            "UPDATE replies SET gone = ?2, {KEPT} FROM events
             WHERE events.seq = replies.seq AND replies.gone IS NULL
               AND replies.seq IN (SELECT value FROM json_each(?1))"
        ),
        rusqlite::params![json!(seqs).to_string(), now],
    )?;
    Ok(())
}
