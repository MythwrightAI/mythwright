//! A page's questions answered where they are written (card 1237): the
//! `decide` blocks of a page (`kernel::topics::decide`), each answered with a
//! choice, a comment or both, kept beside the page and never in it.
//!
//! **Kept** as rows of `topic_decided`, the keeper's own table in the
//! factory's journal, one an answer, numbered by block: the last choice of a
//! block is its answer, and every row is its history, so an answer changed
//! keeps what it was. Nothing is written into the page's Markdown: an answer
//! is no edit of the page, races nobody writing it, and makes no revision.
//!
//! **Who.** Whoever may say something on the page answers it: reading it, and
//! `records:write` with what changing its table takes, as a comment on its
//! words takes. A block answered by `people` (the usual) is never answered by
//! an agent, whatever it holds: agents do not act as people. One that says
//! `agents` is answered by agents alone, and `anyone` by both. A comment with
//! no choice answers nothing, so a person or an agent says one under any
//! question (card 1290): an agent a block asks replies there, kept in its
//! history as the agent's, and still never chooses for a person. A block that
//! is not written right (`wrong`) is answered by nobody until it is.
//!
//! **One write.** The row, `topic.decided` and a line in the inbox of each
//! who is told are one write of the factory's journal. Told are the page's
//! maker, whoever the block `asks` and whoever said something on the block
//! before (so whoever asked under it hears a reply), each where they have an
//! inbox and may read the page as things stand in that write, never whoever answered: one
//! line a block (`about` `<page>#<block>`), raised by each answer, its words
//! saying who chose what on which question of which page.

use kernel::principal::covers;
use kernel::topics::decide::{self, Decide, LONGEST_COMMENT};
use kernel::{Error, Principal, PrincipalKind, Result, Source};
use serde_json::{Value, json};
use studio::Record;
use studio::inbox::{Kind, Tell};
use studio::models::Topic;

use crate::Topics;

/// What is said of an answer.
pub const DECIDED: &str = "topic.decided";
/// Why a line of an answer is in somebody's box.
const WHY: &str = "decided";

/// One answer as it is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Answer {
    block: String,
    nth: i64,
    choice: Option<String>,
    comment: Option<String>,
    by: String,
    at: i64,
}

impl Topics {
    /// Every `decide` block of the page `named`, in the order it stands, with its answer and history, as `by` may
    /// read the page: `{ "page", "blocks": [{ "block", "question", "choices", "who", "asks", "wrong", "answer",
    /// "history" }] }`, an answer `{ "choice", "by", "who", "at" }` or null, and the history oldest first.
    pub async fn decided(&self, named: &str, by: &Principal) -> Result<Value> {
        let record = self.page(named, by).await?;
        let blocks = decide::decides(&Topic::read(&record.data).body);
        let page = record.id.clone();
        let kept = self
            .journal
            .db()
            .call(move |connection| {
                let mut statement = connection.prepare_cached(
                    "SELECT block, nth, choice, comment, by, at FROM topic_decided WHERE topic = ?1
                     ORDER BY block, nth",
                )?;
                let rows = statement.query_map([&page], |row| {
                    Ok(Answer {
                        block: row.get(0)?,
                        nth: row.get(1)?,
                        choice: row.get(2)?,
                        comment: row.get(3)?,
                        by: row.get(4)?,
                        at: row.get(5)?,
                    })
                })?;
                rows.collect::<rusqlite::Result<Vec<_>>>()
            })
            .await?;
        let mut said = Vec::new();
        for block in &blocks {
            let history: Vec<&Answer> = kept.iter().filter(|one| one.block == block.id).collect();
            said.push(self.block_said(block, &history).await);
        }
        Ok(json!({ "page": record.id, "blocks": said }))
    }

