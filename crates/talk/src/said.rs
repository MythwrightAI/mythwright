//! Writing a message: what may be said, what it is said under, and the
//! one write that makes it part of its channel and says it, with whoever
//! comes into the channel by saying it and whoever is told of it in their
//! box. And, for a message said once ever (`Place::once`), the mark that
//! it was, in the same write.

use journal::optional;
use kernel::{Error, Result, Source};
use rusqlite::params;
use serde_json::json;

use crate::attachments::Attachments;
use crate::channels::{
    Channel, Channels, MAX_BODY, Member, Message, Place, STORED, joined_of, kind_of, said_of,
};
use crate::kept::{Reader, no_message};

/// What a message said once ever is refused with where it was said: its
/// mark is there, and whoever asked reads which message it was by it.
pub const ONCE: &str = "it was said once already, and is not said again";

impl Channels {
    /// What a message of `channel` is said under, if it is under
    /// anything: looked for in that channel and nowhere else, so that a
    /// message of another channel is as much there as one that was never
    /// said.
    async fn within(&self, channel: &str, message: &str) -> Result<Option<String>> {
        let (of, lookup) = (channel.to_string(), message.to_string());
        let found: Option<Option<String>> = self
            .journal
            .db()
            .call(move |connection| {
                optional(connection.query_row(
                    "SELECT thread FROM messages WHERE id = ?1 AND channel = ?2",
                    [&lookup, &of],
                    |row| row.get(0),
                ))
            })
            .await?;
        found.ok_or_else(|| no_message(message))
    }

    pub(crate) async fn insert(
        &self,
        reader: &Reader,
        channel: &str,
        author: &str,
        author_name: &str,
        body: &str,
        place: Place<'_>,
    ) -> Result<Message> {
        reader.writing()?;
        let channel = self.get(reader, channel).await?;
        let body = Channels::may_say(body, place.attachments)?;
        // The message a thread hangs from, given any message of it: the
        // one it is under, or itself when it is under none. And what it
        // answers is a message of this channel too.
        let thread = match place.thread {
            Some(under) => Some(self.within(&channel.id, under).await?.unwrap_or_else(|| under.to_string())),
            None => None,
        };
        if let Some(answers) = place.reply_to {
            self.within(&channel.id, answers).await?;
        }
        let mark = crate::discussed::marked(place.mark)?;
        let message = Message {
            id: self.journal.new_id("msg"),
            channel: channel.id.clone(),
            author: author.to_string(),
            author_name: author_name.to_string(),
            body: body.to_string(),
            reply_to: place.reply_to.map(str::to_string),
            model: place.model.map(str::to_string),
            thread,
            replies: 0,
            attachments: Vec::new(),
            removed: Vec::new(),
            reactions: Vec::new(),
            decided: Vec::new(),
            said_by: place.said_by.cloned(),
            mark,
            about: place.about.filter(|about| !about.is_empty()).map(str::to_string),
            offers: place.offers.cloned(),
            vouched: place.vouched.cloned(),
            created: self.journal.now_ms(),
        };
        // Somebody who comes into the channel by what they say comes in
        // under the turn at changing who is in anything, as anybody
        // does: not as it is kept.
        let _turn = match channel.has(author) {
            false if kind_of(author) == "user" || place.answers => Some(self.memory.changing().await),
            _ => None,
        };
        let once = place.once.map(|(namespace, key)| (namespace.to_string(), key.to_string()));
        let said = self.saying(channel, message, place.attachments.to_vec(), (place.answers, once));
        self.journal.write(said).await?.0
    }

