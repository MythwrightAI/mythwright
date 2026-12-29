//! Something said on a record, changed after it was said.
//!
//! **Whoever said it edits it.** Their words are the line of the record's
//! history, rewritten where it stands and marked edited; the event that
//! said it the first time stays as it is. Nobody already named is told a
//! second time, and an edit asks no agent: a person it newly names is told
//! once (`served::removed`, over what is owed here).
//!
//! **A person who manages the factory removes words.** Anybody's comment,
//! an agent's among them, is redacted (written again with other words) or
//! deleted (its place stays: who said it, when, that it was deleted, by
//! whom, when and why). What it said before goes: from its line here, in
//! the one write, with the two events that carried it cleared
//! ([`journal::Writing::clear_words`]) and what else there is to clear
//! owed ([`OWED`]), so that a stop anywhere ends with the words gone
//! (`served::removed`). It cannot be put back, so it is done elevated.
//!
//! **No agent does either,** to its own comment or anybody's, whatever it
//! holds: asked of what kind whoever asks is, and never of a scope.

use journal::{EventQuery, Journal};
use kernel::{Error, Event, Principal, PrincipalKind, Result, Source};
use serde_json::{Map, Value, json};
use studio::collections::{Collection, Store};
use studio::history::Line;
use studio::records::COMMENTED;
use studio::{Record, Studio};

/// What is said of a comment changed: by whoever said it, and by somebody
/// who manages the factory, rewritten and deleted.
pub const EDITED: &str = "comment.edited";
pub const REDACTED: &str = "comment.redacted";
pub const DELETED: &str = "comment.deleted";
/// What is said once nothing more is owed of a comment whose words were
/// removed (`served::removed`).
pub const SETTLED: &str = "comment.settled";

/// What is owed of a comment changed, in the small durable state of the
/// journal that keeps its line: `removed/<number>`, whose words are still
/// to be cleared elsewhere, and `named/<number>/<when>`, whom an edit
/// newly named and nobody has told yet.
///
/// A removal keeps the words it is to erase (its `erase`, [`Erase`]) until
/// it is settled, and nothing else here keeps any: the events that said
/// them may be taken by housekeeping before every run that copied them is
/// cleared, so the removal cannot learn them there. Only this module and
/// `served::removed` read it (a source test holds that); it is in no
/// event, log, index or answer, a copy of the factory keeps it as it keeps
/// the runs not yet cleared, and it is let go, overwritten on the disk, in
/// the write that says the removal settled (`docs/working/security.md`).
pub const OWED: &str = "comments.owed";

/// What is said to whoever removes words, as they do it.
pub const STAYS: &str = "Removed from this factory. Anything still at work with it, a blueprint's run or an \
     agent's turn, is cleared as soon as that work ends. Copies already made, what an agent's own program remembers \
     and pages already open may still show it. So may anything a blueprint, a channel or a question on a card passed \
     it on to, an agent already asked, and a file attached with it.";

// What a line keeps of each change made to it, that its words are gone with
// it, and whom it asked as it was first said: an edit asks no agent, and
// takes back no asking.
pub use kernel::talked::{AS_SAID, CHANGES, GONE};

pub use crate::erased::{ERASE, Erase};

/// The longest a note saying why is.
const LONGEST_NOTE: usize = 500;

/// What is asked of a comment: the words it is to say, or that it is
/// deleted; and for what removes words, why.
#[derive(Clone, Debug, Default)]
pub struct Asked {
    pub body: Option<String>,
    pub note: Option<String>,
    /// That its words are removed, though whoever asks said it.
    pub redact: bool,
}

impl Asked {
    /// As a request has it: `body` is what it is to say, `note` why, and
    /// `redact` that its words are removed whoever said it. A deletion
    /// (`deletes`) says why and no more.
    pub fn read(body: &Value, deletes: bool) -> Result<Asked> {
        let text = |key: &str| match body.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(said)) => Ok(Some(said.clone())),
            Some(other) => Err(Error::invalid(format!("`{key}` is words; it is {other}"))),
        };
        let words = text("body")?;
        if words.is_none() != deletes {
            return Err(Error::invalid(match deletes {
                true => "a comment that is deleted says nothing: leave `body` out, or change it instead",
                false => "`body` is needed: what the comment is to say",
            }));
        }
        Ok(Asked { body: words, note: text("note")?, redact: body.get("redact") == Some(&json!(true)) })
    }
}