    /// Answers the block `block` of the page `named` as `by`: with `choice` (one of its choices, by its words or its
    /// number), `comment`, or both. Answers the block as it stands now, as [`Topics::decided`] says it.
    pub async fn decide(
        &self,
        named: &str,
        block: &str,
        choice: Option<&str>,
        comment: Option<&str>,
        by: &Principal,
    ) -> Result<Value> {
        let comment = comment.map(str::trim).filter(|comment| !comment.is_empty());
        if choice.is_none() && comment.is_none() {
            return Err(Error::invalid("Say a `choice`, a `comment`, or both."));
        }
        if comment.is_some_and(|comment| comment.chars().count() > LONGEST_COMMENT) {
            return Err(Error::invalid(format!(
                "A comment on a question is {LONGEST_COMMENT} characters at most."
            )));
        }
        let found = self.page(named, by).await?;
        crate::not_a_part(&found)?;
        let (table, record) = self.studio.collections.record(&found.id).await?;
        let title = Topic::read(&record.data).title;
        let wanted = decide::decide_of(&Topic::read(&record.data).body, block).map_err(Error::invalid)?;
        if let Some(wrong) = &wanted.wrong {
            return Err(Error::invalid(format!("`{block}` cannot be answered as it is written: {wrong}.")));
        }
        // Whose question it is first: an agent is told it never answers for a person, whatever else it holds. A
        // comment with no choice is no answer: whoever is asked may reply under the question (card 1290).
        answerable(&wanted, by, choice.is_some())?;
        by.require("records:write")?;
        table.may_change(by)?;
        let choice = choice.map(|asked| wanted.choice(asked)).transpose().map_err(Error::invalid)?;
        let told = self.told_of(&record, &wanted, by).await?;
        let takes = table.reading();
        let (page, actor, at) = (record.id.clone(), by.actor(), self.journal.now_ms());
        let says = decide::said(&by.name, choice.as_deref(), comment, &wanted.question, &title);
        let mut data = crate::revised::about_of(&record);
        data["by"] = json!(actor);
        data["block"] = json!(wanted.id);
        data["question"] = json!(wanted.question);
        data["choice"] = json!(choice);
        data["comment"] = json!(comment);
        let source = Source::actor(actor.clone()).taking(table.reads.as_deref());
        let inbox = self.studio.channels.inbox.clone();
        let (id, question, comment) =
            (wanted.id.clone(), wanted.question.clone(), comment.map(str::to_string));
        self.journal
            .write(move |writing| {
                let transaction = writing.transaction();
                let nth: i64 = transaction.query_row(
                    "SELECT coalesce(max(nth), 0) + 1 FROM topic_decided WHERE topic = ?1 AND block = ?2",
                    rusqlite::params![page, id],
                    |row| row.get(0),
                )?;
                transaction.execute(
                    "INSERT INTO topic_decided (topic, block, nth, question, choice, comment, by, at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    rusqlite::params![page, id, nth, question, choice, comment, actor, at],
                )?;
                data["nth"] = json!(nth);
                writing.say_here(DECIDED, source, data)?;
                for owner in told {
                    let held = inbox.held(writing.transaction(), &owner)?;
                    if !takes
                        .iter()
                        .map(String::as_str)
                        .chain([studio::inbox::READ])
                        .all(|scope| covers(&held, scope))
                    {
                        continue;
                    }
                    let tell = Tell {
                        owner,
                        kind: Kind::Decided,
                        about: format!("{page}#{id}"),
                        place: page.clone(),
                        from: actor.clone(),
                        why: WHY.to_string(),
                        says: Some(says.clone()),
                        said_by: Some(format!("{page}#{id}#{nth}")),
                        parts: None,
                        agent: None,
                        noticed: None,
                    };
                    inbox.tell_in(writing, &tell, at)?;
                }
                Ok(())
            })
            .await?;
        let all = self.decided(&found.id, by).await?;
        let block = all["blocks"].as_array().into_iter().flatten().find(|one| one["block"] == block);
        Ok(json!({ "page": found.id, "block": block }))
    }

    /// Who is told of an answer to `block` of `page` by `by`: the page's maker, whoever the block asks and whoever
    /// said something on it before (a reply under the question reaches whoever asked it there, card 1290), each that
    /// has an inbox, once, but whoever answered. A word that names nobody tells nobody: the answer is kept all the same.
    async fn told_of(&self, page: &Record, block: &Decide, by: &Principal) -> Result<Vec<String>> {
        let mut told: Vec<String> = Vec::new();
        let (topic, id) = (page.id.clone(), block.id.clone());
        let said = self
            .journal
            .db()
            .call(move |connection| {
                let mut statement = connection.prepare_cached(
                    "SELECT by FROM topic_decided WHERE topic = ?1 AND block = ?2 GROUP BY by ORDER BY min(nth)",
                )?;
                let rows = statement.query_map([&topic, &id], |row| row.get::<_, String>(0))?;
                rows.collect::<rusqlite::Result<Vec<_>>>()
            })
            .await?;
        let words = std::iter::once(page.created_by.clone()).chain(block.asks.iter().cloned()).chain(said);
        for word in words {
            let Ok(found) = self.studio.channels.whom(by, &[word]).await else { continue };
            for owner in found.told {
                if owner != by.actor() && !told.contains(&owner) {
                    told.push(owner);
                }
            }
        }
        Ok(told)
    }

    /// A block as it is handed out, with its answer and history.
    async fn block_said(&self, block: &Decide, history: &[&Answer]) -> Value {
        let mut said = Vec::new();
        for one in history {
            let source = Source { actor: Some(one.by.clone()), ..Source::default() };
            let who = studio::history::who(&self.studio.identity, &source).await;
            said.push(json!({
                "nth": one.nth, "choice": one.choice, "comment": one.comment, "by": one.by, "who": who, "at": one.at,
            }));
        }
        let answer = said.iter().rev().find(|one| one["choice"].is_string()).map(
            |one| json!({ "choice": one["choice"], "by": one["by"], "who": one["who"], "at": one["at"] }),
        );
        // A choice no longer among the block's (its words changed since) is said as it was, and is no answer of it.
        let answer = answer.filter(|one| block.choices.iter().any(|choice| one["choice"] == choice.as_str()));
        json!({
            "block": block.id,
            "question": block.question,
            "choices": block.choices,
            "who": block.who,
            "asks": block.asks,
            "wrong": block.wrong,
            "answer": answer,
            "history": said,
        })
    }
}

/// Refuses `by` where the block is not theirs to answer: an agent a block for people, a person one for agents. A
/// comment with no choice (`choosing` false) answers nothing, so a person or an agent may say one under any question:
/// an agent a block asks replies there, and never chooses for a person.
fn answerable(block: &Decide, by: &Principal, choosing: bool) -> Result<()> {
    let person = by.kind == PrincipalKind::User;
    let agent = by.kind == PrincipalKind::Agent;
    if !choosing && (person || agent) {
        return Ok(());
    }
    match block.who.as_str() {
        "people" if !person => Err(Error::denied(format!(
            "`{}` is answered by people: an agent never answers for a person. Ask a person to answer it, or write \
             `who: anyone` in the block where an agent's answer is wanted.",
            block.id
        ))),
        "agents" if !agent => {
            Err(Error::denied(format!("`{}` is answered by agents (`who: agents` in the block).", block.id)))
        }
        "anyone" if !person && !agent => {
            Err(Error::denied(format!("`{}` is answered by a person or an agent.", block.id)))
        }
        _ => Ok(()),
    }
}
