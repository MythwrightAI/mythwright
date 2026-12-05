//! What somebody saved of what was said, to come back to (card 707): a
//! message a line of a list of their own, which the client reaches from
//! their inbox and their bell, each line opening the message in its thread.
//!
//! **Whose.** A person's alone. The list of a request is always the
//! asker's (`Principal::actor`, which for a key is its maker's), never
//! one named in what is asked. Saving takes `inbox:write` and reading the
//! message (one whoever asks may not read is no message to them), and
//! listing takes `inbox:read`: the list is reached as the inbox is, and a
//! key that was given neither reads or changes none of it. Unsaving takes
//! `inbox:write` alone, so that what is no longer shown can still be
//! taken off the list by whoever put it there. An agent and a device keep
//! none.
//!
//! **Kept with the channel.** A row of `saved_messages` (who, the message, the
//! channel it was said in, when), the factory's own: taken into the Trash
//! with the channel, given back with it, gone with it for good
//! (`crate::trashed`, `Channels::remove`), and kept in a copy of the
//! factory as its other tables are.
//!
//! **Never shown what is not read.** The list holds only what its owner
//! may read as they ask: a message of a channel kept from them now (they
//! left it, it was kept to its members without them) is passed over, not
//! listed, counted or said to be there, and comes back when they may read
//! it again. Its row stays meanwhile.
//!
//! **One write.** Each change and what is said of it (`inbox.saved`) are
//! one write, said to the owner alone (`member:own:<actor>`), with the ids
//! of the message and its channel and nothing it says. Saved again, or
//! unsaved where it is not saved, it writes nothing and says nothing.

use std::collections::HashMap;

use kernel::principal::own;
use kernel::{Error, Principal, Result, Source};
use rusqlite::params;
use serde::Serialize;
use serde_json::json;

use crate::channels::{Channels, Message};
use crate::inbox::{READ as INBOX_READ, WRITE as INBOX_WRITE};
use crate::kept::READ;
use crate::reading::{MESSAGE, read_message};

/// The most messages one person keeps saved.
pub const MOST: usize = 1000;
/// The most lines of the list handed out at once.
pub const WINDOW: usize = 100;

/// A message somebody saved, as they may read it now.
#[derive(Clone, Debug, Serialize)]
pub struct Saved {
    pub message: Message,
    /// When it was saved, in milliseconds.
    pub added: i64,
    /// The channel it was said in: its name (for one kept to its members, its own id), and its title where it has one.
    pub channel_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_title: Option<String>,
    /// Whether that channel is a conversation.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub conversation: bool,
}

/// What `by`'s list is kept under: a person's actor, or a sentence saying there is none.
fn owner_of(by: &Principal) -> Result<String> {
    let actor = by.actor();
    match actor.starts_with("user:") {
        true => Ok(actor),
        false => Err(Error::invalid(
            "What is saved is kept with a person's account, and an agent or a device has none: sign in as a person.",
        )),
    }
}

impl Channels {
    /// Saves the message `id` to `by`'s own list, where they may read it.
    /// Whether it was not saved and is now.
    pub async fn save(&self, id: &str, by: &Principal) -> Result<bool> {
        by.require(INBOX_WRITE)?;
        let owner = owner_of(by)?;
        let reader = self.may_read_message(id, by).await?;
        let message = self.message(&reader, id).await?;
        let (actor, now) = (by.actor(), self.journal.now_ms());
        let wrote = self.journal.write(move |writing| {
            let transaction = writing.transaction();
            let there: i64 = transaction.query_row(
                "SELECT COUNT(*) FROM saved_messages WHERE owner = ?1 AND message = ?2",
                params![owner, message.id],
                |row| row.get(0),
            )?;
            if there > 0 {
                return Ok(Some(false));
            }
            let held: i64 = transaction.query_row(
                "SELECT COUNT(*) FROM saved_messages WHERE owner = ?1",
                [&owner],
                |row| row.get(0),
            )?;
            if held as usize >= MOST {
                return Ok(None);
            }
            transaction.execute(
                "INSERT INTO saved_messages (owner, message, channel, added) VALUES (?1, ?2, ?3, ?4)",
                params![owner, message.id, message.channel, now],
            )?;
            let said =
                json!({ "owner": owner, "message": message.id, "channel": message.channel, "saved": true });
            writing.say_here("inbox.saved", Source::actor(actor).taking(Some(&own(&owner))), said)?;
            Ok(Some(true))
        });
        wrote.await?.0.ok_or_else(|| {
            Error::conflict(format!(
                "{MOST} messages are saved already, which is the most kept: unsave one before another is saved"
            ))
        })
    }

