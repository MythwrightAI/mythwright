//! What tells each person's inbox of what happened, from every journal, by
//! the kinds of notice there are ([`crate::notices`]).
//!
//! **Heard.** What is heard is the events the kinds are said from, and
//! nothing else: a kind changed, what is heard is asked again from where
//! this had heard to. An event no kind is of costs no reading.
//!
//! **Whom.** Of each kind the event is of, whoever its `whom` says
//! (`members` of the project's channels, `followers` of the project,
//! `everybody`, every person, for the factory's own news of no project,
//! whoever the event's `body` names), people only, and not whoever did it
//! (a key's maker for a key) unless the kind says so (`own`). Each is told
//! only where they may hear the event as the event stream would tell them
//! (its topic's scope and what it takes, as they hold things in the write
//! that tells), may read what it is of beyond that (a project's
//! environment kept to its members, asked of the factory: [`Factory`]),
//! and did not choose to be told none of it ([`crate::notices::chosen`]).
//!
//! **Once.** Everybody told of one event is told in one write, which keeps
//! where this has heard to: stopped anywhere, an event is told once. A
//! notice is a line of the inbox (`crate::inbox`), one for each person,
//! project and thing it opens, raised by the next of the same (a card that
//! comes to Review again), and told by the event's number, so that the
//! same event heard again tells nothing.
//!
//! **Read again.** A notice keeps what hearing its event took, and is
//! passed over while its owner may no longer hear it, or no longer read
//! the card, row or page it opens ([`passed_over`]), as a line of a record
//! is.

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use behaviour::EventSpec;
use journal::{Journal, Places};
use kernel::principal::covers;
use kernel::{BoxFut, Event, Source};
use serde_json::Value;

use crate::Channels;
use crate::following::May;
use crate::inbox::{Kind, Tell};
use crate::kept::Memory;
use crate::notices::{NoticeKind, fits, kinds, opened, words};

/// Where what tells of news has heard to, in the factory's own journal.
const PLACE: (&str, &str) = ("noticing", "heard");

/// What a notice keeps beside a line: the project it is of, and what
/// hearing the event it was said from took.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Noticed {
    pub project: Option<String>,
    pub takes: Option<String>,
    /// The scope hearing its topic takes; nothing for anybody.
    pub hears: Option<String>,
}

/// What telling notices asks of the factory beside its channels.
pub trait Factory: Send + Sync {
    /// The event of `topic` as the factory describes it.
    fn described(&self, topic: &str) -> Option<EventSpec>;
    /// What `actor` is called.
    fn called<'a>(&'a self, actor: &'a str) -> BoxFut<'a, String>;
    /// What the project `project` is called.
    fn project_called<'a>(&'a self, project: &'a str) -> BoxFut<'a, String>;
    /// Whose doing what `from` did was, where `from` is a key: its
    /// maker's, as an actor; nothing where it is anybody else.
    fn holder<'a>(&'a self, from: &'a str) -> BoxFut<'a, Option<String>>;
    /// Whether `actor` may read what `event` is of, beyond hearing it.
    fn sees<'a>(&'a self, actor: &'a str, event: &'a Event) -> BoxFut<'a, bool>;
}