    /// What can be said: some words, or something attached, and no more
    /// words than a message holds.
    pub(crate) fn may_say<'a>(body: &'a str, attached: &[String]) -> Result<&'a str> {
        let body = body.trim();
        if body.is_empty() && attached.is_empty() {
            return Err(Error::invalid("a message needs some text, or something attached"));
        }
        if body.len() > MAX_BODY {
            return Err(Error::invalid("that message is too long; put it in a file and link to it"));
        }
        Attachments::may_carry(attached)?;
        Ok(body)
    }

    /// What writes `message` in `channel` and says it, in a write: what
    /// goes with it is made part of it, the message is written and it
    /// is said, with the lines it puts in anybody's box, as one write.
    /// If any of what goes with it cannot be part of it, or the channel
    /// is archived as the write finds it, nothing is written and nothing
    /// said, and the refusal is what the write gives; and stopped
    /// anywhere, a message that is there was said.
    ///
    /// **Whoever says something is in the channel.** A person comes into
    /// an open one by what they say, in this write; an agent says
    /// something only in one it is in, and is refused otherwise, but for
    /// its answer to what it was asked there (`answers`), by which it
    /// comes into an open one as a person does, to say what it is asked
    /// there. A bot, and what is said as the system, are as they were.
    pub(crate) fn saying(
        &self,
        channel: Channel,
        message: Message,
        attached: Vec<String>,
        (answers, once): (bool, Option<(String, String)>),
    ) -> impl FnOnce(&mut journal::Writing<'_>) -> rusqlite::Result<Result<Message>> + Send + 'static {
        let (naming, inbox) = (self.naming.get().cloned(), self.inbox.clone());
        move |writing| {
            // Said once ever: where its mark is there, it was said, and nothing is.
            if let Some((namespace, key)) = &once {
                let said: Option<String> = optional(writing.transaction().query_row(
                    "SELECT value FROM kv WHERE namespace = ?1 AND key = ?2",
                    [namespace, key],
                    |row| row.get(0),
                ))?;
                if said.is_some() {
                    return Ok(Err(Error::conflict(ONCE)));
                }
            }
            // To whom it is said is read in this write, before anything is
            // written: a channel kept, opened again or archived since it
            // was read above is as it is now.
            let channel = crate::door::as_it_is(writing.transaction(), channel)?;
            if channel.archived.is_some() {
                return Ok(Err(crate::archived::refused(&channel)));
            }
            let mut row = message;
            let comes = match crate::joined::comes_in(writing.transaction(), &channel, &row.author, answers)?
            {
                Ok(comes) => comes,
                Err(refused) => return Ok(Err(refused)),
            };
            let claimed =
                Attachments::claim_in(writing.transaction(), &attached, &row.channel, &row.author, &row.id)?;
            let Some(claimed) = claimed else { return Ok(Err(Attachments::not_theirs())) };
            row.attachments = claimed;
            // Last of what may refuse it: in from here, with what is said
            // of that before what they said.
            if let Some(listens) = comes {
                let member = Member {
                    actor: row.author.clone(),
                    name: row.author_name.clone(),
                    listens,
                    manages: false,
                };
                writing.transaction().execute(
                    "INSERT INTO channel_members (channel, member, name, joined, listens) VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![channel.id, member.actor, member.name, row.created, member.listens],
                )?;
                writing.say_here(
                    "channel.joined",
                    Source::actor(&member.actor),
                    joined_of(&channel, &member),
                )?;
            }
            writing.transaction().execute(
                &format!(
                    "INSERT INTO messages ({STORED}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)"
                ),
                params![
                    row.id,
                    row.channel,
                    row.author,
                    row.author_name,
                    row.body,
                    row.reply_to,
                    row.created,
                    row.model,
                    row.thread,
                    row.said_by.as_ref().map(|said| json!(said).to_string()),
                    row.mark,
                    row.about,
                    row.offers.as_ref().map(|offers| offers.to_string()),
                    row.vouched.as_ref().map(|vouched| json!(vouched).to_string())
                ],
            )?;
            if let Some((namespace, key)) = &once {
                writing.transaction().execute(
                    "INSERT INTO kv (namespace, key, value) VALUES (?1, ?2, ?3)",
                    params![namespace, key, json!(row.id).to_string()],
                )?;
            }
            let source = Source::actor(&row.author).taking(channel.takes(&[]).as_deref());
            writing.say_here("channel.message", source, said_of(&channel, &row))?;
            // Whoever it is for is told in their box, in this write: each
            // member of a conversation, and whoever it names.
            crate::inboxed::tell_of(writing, &inbox, naming.as_deref(), &channel, &row)?;
            Ok(Ok(row))
        }
    }
}