    /// Takes the message `id` off `by`'s own list. Whether it was on it.
    pub async fn unsave(&self, id: &str, by: &Principal) -> Result<bool> {
        by.require(INBOX_WRITE)?;
        let owner = owner_of(by)?;
        let (actor, id) = (by.actor(), id.trim().to_string());
        let wrote = self.journal.write(move |writing| {
            let transaction = writing.transaction();
            let channel: Option<String> = journal::optional(transaction.query_row(
                "SELECT channel FROM saved_messages WHERE owner = ?1 AND message = ?2",
                params![owner, id],
                |row| row.get(0),
            ))?;
            let Some(channel) = channel else { return Ok(false) };
            transaction.execute(
                "DELETE FROM saved_messages WHERE owner = ?1 AND message = ?2",
                params![owner, id],
            )?;
            let said = json!({ "owner": owner, "message": id, "channel": channel, "saved": false });
            writing.say_here("inbox.saved", Source::actor(actor).taking(Some(&own(&owner))), said)?;
            Ok(true)
        });
        Ok(wrote.await?.0)
    }

    /// `by`'s own list, the latest saved first, of what they may read now:
    /// up to `limit` of it (at most [`WINDOW`]), after the line of the
    /// message `before` where that is said; the ids of every message on it
    /// they may read, so that whoever shows a message knows it is saved;
    /// and whether there are more after the window.
    pub async fn saved(
        &self,
        by: &Principal,
        before: Option<&str>,
        limit: usize,
    ) -> Result<(Vec<Saved>, Vec<String>, bool)> {
        by.require(INBOX_READ)?;
        let owner = owner_of(by)?;
        let rows: Vec<(Message, i64)> = self
            .journal
            .db()
            .call(move |connection| {
                let mut statement = connection.prepare(&format!(
                    "SELECT {MESSAGE}, (SELECT added FROM saved_messages WHERE owner = ?1 AND message = messages.id) AS saved
                     FROM messages WHERE id IN (SELECT message FROM saved_messages WHERE owner = ?1)
                     ORDER BY saved DESC, rowid DESC"
                ))?;
                let rows = statement.query_map([&owner], |row| Ok((read_message(row)?, row.get(13)?)))?;
                rows.collect()
            })
            .await?;
        // Each channel asked once, as the one asking may read it now: one kept from them is passed over.
        let mut channels = HashMap::new();
        let mut shown = Vec::new();
        for (message, added) in rows {
            if !channels.contains_key(&message.channel) {
                let found = match by.can(READ) {
                    true => self.found(&message.channel, by).await.ok(),
                    false => None,
                };
                channels.insert(message.channel.clone(), found);
            }
            if let Some(Some(channel)) = channels.get(&message.channel) {
                let (channel_name, channel_title) = (channel.name.clone(), channel.title.clone());
                let conversation = channel.conversation;
                shown.push(Saved { message, added, channel_name, channel_title, conversation });
            }
        }
        let ids = shown.iter().map(|one| one.message.id.clone()).collect();
        let from = before
            .and_then(|before| shown.iter().position(|one| one.message.id == before))
            .map_or(0, |at| at + 1);
        let window: Vec<Saved> = shown.into_iter().skip(from).collect();
        let more = window.len() > limit.clamp(1, WINDOW);
        let mut window: Vec<Saved> = window.into_iter().take(limit.clamp(1, WINDOW)).collect();
        let attached = self.with_attached(window.iter().map(|one| one.message.clone()).collect()).await?;
        for (one, message) in window.iter_mut().zip(attached) {
            one.message = message;
        }
        Ok((window, ids, more))
    }
}
