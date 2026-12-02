//! Somebody's bell: the lines of their box that are news
//! ([`crate::notices`]), read a window at a time, the latest first, and
//! read all at once. A line of it is read, made unread and put away by its
//! id as any line is ([`crate::Inbox`]); what is said of it is said as of
//! the box, with how many wait on the bell beside how many in the inbox.

use journal::optional;
use kernel::{Principal, Result};
use rusqlite::params;

use crate::channels::Channels;
use crate::inbox::{Inbox, LINE, Line, READ, WRITE, passed_over, read_line, unread_of};
use crate::inboxed::Shown;

/// The most lines a window of the bell holds.
pub const WINDOW: usize = 100;

impl Inbox {
    /// A window of `by`'s bell as they may read things now: at most
    /// `limit` lines not put away (with `all`, put away too), the latest told first, those told
    /// before the line `before` where that is said; and whether there are
    /// more after them. A line passed over is not among them.
    pub async fn notices(
        &self,
        by: &Principal,
        before: Option<&str>,
        limit: usize,
        all: bool,
    ) -> Result<(Vec<Line>, bool)> {
        by.require(READ)?;
        let (owner, held, memory) = (by.actor(), by.scopes.clone(), self.memory.clone());
        let (before, limit) = (before.map(str::to_string), limit.clamp(1, WINDOW));
        let window = self.journal.db().call(move |connection| {
            // Where the window begins: after the line it is asked to begin after, by when it was told.
            let from: Option<(i64, i64)> = match &before {
                Some(id) => optional(connection.query_row(
                    "SELECT raised, rowid FROM inbox WHERE id = ?1 AND owner = ?2",
                    params![id, owner],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                ))?,
                None => None,
            };
            let (raised, rowid) = from.unwrap_or((i64::MAX, i64::MAX));
            let mut statement = connection.prepare(&format!(
                "SELECT {LINE} FROM inbox WHERE owner = ?1 AND bell = 1 AND (?4 OR away IS NULL)
                 AND (raised < ?2 OR raised = ?2 AND rowid < ?3) ORDER BY raised DESC, rowid DESC"
            ))?;
            let (mut lines, mut more) = (Vec::new(), false);
            let mut rows = statement.query(params![owner, raised, rowid, all])?;
            while let Some(row) = rows.next()? {
                let line = read_line(row)?;
                if passed_over(connection, &memory, &owner, &held, std::slice::from_ref(&line.id))?.is_empty()
                {
                    if lines.len() == limit {
                        more = true;
                        break;
                    }
                    lines.push(line);
                }
            }
            Ok((lines, more))
        });
        window.await
    }

    /// How many lines wait unread on `by`'s bell, of those they are shown.
    pub async fn notices_unread(&self, by: &Principal) -> Result<u64> {
        by.require(READ)?;
        let (owner, held, memory) = (by.actor(), by.scopes.clone(), self.memory.clone());
        let waiting =
            self.journal.db().call(move |connection| unread_of(connection, &memory, &owner, &held, true));
        Ok(waiting.await?.len() as u64)
    }

    /// Says that `by` read every line of their bell they are shown: how
    /// many were unread until now; where none was, nothing is written or
    /// said.
    pub async fn read_notices(&self, by: &Principal) -> Result<usize> {
        by.require(WRITE)?;
        let (inbox, owner, held, now) = (self.clone(), by.actor(), by.scopes.clone(), self.journal.now_ms());
        let wrote = self.journal.write(move |writing| {
            let transaction = writing.transaction();
            let mut unread = transaction.prepare(
                "SELECT id FROM inbox WHERE owner = ?1 AND bell = 1 AND read IS NULL ORDER BY rowid",
            )?;
            let lines: Vec<String> =
                unread.query_map([&owner], |row| row.get(0))?.collect::<rusqlite::Result<_>>()?;
            let over = passed_over(transaction, &inbox.memory, &owner, &held, &lines)?;
            let lines: Vec<String> = lines.into_iter().filter(|id| !over.contains(id)).collect();
            let mut mark = transaction.prepare("UPDATE inbox SET read = ?2 WHERE id = ?1")?;
            for id in &lines {
                mark.execute(params![id, now])?;
            }
            if !lines.is_empty() {
                inbox.said_of(writing, "inbox.read", &owner, &lines, None)?;
            }
            Ok(lines.len())
        });
        Ok(wrote.await?.0)
    }
}

impl Channels {
    /// A window of `by`'s bell as they are shown it ([`Inbox::notices`]),
    /// each line of something said with the message as they may read it
    /// now, how many wait unread there, and whether there are more.
    pub async fn notices_of(
        &self,
        by: &Principal,
        before: Option<&str>,
        limit: usize,
        all: bool,
    ) -> Result<(Vec<Shown>, u64, bool)> {
        let (lines, more) = self.inbox.notices(by, before, limit, all).await?;
        let unread = self.inbox.notices_unread(by).await?;
        Ok((self.shown_to(by, lines).await?, unread, more))
    }
}