/// Of these lines of `owner`'s, the notices passed over for whoever holds
/// `held`: of an event they may no longer hear, or of a card, a row or a
/// page they may no longer read, or that is gone.
pub(crate) fn passed_over(
    connection: &rusqlite::Connection,
    memory: &Memory,
    owner: &str,
    held: &[String],
    lines: &[String],
) -> rusqlite::Result<HashSet<String>> {
    let mut over = HashSet::new();
    let mut notice = connection.prepare(
        "SELECT i.about, i.place, m.takes, m.hears FROM inbox i JOIN notice_messages m ON m.line=i.id
         WHERE i.id=?1 AND i.kind='notice' GROUP BY m.takes,m.hears",
    )?;
    for id in lines {
        let mut rows = notice.query([id])?;
        while let Some(row) = rows.next()? {
            let (about, place, takes, hears): (String, String, Option<String>, Option<String>) =
                (row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?);
            let hears = hears.is_none_or(|scope| scope.is_empty() || covers(held, &scope));
            // What the event took is asked as every handing over of one asks it.
            let source = Source::default().taking(takes.as_deref());
            let event = Event { seq: 0, ts: 0, topic: String::new(), source, data: Value::Null };
            let journal = memory.journal.get().and_then(journal::Downgraded::upgrade);
            let takes = journal.is_some_and(|journal| journal.may_tell_as(owner, held, &event));
            let record = ["card:", "record:", "page:"].iter().any(|what| about.starts_with(what));
            let reads = !record
                || memory.records.get().is_none_or(|records| {
                    records.takes(&place).is_some_and(|takes| crate::commented::reads(held, &takes))
                });
            if !(hears && takes && reads) {
                over.insert(id.clone());
                break;
            }
        }
    }
    Ok(over)
}

/// Whom `kind` of `project` is told to by its `whom`, of `data`, as the
/// factory finds them now: people, each once.
fn whom(
    connection: &rusqlite::Connection,
    naming: Option<&crate::inboxed::Naming>,
    kind: &NoticeKind,
    project: &str,
    data: &Value,
) -> rusqlite::Result<BTreeSet<String>> {
    let mut all = BTreeSet::new();
    for one in &kind.whom {
        match one.as_str() {
            "members" if !project.is_empty() => {
                let mut members = connection.prepare(
                    "SELECT DISTINCT m.member FROM channel_members AS m JOIN channels AS c ON c.id = m.channel
                     WHERE c.project = ?1 AND c.conversation = 0 AND m.member LIKE 'user:%'",
                )?;
                for member in members.query_map([project], |row| row.get::<_, String>(0))? {
                    all.insert(member?);
                }
            }
            "followers" if !project.is_empty() => {
                let mut followers = connection.prepare(
                    "SELECT who FROM follows WHERE kind = 'project' AND thing = ?1 AND who LIKE 'user:%'",
                )?;
                for follower in followers.query_map([project], |row| row.get::<_, String>(0))? {
                    all.insert(follower?);
                }
            }
            // The factory's own news is of no project: every person, each
            // told only where they may hear it (`notify`).
            "everybody" => {
                let mut people = connection.prepare("SELECT 'user:' || id FROM accounts")?;
                for person in people.query_map([], |row| row.get::<_, String>(0))? {
                    all.insert(person?);
                }
            }
            "named" => {
                let body = data.get("body").and_then(Value::as_str).unwrap_or_default();
                let names = crate::channels::mentions(body);
                if let (Some(naming), false) = (naming, names.is_empty()) {
                    all.extend(naming(connection, &names)?.iter().map(kernel::Principal::actor));
                }
            }
            _ => {}
        }
    }
    Ok(all)
}

/// Tells each person's inbox what happened, for the life of the node: from
/// where it had heard to, or, where it never heard anything, from `begun`
/// (where the journal was as the node began, so that what the node says
/// of itself as it starts is heard).
pub async fn tell(
    journal: Journal,
    channels: Channels,
    may: Arc<May>,
    factory: Arc<dyn Factory>,
    begun: Places,
) {
    let changed = channels.inbox.noticed.clone();
    let kept: Option<Value> = journal.kv_get(PLACE.0, PLACE.1).await.ok().flatten();
    let mut place = Some(kept.unwrap_or_else(|| begun.kept()));
    loop {
        let all = channels.journal.db().call(|connection| kinds(connection)).await.unwrap_or_default();
        let all: Vec<NoticeKind> = all.into_iter().filter(|kind| !kind.topic.is_empty()).collect();
        let topics: BTreeSet<&str> = all.iter().map(|kind| kind.topic.as_str()).collect();
        if topics.is_empty() {
            changed.notified().await;
            continue;
        }
        let from = place.as_ref().and_then(Places::from_kept).unwrap_or_else(|| journal.now());
        let mut heard = journal.follow_every(from, topics.into_iter().collect::<Vec<_>>().join(","));
        let mut since = 0;
        loop {
            let event = tokio::select! {
                event = heard.next() => event,
                // A kind changed: what is heard is asked again from where this had heard to.
                () = changed.notified() => break,
            };
            let Ok(event) = event else { return };
            let at = heard.places().kept();
            let of: Vec<&NoticeKind> = all
                .iter()
                .filter(|kind| kind.topic == event.topic && fits(&kind.fits, &event.data))
                .collect();
            let told = match of.is_empty() {
                true => false,
                false => notify(&channels, &may, factory.as_ref(), &of, &event, &at).await,
            };
            place = Some(at.clone());
            since = if told { 0 } else { since + 1 };
            // Where it has heard to is kept now and then besides.
            if since >= 500 {
                let _ = journal.kv_set(PLACE.0, PLACE.1, &at).await;
                since = 0;
            }
        }
    }
}

