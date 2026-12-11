//! Reactions on messages (card 1168): an emoji somebody puts on a message
//! of a channel they may read, counted by emoji with who put each, and
//! taken back by them.
//!
//! **Kept a row each**, beside the message: `message_reactions`, by the
//! message, the emoji ([`kernel::emoji`], one form whichever way it was
//! typed) and who reacted, with their name as it was and the channel it
//! goes into the Trash, comes back and goes for good with
//! (`crate::trashed`, `Channels::remove`). Read with the message wherever
//! it is read (`Message::reactions`), in the order each emoji was first
//! put, each with whoever put it in the order they did.
//!
//! **Who.** Whoever may read the message, as reading it takes, and holds
//! what writing in its channel takes or, to react and do nothing else,
//! `react`. An agent reacts as itself, credited to itself (decision 0024);
//! a key as its maker, as everything it says is. Nothing is put on a
//! message of an archived channel, and a message holds [`MOST`] emoji at
//! most.
//!
//! **One write.** Each change and what is said of it (`channel.reaction`)
//! are one write, said as anything of the channel is: to whoever may read
//! channels, and of one kept to its members to its members alone. Put on
//! again, or taken back where it is not there, nothing is written or said.

use std::collections::HashMap;

use kernel::{Error, Principal, Result, Source};
use rusqlite::params;
use serde::Serialize;
use serde_json::json;

use crate::channels::Channels;
use crate::kept::WRITE;

/// The most emoji, told apart, on one message.
pub const MOST: usize = 20;
/// What reacting and nothing else takes.
pub const REACT: &str = "react";

/// One emoji on a message, with whoever put it there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Reaction {
    pub emoji: String,
    pub by: Vec<Reactor>,
}

/// Somebody who reacted: as an actor, and by the name they had.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Reactor {
    pub actor: String,
    pub name: String,
}

/// Whether `by` reacts where writing takes `write`: refused in one sentence.
pub fn may_react(by: &Principal, write: &str) -> Result<()> {
    if by.can(write) || by.can(REACT) {
        return Ok(());
    }
    Err(Error::denied(format!(
        "reacting takes `{write}`, or `{REACT}` to react and nothing else; this holds neither"
    )))
}

/// The reactions on `message`, read in a write or out of one.
fn read(connection: &rusqlite::Connection, message: &str) -> rusqlite::Result<Vec<Reaction>> {
    let mut statement = connection.prepare_cached(
        "SELECT emoji, actor, name FROM message_reactions WHERE message = ?1 ORDER BY at, rowid",
    )?;
    let mut found: Vec<Reaction> = Vec::new();
    for row in statement.query_map([message], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))? {
        let (emoji, actor, name): (String, String, String) = row?;
        let reactor = Reactor { actor, name };
        match found.iter_mut().find(|one| one.emoji == emoji) {
            Some(one) => one.by.push(reactor),
            None => found.push(Reaction { emoji, by: vec![reactor] }),
        }
    }
    Ok(found)
}

impl Channels {
    /// The reactions on each of these messages, by message.
    pub(crate) async fn reactions_of(&self, messages: &[String]) -> Result<HashMap<String, Vec<Reaction>>> {
        if messages.is_empty() {
            return Ok(HashMap::new());
        }
        let messages = messages.to_vec();
        let found = move |connection: &mut rusqlite::Connection| {
            let mut found = HashMap::new();
            for message in messages {
                let reactions = read(connection, &message)?;
                if !reactions.is_empty() {
                    found.insert(message, reactions);
                }
            }
            Ok(found)
        };
        self.journal.db().call(found).await
    }

