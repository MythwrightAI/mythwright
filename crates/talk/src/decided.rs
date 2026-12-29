//! A question asked in a channel's message, answered where it is said (card
//! 1372): a `decide` block of a message's words, read as a page's is
//! (`kernel::topics::decide`: its choices, `asks:`, `who:`, `many:`, the
//! question above it and the id it is known by), made pressable in any
//! channel by whoever it asks.
//!
//! **Kept** as rows of `message_decided`, beside the message and never in
//! it, one an answer, numbered by block: a choice (or several where the
//! block says `many`), words of the answerer's own (a comment), or both.
//! The last choice is the block's answer; every row is its history, so an
//! answer changed keeps what it was. The rows go into the Trash with their
//! channel, come back with it and go for good with it, as a reaction does.
//!
//! **Who.** Whoever may read the message and write in its channel, of a
//! channel that is not archived, held first to whom the block is for, as a
//! page's question is (`decide::refused`): an agent never answers a block
//! for people, and answers one for `anyone` or `agents`; words with no choice
//! answer nothing, so an agent may reply under any question.
//!
//! **One write.** The row, `channel.decided` (heard as the message is) and
//! a `decided` line, `why` `message`, in the box of whoever asked: the
//! message's author, whoever the block `asks` and whoever said something on
//! the block before, never whoever answered, each that may read the channel
//! as things stand in that write. One line a block (`about`
//! `<message>#<block>`, opening the channel at the message), raised by each
//! answer, in the words a page's answer is said in.

use std::collections::HashMap;

use kernel::principal::covers;
use kernel::topics::decide::{self, Decide, Limits};
use kernel::{Error, Principal, PrincipalKind, Result, Source};
use rusqlite::params;
use serde_json::{Value, json};

use crate::channels::{Channels, Message};
use crate::inbox::{Kind, Tell};
use crate::kept::WRITE;

/// What is said of an answer.
pub const DECIDED: &str = "channel.decided";
/// What is said of the factory's settings of its questions changed (card 1479).
pub const TUNED: &str = "decide.tuned";
/// Where the factory's settings of its questions are kept: its journal's small durable state, as the search's are.
const SETTINGS: (&str, &str) = ("decide", "settings");
/// Why a line of an answer to a message's question is in somebody's box: a page's says `decided`.
pub const WHY: &str = "message";

/// The table step that lays them, at the end of the channels' list.
pub(crate) const STEP: &str = "
    CREATE TABLE message_decided (
        message TEXT NOT NULL,
        block TEXT NOT NULL,
        nth INTEGER NOT NULL,
        question TEXT NOT NULL,
        choice TEXT,
        comment TEXT,
        by TEXT NOT NULL,
        name TEXT NOT NULL,
        channel TEXT NOT NULL,
        at INTEGER NOT NULL,
        PRIMARY KEY (message, block, nth)
    );
    CREATE INDEX message_decided_channel ON message_decided (channel);
";

/// One answer as it is kept.
pub struct Answer {
    block: String,
    nth: i64,
    choice: Option<String>,
    comment: Option<String>,
    by: String,
    name: String,
    at: i64,
}

/// Whether a message's words may hold a question: read whole only where they may.
fn may_hold(body: &str) -> bool {
    body.contains(decide::DECIDE)
}

/// The answers kept of `message`, by block and in order.
fn read(connection: &rusqlite::Connection, message: &str) -> rusqlite::Result<Vec<Answer>> {
    let mut statement = connection.prepare_cached(
        "SELECT block, nth, choice, comment, by, name, at FROM message_decided WHERE message = ?1
         ORDER BY block, nth",
    )?;
    answers(&mut statement, message)
}

/// Reads the common columns of answers kept beside a message or a card.
pub fn answers(statement: &mut rusqlite::Statement<'_>, id: &str) -> rusqlite::Result<Vec<Answer>> {
    let rows = statement.query_map([id], |row| {
        Ok(Answer {
            block: row.get(0)?,
            nth: row.get(1)?,
            choice: row.get(2)?,
            comment: row.get(3)?,
            by: row.get(4)?,
            name: row.get(5)?,
            at: row.get(6)?,
        })
    })?;
    rows.collect()
}

/// Each block of a message or card as it is handed out, in the order it stands, with its answer and history, in the shape a
/// page's are (`topics::decided`): `{ "block", "question", "choices", "who", "asks", "many", "wrong", "answer",
/// "history" }`, an answer `{ "choice", "chosen", "by", "who", "at" }` or null, the history oldest first.
pub fn handed(blocks: &[Decide], kept: &[Answer]) -> Vec<Value> {
    blocks
        .iter()
        .map(|block| {
            let history: Vec<Value> = kept
                .iter()
                .filter(|one| one.block == block.id)
                .map(|one| {
                    json!({
                        "nth": one.nth, "choice": one.choice, "chosen": one.choice.as_deref().map(decide::chosen_of),
                        "comment": one.comment, "by": one.by, "who": one.name, "at": one.at,
                    })
                })
                .collect();
            // Its last choice, where every choice of it is still among the block's (its words may have changed).
            let answer = history.iter().rev().find(|one| one["choice"].is_string()).and_then(|one| {
                let chosen = block.still(one["choice"].as_str().unwrap_or_default())?;
                Some(json!({
                    "choice": one["choice"], "chosen": chosen, "by": one["by"], "who": one["who"], "at": one["at"],
                }))
            });
            json!({
                "block": block.id, "question": block.question, "choices": block.choices, "who": block.who,
                "asks": block.asks, "many": block.many, "wrong": block.wrong, "answer": answer, "history": history,
                "groups": groups_of(block),
            })
        })
        .collect()
}