/// What something said on a record says of itself, as a request has it:
/// each part checked before anything is kept.
pub struct Saying {
    pub public: bool,
    pub anchor: Option<kernel::anchor::Anchor>,
    pub parent: Option<u64>,
    pub resolved: Option<bool>,
    pub body: String,
}

impl Saying {
    pub fn read(body: &Value) -> Result<Saying> {
        let flag = |key: &str, says: &dyn Fn(&Value) -> String| match body.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::Bool(said)) => Ok(Some(*said)),
            Some(other) => Err(Error::invalid(says(other))),
        };
        let public = flag("public", &|other| {
            format!(
                "`public` says whether what is said is marked public, and is `true` or `false`; it is {other}. \
                 Left out, it is private."
            )
        })?;
        // What it is about, where it is a few words of a document.
        let anchor = kernel::anchor::read(body.get("anchor"))?;
        // What it answers, where it is a reply: the number that was said at (`seq` of its line of the history).
        let parent = match body.get("parent") {
            None | Some(Value::Null) => None,
            Some(parent) => Some(
                parent.as_u64().or_else(|| parent.as_str().and_then(|said| said.parse().ok())).ok_or_else(|| {
                    Error::invalid(
                        "`parent` is the number what the reply answers was said at, its `seq` in the record's history",
                    )
                })?,
            ),
        };
        // Whether it marks what was said on its words resolved, or open again; it may then say nothing else.
        let resolved = flag("resolved", &|other| {
            format!(
                "`resolved` says whether it marks what was said on its words resolved (`true`) or open again \
                 (`false`); it is {other}"
            )
        })?;
        let said = body.get("body").and_then(Value::as_str).filter(|said| !said.trim().is_empty());
        let body = match (said, resolved) {
            (Some(said), _) => said,
            (None, Some(true)) => "Resolved.",
            (None, Some(false)) => "Opened again.",
            (None, None) => kernel::body::required(body, "body")?,
        };
        Ok(Saying { public: public.unwrap_or_default(), anchor, parent, resolved, body: body.to_string() })
    }
}

/// Changes what was said on records.
#[derive(Clone)]
pub struct Comments {
    journal: Journal,
    studio: Studio,
}

impl Comments {
    pub fn new(journal: Journal, studio: Studio) -> Comments {
        Comments { journal, studio }
    }

    pub(crate) fn studio(&self) -> &Studio {
        &self.studio
    }

    /// Changes what was said on `id` at `seq` as `by` asks: its words as
    /// its own, or removed. What its line is now, and, where words were
    /// removed, what may still show them.
    pub async fn change(&self, id: &str, seq: u64, asked: Asked, by: &Principal) -> Result<Value> {
        if by.kind != PrincipalKind::User {
            return Err(Error::denied(
                "what was said on a record is edited, redacted and deleted by a person, and never by an agent or a \
                 blueprint, whatever it holds",
            ));
        }
        let (collection, record) = self.owner(id, by).await?;
        collection.may_read(by)?;
        let _turn = self.studio.collections.changing(id).await;
        let line = self.line(&collection, id, seq).await?;
        if line.data.get(GONE).is_some() {
            return Err(Error::invalid(format!("what was said on `{id}` at {seq} is already deleted")));
        }
        let own = self.said_by(&line, by).await;
        let removes = asked.redact || asked.body.is_none() || !own;
        if removes {
            may_remove(by, own)?;
        } else {
            collection.may_change(by)?;
            record.as_ref().ok_or_else(|| Error::not_found(format!("there is no record `{id}`")))?;
        }
        let before = text(&line.data, "body");
        let body = match &asked.body {
            None => String::new(),
            Some(body) if body.trim().is_empty() => {
                return Err(Error::invalid("a comment says something: to take all of it away, delete it"));
            }
            Some(body) => body.trim().to_string(),
        };
        let note = asked.note.as_deref().map(str::trim).filter(|note| removes && !note.is_empty());
        if note.is_some_and(|note| note.chars().count() > LONGEST_NOTE) {
            return Err(Error::invalid(format!("`note` says why in at most {LONGEST_NOTE} characters")));
        }
        if !removes && body == before {
            return Ok(shown(&line, None));
        }
        let kind = match (removes, asked.body.is_some()) {
            (false, _) => EDITED,
            (true, true) => REDACTED,
            (true, false) => DELETED,
        };
        // What the line said before this write, which a removal erases wherever it was copied.
        let was = [line.said.clone(), before.clone()];
        let mut line = line;
        let writer = line.actor.clone().unwrap_or_default();
        line.data = self.changed((id, &line.data, &writer), kind, &body, note, by).await;
        line.said = self.worded(&collection, &line, kind, by, note).await;
        let named = match kind {
            EDITED => self.newly_named(&before, &body).await,
            _ => Vec::new(),
        };
        let place = record.as_ref().and_then(|record| studio::Records::about(record).get("place").cloned());
        self.write(&collection, (id, place), (&line, was), kind, (note, named), by).await?;
        Ok(shown(&line, removes.then_some(STAYS)))
    }

