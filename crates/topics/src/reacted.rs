//! Reactions on what was said on a record (card 1168): a card's comments,
//! a record's, a page's replies and what answers them, each an emoji
//! somebody who may read the record put on it, counted by emoji with who
//! put each, and taken back by them.
//!
//! **Kept on the comment's line** of the record's history (`reactions`,
//! beside what the line keeps of an edit), where everything that reads a
//! comment reads it: the history, a card's talk, a page's replies. A
//! message's are rows beside it (`talk::reacted`); a comment is no row
//! but its line, so they are a field of that line, and go and come back
//! with it.
//!
//! **Who.** Whoever may read the record, and may say something on it or,
//! to react and do nothing else, holds `react`. An agent reacts as
//! itself (decision 0024). Nothing is put on a comment that was deleted.
//!
//! **One write.** The line is read, changed and written again, and
//! `comment.reacted` said, in one write of the journal that keeps the
//! line, under the record's turn, so that an edit and a reaction at once
//! lose neither. Put on again, or taken back where it is not there,
//! nothing is written or said.

use kernel::{Error, Principal, Result, Source};
use serde_json::{Value, json};
use studio::collections::Store;
use studio::reacted::{MOST, REACT, Reaction, Reactor};
use studio::records::COMMENTED;

use crate::comments::{Comments, GONE};

/// Where a comment's line keeps what was put on it.
pub const REACTIONS: &str = "reactions";

/// The reactions a line keeps, as they are kept.
pub fn of(data: &Value) -> Vec<Reaction> {
    let kept = data.get(REACTIONS).and_then(Value::as_array).into_iter().flatten();
    kept.filter_map(|one| {
        let emoji = one.get("emoji")?.as_str()?.to_string();
        let by = one.get("by")?.as_array()?.iter();
        let by = by.filter_map(|who| {
            Some(Reactor {
                actor: who.get("actor")?.as_str()?.into(),
                name: who.get("name")?.as_str()?.into(),
            })
        });
        Some(Reaction { emoji, by: by.collect() }).filter(|one| !one.by.is_empty())
    })
    .collect()
}

/// `reactions` with `by`'s `emoji` put on (`on`) or taken off: none where nothing changes.
fn changed(
    mut reactions: Vec<Reaction>,
    emoji: &str,
    by: &Reactor,
    on: bool,
) -> Result<Option<Vec<Reaction>>> {
    let at = reactions.iter().position(|one| one.emoji == emoji);
    let had = at.is_some_and(|at| reactions[at].by.iter().any(|one| one.actor == by.actor));
    match (on, at) {
        (true, _) if had => return Ok(None),
        (false, _) if !had => return Ok(None),
        (true, Some(at)) => reactions[at].by.push(by.clone()),
        (true, None) if reactions.len() >= MOST => {
            return Err(Error::conflict(format!(
                "a comment holds {MOST} emoji at most: add one of those it has instead"
            )));
        }
        (true, None) => reactions.push(Reaction { emoji: emoji.to_string(), by: vec![by.clone()] }),
        (false, at) => {
            let at = at.expect("it had it");
            reactions[at].by.retain(|one| one.actor != by.actor);
            if reactions[at].by.is_empty() {
                reactions.remove(at);
            }
        }
    }
    Ok(Some(reactions))
}

/// What was said on a record that somebody put an emoji on, as [`Comments::marked`] lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Marked {
    pub record: String,
    /// The number it was said at.
    pub comment: u64,
    pub project: String,
}