/// A block's groups as they are handed out: `[{ "name", "choices" }]`, none where it puts its choices under none.
pub fn groups_of(block: &Decide) -> Value {
    block.groups.iter().map(|one| json!({ "name": one.name, "choices": one.choices })).collect()
}

impl Channels {
    /// What the factory says of its questions (`decide.most`, `decide.find_after`), as it is kept: a setting kept
    /// that this program cannot read is its default.
    pub async fn decide_limits(&self) -> Result<Limits> {
        Ok(self.decide_said().await?.map(|said| Limits::read(&said).unwrap_or_default()).unwrap_or_default())
    }

    async fn decide_said(&self) -> Result<Option<serde_json::Map<String, Value>>> {
        Ok(self.journal.kv_get(SETTINGS.0, SETTINGS.1).await?.and_then(|said| said.as_object().cloned()))
    }

    /// Changes the factory's settings of its questions (each by its name, `most` or `decide.most`; one given null
    /// goes back to its default), as `by`, who holds `admin`: checked, kept and said (`decide.tuned`) in one write.
    pub async fn decide_tune(
        &self,
        changes: serde_json::Map<String, Value>,
        by: &Principal,
    ) -> Result<Limits> {
        by.require("admin")?;
        let kept = self.decide_said().await?.unwrap_or_default();
        let now = Limits::changed(&kept, &changes).map_err(Error::invalid)?;
        let limits = Limits::read(&now).map_err(Error::invalid)?;
        let (value, source) = (Value::Object(now).to_string(), Source::actor(by.actor()));
        let data = json!({ "changed": changes, "most": limits.most, "find_after": limits.find_after,
            "group_after": limits.group_after, "by": by.actor() });
        self.journal
            .write(move |writing| {
                writing.transaction().execute(
                    "INSERT INTO kv (namespace, key, value) VALUES (?1, ?2, ?3)
                     ON CONFLICT (namespace, key) DO UPDATE SET value = excluded.value",
                    params![SETTINGS.0, SETTINGS.1, value],
                )?;
                writing.say(TUNED, source, data)
            })
            .await?;
        Ok(limits)
    }

    /// The questions of each of these messages that has any, with their answers, by message.
    pub(crate) async fn decided_of(&self, messages: &[Message]) -> Result<HashMap<String, Vec<Value>>> {
        if !messages.iter().any(|message| may_hold(&message.body)) {
            return Ok(HashMap::new());
        }
        let most = self.decide_limits().await?.most;
        let asked: Vec<(String, Vec<Decide>)> = messages
            .iter()
            .filter(|message| may_hold(&message.body))
            .map(|message| (message.id.clone(), decide::decides_within(&message.body, most)))
            .filter(|(_, blocks)| !blocks.is_empty())
            .collect();
        if asked.is_empty() {
            return Ok(HashMap::new());
        }
        let found = move |connection: &mut rusqlite::Connection| {
            let mut found = HashMap::new();
            for (message, blocks) in asked {
                let kept = read(connection, &message)?;
                found.insert(message, handed(&blocks, &kept));
            }
            Ok(found)
        };
        self.journal.db().call(found).await
    }

    /// Every question of the message `id`, in the order it stands, with its answer and history, as `by` may read the
    /// message: `{ "message", "channel", "blocks" }`.
    pub async fn questions(&self, id: &str, by: &Principal) -> Result<Value> {
        let reader = self.may_read_message(id, by).await?;
        let message = self.message(&reader, id).await?;
        Ok(json!({ "message": message.id, "channel": message.channel, "blocks": message.decided }))
    }