    /// The table that owns `id`, and the record where it is still there:
    /// what was said on one that is gone is there to be removed still.
    pub(crate) async fn owner(&self, id: &str, by: &Principal) -> Result<(Collection, Option<Record>)> {
        match self.studio.collections.record(id).await {
            Ok((collection, record)) => Ok((collection, Some(record))),
            Err(missing) => {
                if !by.can("records:read") && !by.can("board:read") {
                    by.require("records:read")?;
                }
                let all = self.studio.collections.list(None).await?;
                let owner = all.into_iter().find(|collection| collection.owns(id));
                Ok((owner.ok_or(missing)?, None))
            }
        }
    }

    /// The line of what was said on `id` at `seq`, written now where the
    /// keeper of histories has not come to it.
    pub(crate) async fn line(&self, collection: &Collection, id: &str, seq: u64) -> Result<Line> {
        let collections = &self.studio.collections;
        let found = |lines: Vec<Line>| lines.into_iter().find(|one| one.seq == seq && one.topic == COMMENTED);
        if let Some(line) = found(collections.history(id).await?) {
            return Ok(line);
        }
        let query = EventQuery {
            after: seq.saturating_sub(1),
            topics: COMMENTED.into(),
            limit: 1,
            ..Default::default()
        };
        let said = self.journal.of(Some(&collection.project)).read(query).await?;
        let event = said.into_iter().find(|one| one.seq == seq && one.data["id"] == json!(id));
        if let Some(event) = event {
            collections.line_said(collection, &event, &self.studio.identity, true).await?;
        }
        found(collections.history(id).await?)
            .ok_or_else(|| Error::not_found(format!("nothing was said on `{id}` at {seq}")))
    }

    /// Whether the person `by` said it: as themselves, or with a key of
    /// theirs. What a blueprint's step said is nobody's to edit as theirs.
    async fn said_by(&self, line: &Line, by: &Principal) -> bool {
        if kernel::worded::through(&line.data).is_some() {
            return false;
        }
        match line.actor.as_deref() {
            Some(actor) if actor == by.actor() => true,
            Some(actor) if actor.starts_with("key:") => {
                let holder = self.studio.identity.holder(actor).await.ok().flatten();
                holder.is_some_and(|held| held.kind == PrincipalKind::User && held.id == by.id)
            }
            _ => false,
        }
    }

    /// What its line, one of the record `id`'s, keeps of it once it says `body`, `writer` being whoever said it, or
    /// whoever the step that did runs as.
    async fn changed(
        &self,
        (id, data, writer): (&str, &Value, &str),
        kind: &str,
        body: &str,
        note: Option<&str>,
        by: &Principal,
    ) -> Value {
        let mut kept = data.as_object().cloned().unwrap_or_default();
        if !kept.contains_key(AS_SAID) {
            let before = text(data, "body");
            let mut agents = Vec::new();
            let identity = &self.studio.identity;
            // The line is read by whoever reads the record: an agent that whoever said it is not shown is no agent
            // they named (`agents::found`), and is not said here to be one, but where it did something there.
            let lines = self.studio.collections.history(id).await.unwrap_or_default();
            let there = studio::done::there(&lines);
            let did =
                |name: &str| there.iter().any(|(one, by)| by.is_none() && *one == format!("agent:{name}"));
            let writer = match identity.holder(writer).await.ok().flatten() {
                Some(writer) => writer,
                None => Principal { opens: identity.opens_of_actor(writer), ..Principal::system() },
            };
            for name in talk_mentions(&before) {
                if identity.holder(&format!("agent:{name}")).await.ok().flatten().is_some()
                    && (did(&name) || !self.studio.channels.hides_agent(&name, &writer).await.unwrap_or(true))
                {
                    agents.push(name);
                }
            }
            kept.insert(
                AS_SAID.into(),
                json!({ "agents": agents, "stop": kernel::talked::says_stop(&before) }),
            );
        }
        kept.insert("body".into(), json!(body));
        if kind == DELETED {
            kept.insert(GONE.into(), json!(true));
        }
        let mut changes = kept.get(CHANGES).and_then(Value::as_array).cloned().unwrap_or_default();
        let mut change = Map::from_iter([
            ("kind".to_string(), json!(kind.trim_start_matches("comment."))),
            ("by".to_string(), json!(by.actor())),
            ("who".to_string(), json!(by.name)),
            ("at".to_string(), json!(self.journal.now_ms())),
        ]);
        if let Some(note) = note {
            change.insert("note".into(), json!(note));
        }
        changes.push(Value::Object(change));
        kept.insert(CHANGES.into(), Value::Array(changes));
        Value::Object(kept)
    }