    /// Puts `emoji` on the message `id` as `by` (`on`), or takes theirs
    /// back: whether that changed anything, and the message's reactions now.
    pub async fn react(
        &self,
        id: &str,
        emoji: &str,
        on: bool,
        by: &Principal,
    ) -> Result<(bool, Vec<Reaction>)> {
        may_react(by, WRITE)?;
        let emoji = kernel::emoji::reacted(emoji).map_err(Error::invalid)?;
        let reader = self.may_read_message(id, by).await?;
        let message = self.message(&reader, id).await?;
        let channel = self.get(&reader, &message.channel).await?;
        let (actor, name, at) = (by.actor(), by.name.clone(), self.journal.now_ms());
        let mut data = json!({
            "id": message.id, "channel": channel.id, "name": channel.name, "emoji": emoji,
            "did": if on { "added" } else { "removed" }, "by": actor, "by_name": name,
        });
        for (key, said) in
            [("title", &channel.title), ("project", &channel.project), ("thread", &message.thread)]
        {
            if let Some(said) = said {
                data[key] = json!(said);
            }
        }
        let source = Source::actor(&actor).taking(channel.takes(&[]).as_deref());
        let wrote = self.journal.write(move |writing| {
            let channel = crate::door::as_it_is(writing.transaction(), channel)?;
            if channel.archived.is_some() {
                return Ok(Err(crate::archived::refused(&channel)));
            }
            let transaction = writing.transaction();
            let changed = match on {
                true => {
                    // One of the factory's own is put on while it has it, asked in this write (`emojis`).
                    if let Some(refused) = emojis::refused_in(transaction, &emoji)? {
                        return Ok(Err(refused));
                    }
                    let had = read(transaction, &message.id)?;
                    if had.len() >= MOST && !had.iter().any(|one| one.emoji == emoji) {
                        return Ok(Err(Error::conflict(format!(
                            "a message holds {MOST} emoji at most: add one of those it has instead"
                        ))));
                    }
                    transaction.execute(
                        "INSERT OR IGNORE INTO message_reactions (message, emoji, actor, name, channel, at)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                        params![message.id, emoji, actor, name, message.channel, at],
                    )?
                }
                false => transaction.execute(
                    "DELETE FROM message_reactions WHERE message = ?1 AND emoji = ?2 AND actor = ?3",
                    params![message.id, emoji, actor],
                )?,
            };
            if changed == 1 {
                writing.say_here("channel.reaction", source, data)?;
            }
            Ok(Ok((changed == 1, read(writing.transaction(), &message.id)?)))
        });
        wrote.await?.0
    }
}

/// A message somebody put an emoji on, as [`Channels::marked`] lists it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Marked {
    pub message: String,
    pub channel: String,
    /// The channel's name.
    pub name: String,
    /// When it was put there, in milliseconds since 1970.
    pub at: i64,
}

impl Channels {
    /// The messages `actor` put `emoji` on that `reader` may read, the
    /// oldest first: what an agent marked as at work and did not take off,
    /// found after a restart or in a loop (card 1177), by the index kept for
    /// it (`message_reactions_actor`).
    pub async fn marked(&self, actor: &str, emoji: &str, reader: &Principal) -> Result<Vec<Marked>> {
        let emoji = kernel::emoji::reacted(emoji).map_err(Error::invalid)?;
        let actor = actor.to_string();
        let found = move |connection: &mut rusqlite::Connection| {
            let mut statement = connection.prepare_cached(
                "SELECT r.message, r.channel, c.name, r.at FROM message_reactions r JOIN channels c ON c.id = r.channel
                 WHERE r.actor = ?1 AND r.emoji = ?2 ORDER BY r.at, r.rowid",
            )?;
            let rows = statement.query_map(params![actor, emoji], |row| {
                Ok(Marked { message: row.get(0)?, channel: row.get(1)?, name: row.get(2)?, at: row.get(3)? })
            })?;
            rows.collect::<rusqlite::Result<Vec<_>>>()
        };
        let all = self.journal.db().call(found).await?;
        // Each channel asked once whether the reader may read it: one they may not is as if it were not there.
        let mut readable: HashMap<String, bool> = HashMap::new();
        let mut shown = Vec::new();
        for one in all {
            let may = match readable.get(&one.channel) {
                Some(may) => *may,
                None => {
                    let may = self.found(&one.channel, reader).await.is_ok();
                    readable.insert(one.channel.clone(), may);
                    may
                }
            };
            if may {
                shown.push(one);
            }
        }
        Ok(shown)
    }
}

/// What a blueprint does to react (card 1177 builds an agent's ⏳ and 👍 on it): an emoji put on a message, or taken
/// back, as whoever the instance runs as, held to what reacting takes as anybody is.
pub(crate) fn register(registry: &mut runner::Registry, channels: &Channels) {
    use behaviour::ValueType as T;
    let spec = behaviour::ActionSpec::new("message.react", "Put an emoji on a message, or take it back.")
        .required("message", T::String, "the message, by its id")
        .required("emoji", T::String, "the emoji, as itself: 👍")
        .arg("off", T::Bool, "take it back, where it was put on")
        .capability(REACT)
        .output("changed", "whether it was not there and is now, or was there and is no longer")
        .output("reactions", "the message's reactions now, each emoji with who put it there")
        .idempotent();
    crate::actions::add(registry, channels, spec, |channels, cx, args| async move {
        let text = |key: &str| crate::actions::text(&args, key).unwrap_or_default();
        let off = args.get("off").and_then(serde_json::Value::as_bool).unwrap_or(false);
        let (changed, reactions) =
            channels.react(&text("message"), &text("emoji"), !off, cx.principal()).await?;
        Ok(json!({ "changed": changed, "reactions": reactions }))
    });
}