/// Tells whoever `kinds`, of `event`, are for, and keeps `place` in the
/// same write: whether that was written.
async fn notify(
    channels: &Channels,
    may: &Arc<May>,
    factory: &dyn Factory,
    kinds: &[&NoticeKind],
    event: &Event,
    place: &Value,
) -> bool {
    let project = event.data.get("project").and_then(Value::as_str).unwrap_or_default().to_string();
    let from = event.source.actor.clone().unwrap_or_default();
    // Whose doing it was: a key's is its maker's.
    let by = factory.holder(&from).await.unwrap_or_else(|| from.clone());
    let who = match event.data.get("by_name").and_then(Value::as_str) {
        Some(name) => name.to_string(),
        None if by.is_empty() => "Somebody".to_string(),
        None => factory.called(&by).await,
    };
    let called = if project.is_empty() { String::new() } else { factory.project_called(&project).await };
    let takes = event.source.takes.clone();
    let spec = factory.described(&event.topic);
    let summary = spec.as_ref().map(|spec| spec.summary.clone()).unwrap_or_default();
    let hears = behaviour::events::scope_to_hear(spec.as_ref(), &event.topic).to_string();
    let noticed = Noticed {
        project: (!project.is_empty()).then(|| project.clone()),
        takes: takes.clone(),
        hears: (!hears.is_empty()).then_some(hears),
    };
    let mut tells = Vec::new();
    for kind in kinds {
        let naming = channels.naming.get().cloned();
        let (asked, of, data) = ((*kind).clone(), project.clone(), event.data.clone());
        let found = channels
            .journal
            .db()
            .call(move |connection| whom(connection, naming.as_deref(), &asked, &of, &data));
        let about = opened(&kind.opens, &event.data).unwrap_or_else(|| format!("event:{}", event.seq));
        let opens = about.split_once(':').map_or(about.as_str(), |(_, id)| id);
        let record = ["card:", "record:", "page:"].iter().any(|what| about.starts_with(what));
        let place = if record { opens.to_string() } else { about.clone() };
        let says = words(&kind.says, &summary, &event.data, &who, &called);
        for person in found.await.unwrap_or_default() {
            if (person == by && !kind.own) || !factory.sees(&person, event).await {
                continue;
            }
            tells.push(Tell {
                owner: person,
                kind: Kind::Notice,
                about: about.clone(),
                place: place.clone(),
                from: by.clone(),
                why: kind.kind.clone(),
                says: Some(says.clone()),
                said_by: Some(event.seq.to_string()),
                parts: None,
                agent: None,
                noticed: Some(noticed.clone()),
            });
        }
    }
    let (inbox, may, topic) = (channels.inbox.clone(), may.clone(), event.topic.clone());
    let (place, at) = (place.clone(), event.ts);
    let wrote = channels.journal.write(move |writing| {
        for tell in &tells {
            let held = inbox.held(writing.transaction(), &tell.owner)?;
            if may(&tell.owner, &held, &topic, takes.as_deref()) {
                inbox.tell_in(writing, tell, at)?;
            }
        }
        writing.keep(PLACE.0, PLACE.1, &place)
    });
    wrote.await.is_ok()
}