    /// The line's sentence, of what it says now.
    async fn worded(
        &self,
        table: &Collection,
        line: &Line,
        kind: &str,
        by: &Principal,
        note: Option<&str>,
    ) -> String {
        let why = note.map(|note| format!(": {note}")).unwrap_or_default();
        if kind == DELETED {
            return format!("{} said something, which {} deleted{why}", line.who, by.name);
        }
        let event = Event {
            seq: line.seq,
            ts: line.ts,
            topic: COMMENTED.to_string(),
            source: Source { actor: line.actor.clone(), ..Source::default() },
            data: line.data.clone(),
        };
        let said = self.studio.collections.line_said(table, &event, &self.studio.identity, false).await;
        let said = said.ok().flatten().unwrap_or_else(|| format!("{} said something", line.who));
        match kind {
            EDITED => format!("{said} (edited)"),
            _ => format!("{said} (edited by {}{why})", by.name),
        }
    }

    /// The people `now` names that `before` did not: an agent it newly
    /// names is asked nothing and told nothing.
    async fn newly_named(&self, before: &str, now: &str) -> Vec<String> {
        let (before, mut named) = (talk_mentions(before), Vec::new());
        for name in talk_mentions(now).into_iter().filter(|name| !before.contains(name)) {
            if self.studio.identity.holder(&format!("agent:{name}")).await.ok().flatten().is_none() {
                named.push(name);
            }
        }
        named
    }

    async fn write(
        &self,
        collection: &Collection,
        (id, place): (&str, Option<Value>),
        (line, was): (&Line, [String; 2]),
        kind: &'static str,
        (note, named): (Option<&str>, Vec<String>),
        by: &Principal,
    ) -> Result<()> {
        let rows = self.studio.collections.journal_of(&collection.project);
        // Where the events are another file's, they are cleared as what is owed is.
        let here = self.journal.of(Some(&collection.project)).name() == rows.name();
        let mut data = json!({
            "record": id, "project": collection.project, "collection": collection.name,
            "comment": line.seq, "author": line.actor, "by": by.actor(),
        });
        if let Some(note) = note {
            data["note"] = json!(note);
        }
        // A page's comment says the page's place, by which it is told (decision 0012, D6), as what is said of it is.
        if let Some(place) = place {
            data["place"] = place;
        }
        let owed = match kind {
            EDITED => (!named.is_empty()).then(|| {
                let owed = json!({ "record": id, "project": collection.project, "seq": line.seq, "named": named,
                    "from": line.actor, "by": by.actor(), "at": self.journal.now_ms() });
                (format!("named/{}/{}", line.seq, self.journal.now_ms()), owed)
            }),
            _ => Some((
                format!("removed/{}", line.seq),
                json!({ "record": id, "project": collection.project, "collection": collection.name,
                    "seq": line.seq, "author": line.actor, "said_at": line.ts, "deleted": kind == DELETED,
                    "at": self.journal.now_ms() }),
            )),
        };
        let source = match &by.key {
            Some(key) => Source::actor(format!("key:{key}")),
            None => Source::actor(by.actor()),
        };
        let source = source.taking(collection.reads.as_deref());
        // A document's lines are kept under each id its file has had.
        let of = match collection.store {
            Store::Documents | Store::Mockups => None,
            _ => Some(id.to_string()),
        };
        let (seq, said, kept) = (line.seq, line.said.clone(), line.data.to_string());
        let wrote = rows.write(move |writing| {
            let transaction = writing.transaction();
            let params = rusqlite::params![seq as i64, COMMENTED, said, kept, of];
            let rewritten = transaction.execute(
                "UPDATE record_history SET said = ?3, data = ?4
                 WHERE seq = ?1 AND topic = ?2 AND (?5 IS NULL OR record = ?5)",
                params,
            )?;
            if let Some((key, mut owed)) = owed {
                if kind != EDITED {
                    // What this write takes away, read before it does: its line's words, and its events' where they are here.
                    let mut erase = Erase::of(seq, &was);
                    if here {
                        erase.join(&said_in_events(transaction, seq)?);
                    }
                    // Removed a second time, what the first found and kept is owed still.
                    if let Some(before) = writing.kept(OWED, &key)? {
                        owed["said"] = before["said"].clone();
                        erase.join(&Erase::read(&before));
                    }
                    owed[ERASE] = erase.value();
                }
                writing.keep(OWED, &key, &owed)?;
            }
            if kind != EDITED && here {
                clear_events(writing, seq)?;
            }
            writing.say(kind, source, data)?;
            Ok(rewritten)
        });
        match wrote.await?.0 {
            0 => Err(Error::unavailable(format!(
                "what was said on `{id}` at {} is not there to change",
                line.seq
            ))),
            _ => Ok(()),
        }
    }
}