impl Comments {
    /// What was said on a record, in any project, that `actor` put `emoji`
    /// on, of those `reader` may read: what an agent marked as at work on a
    /// card or a page and did not take off (card 1177). A comment's
    /// reactions are a field of its line, so the lines of what was said that
    /// name the actor are read in each journal and their reactions asked.
    pub async fn marked(&self, actor: &str, emoji: &str, reader: &Principal) -> Result<Vec<Marked>> {
        let emoji = kernel::emoji::reacted(emoji).map_err(Error::invalid)?;
        let mut places: Vec<String> = vec![kernel::place::FACTORY.to_string()];
        places.extend(self.studio().projects.list().await?.into_iter().map(|project| project.id));
        let mut read = std::collections::BTreeSet::new();
        let mut found = Vec::new();
        for place in places {
            let journal = self.studio().collections.journal_of(&place);
            if !read.insert(journal.name().to_string()) {
                continue;
            }
            let named = format!("%\"actor\":{}%", serde_json::to_string(actor).unwrap_or_default());
            let lines = journal.db().call(move |connection| {
                let mut statement = connection.prepare_cached(
                    "SELECT record, seq, data FROM record_history WHERE topic = ?1 AND data LIKE ?2 ORDER BY ts, seq",
                )?;
                let rows = statement.query_map(rusqlite::params![COMMENTED, named], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?, row.get::<_, String>(2)?))
                })?;
                rows.collect::<rusqlite::Result<Vec<_>>>()
            });
            for (record, seq, data) in lines.await? {
                let Ok(data) = serde_json::from_str::<Value>(&data) else { continue };
                let marked = of(&data)
                    .iter()
                    .any(|one| one.emoji == emoji && one.by.iter().any(|by| by.actor == actor));
                // One the reader may not read is as if it were not there.
                if marked && let Ok(seen) = self.studio().records.get(&record, reader).await {
                    let project = Some(seen.project.clone())
                        .filter(|project| !project.is_empty())
                        .unwrap_or(place.clone());
                    found.push(Marked { record, comment: seq as u64, project });
                }
            }
        }
        Ok(found)
    }

    /// Puts `emoji` on what was said on `id` at `seq` as `by` (`on`), or
    /// takes theirs back: whether that changed anything, and its reactions now.
    pub async fn react(
        &self,
        (id, seq): (&str, u64),
        emoji: &str,
        on: bool,
        by: &Principal,
    ) -> Result<(bool, Vec<Reaction>)> {
        let emoji = kernel::emoji::reacted(emoji).map_err(Error::invalid)?;
        // One of the factory's own is put on while the factory has it (`emojis`).
        if on {
            self.studio().emojis.usable(&emoji).await?;
        }
        // Read as whoever reacts may read it: a row they may not read is not there.
        let record = self.studio().records.get(id, by).await?;
        let (collection, _) = self.owner(&record.id, by).await?;
        if collection.may_change(by).is_err() {
            collection.may_read(by)?;
            if !by.can(REACT) {
                return Err(Error::denied(format!(
                    "reacting takes what saying something on `{id}` takes, or `{REACT}` to react and nothing else; \
                     this holds neither"
                )));
            }
        }
        let _turn = self.studio().collections.changing(id).await;
        let line = self.line(&collection, id, seq).await?;
        if line.data.get(GONE).is_some() {
            return Err(Error::invalid(format!(
                "what was said on `{id}` at {seq} is deleted, and takes no reaction"
            )));
        }
        let reactor = Reactor { actor: by.actor(), name: by.name.clone() };
        let mut data = json!({
            "record": id, "project": collection.project, "collection": collection.name, "comment": seq,
            "author": line.actor, "by": reactor.actor, "by_name": reactor.name, "emoji": emoji,
            "did": if on { "added" } else { "removed" },
        });
        if let Some(place) = studio::Records::about(&record).get("place").cloned() {
            data["place"] = place;
        }
        let source = Source::actor(&reactor.actor).taking(collection.reads.as_deref());
        let record_of = match collection.store {
            Store::Documents | Store::Mockups => None,
            _ => Some(id.to_string()),
        };
        let rows = self.studio().collections.journal_of(&collection.project);
        let said_on = id.to_string();
        let wrote = rows.write(move |writing| {
            let transaction = writing.transaction();
            let kept: Option<String> = journal::optional(transaction.query_row(
                "SELECT data FROM record_history WHERE seq = ?1 AND topic = ?2 AND (?3 IS NULL OR record = ?3)",
                rusqlite::params![seq as i64, COMMENTED, record_of],
                |row| row.get(0),
            ))?;
            let Some(mut kept) = kept.and_then(|kept| serde_json::from_str::<Value>(&kept).ok()) else {
                return Ok(Err(Error::unavailable(format!("what was said on `{said_on}` at {seq} is not there"))));
            };
            let now = match changed(of(&kept), &emoji, &reactor, on) {
                Ok(Some(now)) => now,
                Ok(None) => return Ok(Ok((false, of(&kept)))),
                Err(refused) => return Ok(Err(refused)),
            };
            kept[REACTIONS] = json!(now);
            writing.transaction().execute(
                "UPDATE record_history SET data = ?4 WHERE seq = ?1 AND topic = ?2 AND (?3 IS NULL OR record = ?3)",
                rusqlite::params![seq as i64, COMMENTED, record_of, kept.to_string()],
            )?;
            writing.say("comment.reacted", source, data)?;
            Ok(Ok((true, now)))
        });
        wrote.await?.0
    }
}
