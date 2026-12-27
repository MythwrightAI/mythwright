//! What somebody saved of what was said, to come back to (card 707): a
//! message a line of a list of their own, which the client reaches from
//! their inbox, each line opening the message in its thread.
//! A line of their inbox that is no message's is saved beside them as
//! itself (card 992, [`crate::savedlines`]), and listed with them.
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
use crate::savedlines::{SavedLine, Target, held, target};

/// The most one person keeps saved, messages and lines together.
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

/// One of somebody's list: a message saved, or a line of their box saved as itself.
#[derive(Clone, Debug, Serialize)]
#[serde(untagged)]
pub enum Listed {
    Message(Box<Saved>),
    Line(Box<SavedLine>),
}

impl Listed {
    /// The id it is saved by: the message's, or the line's.
    pub fn id(&self) -> &str {
        match self {
            Listed::Message(saved) => &saved.message.id,
            Listed::Line(saved) => &saved.line.line.id,
        }
    }

    /// When it was saved.
    pub fn added(&self) -> i64 {
        match self {
            Listed::Message(saved) => saved.added,
            Listed::Line(saved) => saved.added,
        }
    }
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
    /// A line of their box that is no message's is saved as itself
    /// ([`crate::savedlines`]); one of something said, as its message.
    pub async fn save(&self, id: &str, by: &Principal) -> Result<bool> {
        by.require(INBOX_WRITE)?;
        let owner = owner_of(by)?;
        let asked = id.trim();
        let id = match target(self, &owner, id).await? {
            Target::Line(line) => return self.save_line(owner, line, by).await,
            Target::Message(message) => message,
        };
        let reader = self.may_read_message(&id, by).await.map_err(|refused| {
            // Asked for by its line, which is not there for them either: the message is not named.
            match refused.kind == kernel::ErrorKind::NotFound && id != asked {
                true => crate::inbox::no_line(asked),
                false => refused,
            }
        })?;
        let message = self.message(&reader, &id).await?;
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
            if held(transaction, &owner)? >= MOST {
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
                "{MOST} are saved already, which is the most kept: unsave one before another is saved"
            ))
        })
    }

    /// Takes the message `id` off `by`'s own list, or the line `id` (one
    /// of something said by its message). Whether it was on it.
    pub async fn unsave(&self, id: &str, by: &Principal) -> Result<bool> {
        by.require(INBOX_WRITE)?;
        let owner = owner_of(by)?;
        let id = match target(self, &owner, id).await? {
            Target::Line(line) => return self.unsave_line(owner, line, by).await,
            Target::Message(message) => message,
        };
        // A line gone with what it opens, which the Trash may give back, is still taken off by its id.
        let (line, line_owner) = (id.clone(), owner.clone());
        let actor = by.actor();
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
        match wrote.await?.0 {
            true => Ok(true),
            false => self.unsave_line(line_owner, line, by).await,
        }
    }

    /// `by`'s own list, the latest saved first, of what they may read now,
    /// messages and lines ([`crate::savedlines`]) together: up to `limit`
    /// of it (at most [`WINDOW`]), after the one `before` names where that
    /// is said; the ids of every message and line on it they may read, so
    /// that whoever shows one knows it is saved; and whether there are
    /// more after the window.
    pub async fn saved(
        &self,
        by: &Principal,
        before: Option<&str>,
        limit: usize,
    ) -> Result<(Vec<Listed>, Vec<String>, bool)> {
        by.require(INBOX_READ)?;
        let owner = owner_of(by)?;
        let asked = owner.clone();
        let rows: Vec<(Message, i64)> = self
            .journal
            .db()
            .call(move |connection| {
                let mut statement = connection.prepare(&format!(
                    "SELECT {MESSAGE}, (SELECT added FROM saved_messages WHERE owner = ?1 AND message = messages.id) AS saved
                     FROM messages WHERE id IN (SELECT message FROM saved_messages WHERE owner = ?1)
                     ORDER BY saved DESC, rowid DESC"
                ))?;
                let rows = statement.query_map([&asked], |row| Ok((read_message(row)?, row.get(15)?)))?;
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
                let saved = Saved { message, added, channel_name, channel_title, conversation };
                shown.push(Listed::Message(Box::new(saved)));
            }
        }
        shown.extend(self.saved_lines(owner, by).await?.into_iter().map(|one| Listed::Line(Box::new(one))));
        // Each kind came the latest first; together, by when each was saved (a sort that keeps their order).
        shown.sort_by_key(|one| std::cmp::Reverse(one.added()));
        let ids = shown.iter().map(|one| one.id().to_string()).collect();
        let from =
            before.and_then(|before| shown.iter().position(|one| one.id() == before)).map_or(0, |at| at + 1);
        let window: Vec<Listed> = shown.into_iter().skip(from).collect();
        let more = window.len() > limit.clamp(1, WINDOW);
        let mut window: Vec<Listed> = window.into_iter().take(limit.clamp(1, WINDOW)).collect();
        let messages = window.iter_mut().filter_map(saved_message).map(|message| message.clone()).collect();
        let attached = self.with_attached(messages).await?;
        for (kept, message) in window.iter_mut().filter_map(saved_message).zip(attached) {
            *kept = message;
        }
        Ok((window, ids, more))
    }
}

/// The message of one of the list, where it is one.
fn saved_message(one: &mut Listed) -> Option<&mut Message> {
    match one {
        Listed::Message(saved) => Some(&mut saved.message),
        Listed::Line(_) => None,
    }
}