/// The number of the news of the line of something said at `seq`, where
/// this journal keeps it.
fn news_of(connection: &rusqlite::Connection, seq: u64) -> rusqlite::Result<Option<u64>> {
    let news: Option<i64> = journal::optional(connection.query_row(
        "SELECT seq FROM events WHERE topic = ?1 AND seq > ?2 AND json_extract(data, '$.seq') = ?2
         ORDER BY seq LIMIT 1",
        rusqlite::params![studio::history::TOPIC, seq as i64],
        |row| row.get(0),
    ))?;
    Ok(news.map(|news| news as u64))
}

/// What the event that said something at `seq` and the news of its line
/// say, where this journal keeps them: the words a removal takes from
/// them, and the fields they are in.
pub fn said_in_events(connection: &rusqlite::Connection, seq: u64) -> rusqlite::Result<Erase> {
    let mut erase = Erase::default();
    let news = news_of(connection, seq)?;
    for (seq, topic, field) in [(Some(seq), COMMENTED, "body"), (news, studio::history::TOPIC, "said")] {
        let Some(seq) = seq else { continue };
        let data: Option<String> = journal::optional(connection.query_row(
            "SELECT data FROM events WHERE seq = ?1 AND topic = ?2",
            rusqlite::params![seq as i64, topic],
            |row| row.get(0),
        ))?;
        let data: Value = data.and_then(|data| serde_json::from_str(&data).ok()).unwrap_or_default();
        erase.field(seq, field);
        if let Some(words) = data.get(field).and_then(Value::as_str) {
            erase.word(words);
        }
    }
    Ok(erase)
}

/// Clears the words of something said at `seq` from the event that said it
/// and from the news of its line, in the journal that keeps them.
pub fn clear_events(writing: &mut journal::Writing<'_>, seq: u64) -> rusqlite::Result<()> {
    writing.clear_words(seq, COMMENTED, &["body"])?;
    if let Some(news) = news_of(writing.transaction(), seq)? {
        writing.clear_words(news, studio::history::TOPIC, &["said"])?;
    }
    Ok(())
}

/// Whether `by` removes words: a person who manages the factory, elevated,
/// since it cannot be put back.
fn may_remove(by: &Principal, own: bool) -> Result<()> {
    if !own && !by.can("admin") {
        return Err(Error::denied(
            "only whoever said it edits it, and somebody who manages the factory (`admin`) redacts or deletes it",
        ));
    }
    by.require("admin")?;
    by.require("elevated:erase")
}

fn shown(line: &Line, stays: Option<&str>) -> Value {
    let mut shown = json!({ "seq": line.seq, "who": line.who, "said": line.said, "data": line.data });
    if let Some(stays) = stays {
        shown["stays"] = json!(stays);
    }
    shown
}

fn text(data: &Value, key: &str) -> String {
    data.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

/// Whom `body` names.
fn talk_mentions(body: &str) -> Vec<String> {
    studio::channels::mentions(body)
}
