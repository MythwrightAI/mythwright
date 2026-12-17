//! What people said in a channel after a moment or a message (`channel.said`, card 1487): every message of the
//! channel, in it or in a thread of it, oldest first, said by a person (`user:…`), for a process that hands what was
//! said to its agent to judge before it goes on (`std/guided-step`). Read by the leave it is handed ([`Reader`]).

use journal::optional;
use kernel::Result;
use rusqlite::params;

use crate::channels::{Channels, Message};
use crate::kept::Reader;
use crate::reading::{MESSAGE, read_message};

/// The most messages read at once: what is said in one step of a process, which is never this many.
pub const MOST: usize = 200;

impl Channels {
    /// What people said in `channel` after the message `after`, where one is named, and otherwise from `since` (a
    /// moment, in milliseconds) on, oldest first: in the channel and in its threads, at most [`MOST`].
    pub async fn said_by_people(
        &self,
        reader: &Reader,
        channel: &str,
        after: Option<&str>,
        since: i64,
    ) -> Result<Vec<Message>> {
        let channel = self.get(reader, channel).await?;
        let (id, after) = (channel.id, after.map(str::to_string));
        self.journal
            .db()
            .call(move |connection| {
                let from: Option<i64> = match &after {
                    Some(after) => optional(connection.query_row(
                        "SELECT rowid FROM messages WHERE id = ?1 AND channel = ?2",
                        [after, &id],
                        |row| row.get(0),
                    ))?,
                    None => None,
                };
                let mut statement = connection.prepare(&format!(
                    "SELECT {MESSAGE} FROM messages
                     WHERE channel = ?1 AND author LIKE 'user:%' AND (CASE WHEN ?2 IS NULL THEN created >= ?3 ELSE rowid > ?2 END)
                     ORDER BY rowid LIMIT {MOST}"
                ))?;
                let rows = statement.query_map(params![id, from, since], read_message)?;
                rows.collect()
            })
            .await
    }
}