    /// Answers the question `block` of the message `id` as `by`: with `choice` (one of its choices, by its words or
    /// its number; several where it says `many`), `comment` (words of their own), or both. The message's questions
    /// as they are answered now, and the one answered: `{ "message", "channel", "block" }`.
    pub async fn answer(
        &self,
        id: &str,
        block: &str,
        choice: &[String],
        comment: Option<&str>,
        by: &Principal,
    ) -> Result<Value> {
        let comment = decide::asked(!choice.is_empty(), comment).map_err(Error::invalid)?;
        let reader = self.may_read_message(id, by).await?;
        let message = self.message(&reader, id).await?;
        let most = self.decide_limits().await?.most;
        let wanted = decide::decide_of_within(&message.body, block, most)
            .map_err(|why| Error::invalid(why.replace("the page has", "the message has")))?;
        if let Some(wrong) = &wanted.wrong {
            return Err(Error::invalid(format!("`{block}` cannot be answered as it is written: {wrong}.")));
        }
        // Whose question it is first: an agent is told it never answers for a person, whatever else it holds.
        let (person, agent) = (by.kind == PrincipalKind::User, by.kind == PrincipalKind::Agent);
        if let Some(why) = decide::refused(&wanted, person, agent, !choice.is_empty()) {
            return Err(Error::denied(why));
        }
        by.require(WRITE)?;
        let choice = match choice.is_empty() {
            true => None,
            false => Some(decide::kept_as(&wanted.chosen(choice).map_err(Error::invalid)?)),
        };
        let channel = self.get(&reader, &message.channel).await?;
        let told = self.told_of(&message, &wanted, by).await?;
        let (actor, name, at) = (by.actor(), by.name.clone(), self.journal.now_ms());
        let called = format!("#{}", channel.title.as_deref().unwrap_or(&channel.name));
        let says = decide::said(&name, choice.as_deref(), comment.as_deref(), &wanted.question, &called);
        let mut data = json!({
            "id": message.id, "channel": channel.id, "name": channel.name, "block": wanted.id,
            "question": wanted.question, "choice": choice, "comment": comment, "by": actor, "by_name": name,
        });
        for (key, said) in
            [("title", &channel.title), ("project", &channel.project), ("thread", &message.thread)]
        {
            if let Some(said) = said {
                data[key] = json!(said);
            }
        }
        let source = Source::actor(&actor).taking(channel.takes(&[]).as_deref());
        let (inbox, memory) = (self.inbox.clone(), self.memory.clone());
        let (question, asked_id) = (wanted.id.clone(), message.id.clone());
        let wrote = self.journal.write(move |writing| {
            let channel = crate::door::as_it_is(writing.transaction(), channel)?;
            if channel.archived.is_some() {
                return Ok(Err(crate::archived::refused(&channel)));
            }
            let transaction = writing.transaction();
            let nth: i64 = transaction.query_row(
                "SELECT coalesce(max(nth), 0) + 1 FROM message_decided WHERE message = ?1 AND block = ?2",
                params![asked_id, question],
                |row| row.get(0),
            )?;
            transaction.execute(
                "INSERT INTO message_decided (message, block, nth, question, choice, comment, by, name, channel, at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![asked_id, question, nth, data["question"].as_str(), choice, comment, actor, name, channel.id, at],
            )?;
            data["nth"] = json!(nth);
            writing.say_here(DECIDED, source, data)?;
            for owner in told {
                let held = inbox.held(writing.transaction(), &owner)?;
                let reads = memory.reads_as(channel.kept, channel.has(&owner), &owner, &held);
                if !reads || !covers(&held, crate::inbox::READ) {
                    continue;
                }
                let tell = Tell {
                    owner,
                    kind: Kind::Decided,
                    about: format!("{asked_id}#{question}"),
                    place: channel.id.clone(),
                    from: actor.clone(),
                    why: WHY.to_string(),
                    says: Some(says.clone()),
                    said_by: Some(format!("{asked_id}#{question}#{nth}")),
                    parts: None,
                    agent: None,
                    noticed: None,
                    project: None,
                };
                inbox.tell_in(writing, &tell, at)?;
            }
            Ok(Ok(()))
        });
        wrote.await?.0?;
        let now = self.message(&reader, id).await?;
        let answered = now.decided.iter().find(|one| one["block"] == block).cloned();
        Ok(json!({ "message": now.id, "channel": now.channel, "block": answered }))
    }

    /// Who is told of an answer to `block` of `message` by `by`: its author, whoever the block asks and whoever said
    /// something on it before, each that has a box, once, but whoever answered. A word that names nobody tells nobody:
    /// the answer is kept all the same. The words are not `by`'s, who is told nothing of whom they reach.
    async fn told_of(&self, message: &Message, block: &Decide, by: &Principal) -> Result<Vec<String>> {
        let (asked, id) = (message.id.clone(), block.id.clone());
        let said = self
            .journal
            .db()
            .call(move |connection| {
                let mut statement = connection.prepare_cached(
                    "SELECT by FROM message_decided WHERE message = ?1 AND block = ?2 GROUP BY by ORDER BY min(nth)",
                )?;
                let rows = statement.query_map([&asked, &id], |row| row.get::<_, String>(0))?;
                rows.collect::<rusqlite::Result<Vec<_>>>()
            })
            .await?;
        let mut told: Vec<String> = Vec::new();
        let named = block.asks.iter().cloned().chain(said);
        let mut owners = vec![message.author.clone()];
        for word in named {
            if let Ok(found) = self.whom_of_all(by, &[word]).await {
                owners.extend(found.told);
            }
        }
        for owner in owners {
            if owner != by.actor() && crate::inbox::owns(&owner) && !told.contains(&owner) {
                told.push(owner);
            }
        }
        Ok(told)
    }
}
