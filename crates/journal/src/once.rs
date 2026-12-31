//! An event said once for something that may come again.
//!
//! What is sent from outside may be sent twice: by whoever did not hear
//! the answer, or by somebody who saw it pass and still holds a copy. So
//! what was taken is kept beside the event it was said as, in the one
//! write ([`Journal::emit_once`]): a daemon gone at any instant keeps both
//! or neither, and what comes again after it was started is known.
//!
//! It is kept until the moment it would not be taken anyway (`until`),
//! which whoever takes it says, and for no other reason let go: neither
//! for how many were taken after it nor for what is said of its sender
//! meanwhile. What is past its moment goes as the next is taken, and once
//! an hour ([`crate::housekept`]).

use kernel::{Result, Source};
use rusqlite::params;
use serde_json::Value;

use crate::{Journal, Prepared};

/// What an event is said once for.
#[derive(Clone, Debug)]
pub struct Once {
    /// Whose it is: a word for the kind of sender and its name.
    pub of: String,
    /// What tells it from everything else of theirs.
    pub what: String,
    /// The last moment it could be taken, on the journal's clock.
    pub until: i64,
}

/// What became of something said once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Taken {
    /// The number of the event it was said as.
    pub seq: u64,
    /// It had been taken before, and nothing was said now.
    pub again: bool,
}

impl Journal {
    /// Says an event as [`Journal::emit`] does, in whichever journal keeps
    /// it, and keeps in the same write that `once` was taken; or says
    /// nothing, where it was. Asked twice at once, it is said once: the
    /// two are one after the other on the database's thread.
    pub async fn emit_once(&self, topic: &str, source: Source, data: Value, once: Once) -> Result<Taken> {
        // What is said of a project may be kept in a journal of its own,
        // and whose it is may have changed since it was first taken: its
        // project was given a journal (`moved`), or its sender another
        // project or none. So every other journal is asked first.
        let own = self.said_in(topic, &data);
        let keeps = own.as_ref().unwrap_or(self);
        for journal in self.every().iter().filter(|journal| journal.name() != keeps.name()) {
            if let Some(seq) = journal.taken_once(&once).await? {
                return Ok(Taken { seq, again: true });
            }
        }
        let (topic, now) = (topic.to_string(), self.now_ms());
        let wrote = keeps.write(move |writing| {
            let_go(writing.transaction(), now)?;
            if let Some(seq) = kept(writing.transaction(), &once)? {
                return Ok(Taken { seq, again: true });
            }
            let seq = writing.say(&topic, source, data)?;
            writing.transaction().execute_kept(
                "INSERT INTO taken_once (of, what, until, seq) VALUES (?1, ?2, ?3, ?4)",
                params![once.of, once.what, once.until, seq as i64],
            )?;
            Ok(Taken { seq, again: false })
        });
        Ok(wrote.await?.0)
    }

    /// The number of the event `once` was said as, where this journal
    /// keeps that it was.
    async fn taken_once(&self, once: &Once) -> Result<Option<u64>> {
        let once = once.clone();
        self.db().call(move |connection| kept(connection, &once)).await
    }

    /// Lets go of what could not be taken any more anyway.
    pub(crate) async fn let_go_of_taken(&self) -> Result<()> {
        let now = self.now_ms();
        self.db().call(move |connection| let_go(connection, now)).await
    }
}

fn kept(connection: &rusqlite::Connection, once: &Once) -> rusqlite::Result<Option<u64>> {
    crate::optional(connection.query_row_kept(
        "SELECT seq FROM taken_once WHERE of = ?1 AND what = ?2",
        params![once.of, once.what],
        |row| row.get::<_, i64>(0),
    ))
    .map(|seq| seq.map(|seq| seq as u64))
}

fn let_go(connection: &rusqlite::Connection, now: i64) -> rusqlite::Result<()> {
    connection.execute_kept("DELETE FROM taken_once WHERE until < ?1", [now]).map(|_| ())
}
