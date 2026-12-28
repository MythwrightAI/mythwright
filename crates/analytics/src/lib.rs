//! A table's Analytics, as Notion has a page's: everything that happened
//! to its records ([`feed`]), who looked at it and its records
//! ([`viewed`]), and who did what ([`counted`]). Shown on a board first,
//! and the same for any table.
//!
//! **Nothing is kept for what happened** that history does not keep
//! already: the feed and the counts are read from the lines of the
//! records' histories, by indexes of their own. **Views are kept**, one a
//! viewer a page a half hour, said quietly in the write that keeps each,
//! and only where the factory keeps them (its setting, on where nobody
//! said) and the viewer, where a person, has not said not to keep theirs;
//! a person who said so is not shown among who looked, whatever was kept
//! before. People and agents are counted alike; the factory itself, a
//! device and a step of a blueprint never look.
//!
//! **Reading it takes what reading the table takes** (`may_read`, and a
//! private table's own scope), and it is counted and never scored: no
//! figure here says who did well, and nothing is ranked by a formula.

pub mod actions;
pub mod counted;
pub mod events;
pub mod feed;
pub mod history;
pub mod kinds;
pub mod viewed;

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use journal::Journal;
use kernel::{Error, Principal, PrincipalKind, Result, Source};
use serde_json::{Value, json};
use studio::Studio;

/// Where the settings of views are kept: the factory's small durable state.
pub const NAMESPACE: &str = "views";
/// The factory's word: whether views are kept at all.
const KEPT: &str = "kept";
/// A person's word, after their actor: that their views are not kept.
const OFF: &str = "off:";
/// What saying whether the factory keeps views takes.
pub const MANAGE: &str = "admin";

/// What is said of each counted, and the actions that read what history
/// keeps ([`actions`]).
pub fn register(registry: &mut runner::Registry, analytics: &Analytics) {
    registry.emits(events::events());
    actions::register(registry, analytics.clone());
}

/// What is held in memory of who looked lately, and of the settings.
#[derive(Default)]
struct Memory {
    /// Whether the factory keeps views, once read.
    kept: Option<bool>,
    /// Who said their views are not kept, once read.
    off: Option<HashSet<String>>,
    /// The half hour `seen` is of.
    half: i64,
    /// Each page each viewer was said to look at in that half hour: no write for it again.
    seen: HashSet<(String, String, String, String)>,
}

/// The keeper of every table's Analytics.
#[derive(Clone)]
pub struct Analytics {
    journal: Journal,
    studio: Studio,
    memory: Arc<Mutex<Memory>>,
}

/// A time as a query says it: milliseconds, or how far back from now (`7d`).
pub(crate) fn time_of(said: Option<&String>, now: i64, name: &str) -> Result<Option<i64>> {
    let Some(said) = said.map(|said| said.trim()).filter(|said| !said.is_empty()) else {
        return Ok(None);
    };
    if let Ok(ms) = said.parse::<i64>() {
        return Ok(Some(ms));
    }
    let back = kernel::duration::parse(said).map_err(|why| {
        Error::invalid(format!(
            "`{name}` is a time in milliseconds, or how far back from now, as `7d`: {why}"
        ))
    })?;
    Ok(Some(now - back as i64))
}

/// What `body` says `name` is, `true` or `false`.
fn flag(body: &Value, name: &str) -> Result<bool> {
    body.get(name)
        .and_then(Value::as_bool)
        .ok_or_else(|| Error::invalid(format!("`{name}` is `true` or `false`")))
}

impl Analytics {
    pub fn new(journal: Journal, studio: Studio) -> Self {
        Self { journal, studio, memory: Arc::default() }
    }

    pub(crate) fn now(&self) -> i64 {
        self.journal.clock().now_ms()
    }

    /// The table `name` of `project`, where `by` may read it.
    pub(crate) async fn table(
        &self,
        project: &str,
        name: &str,
        by: &Principal,
    ) -> Result<studio::Collection> {
        let table = self.studio.collections.get(project, name).await?;
        table.may_read(by)?;
        Ok(table)
    }

    /// The column a card is finished in: its board's last. Nothing for a
    /// table that is no board.
    async fn last(&self, project: &str, name: &str) -> Option<String> {
        if name != studio::board::BOARD {
            return None;
        }
        self.studio.board.columns(project).await.ok().and_then(|columns| columns.last().cloned())
    }

    /// Whom `said` names, as an actor: `me`, an actor as it is written, a
    /// person by the name on their account, else an agent of that name.
    pub(crate) async fn actor_of(&self, said: &str, by: &Principal) -> String {
        match said {
            "me" => by.actor(),
            said if said.contains(':') || said == "system" => said.to_string(),
            said => match self.studio.identity.accounts().await {
                Ok(accounts) => accounts
                    .into_iter()
                    .find(|account| account.name.eq_ignore_ascii_case(said))
                    .map_or_else(|| format!("agent:{said}"), |account| format!("user:{}", account.id)),
                Err(_) => format!("agent:{said}"),
            },
        }
    }

    /// A window of everything that happened to the records of a table,
    /// newest first: `before` (the `next` of the window before), `limit`,
    /// and held to `by`, `kind`, `record`, `since` and `until`.
    pub async fn activity(
        &self,
        project: &str,
        name: &str,
        asked: &HashMap<String, String>,
        by: &Principal,
    ) -> Result<Value> {
        let table = self.table(project, name, by).await?;
        let now = self.now();
        if let Some(kind) = asked.get("kind").filter(|kind| !kind.is_empty()) {
            kinds::known(kind).map_err(Error::invalid)?;
        }
        let mut held = feed::Held {
            by: None,
            kinds: asked.get("kind").filter(|kind| !kind.is_empty()).cloned().into_iter().collect(),
            record: asked.get("record").filter(|record| !record.is_empty()).cloned(),
            since: time_of(asked.get("since"), now, "since")?,
            until: time_of(asked.get("until"), now, "until")?,
            placed: history::Placed::of(&table, by),
        };
        if let Some(who) = asked.get("by").filter(|who| !who.is_empty()) {
            held.by = Some(self.actor_of(who, by).await);
        }
        let after =
            asked.get("before").map(|said| feed::After::read(said)).transpose().map_err(Error::invalid)?;
        let limit = match asked.get("limit") {
            Some(said) => {
                said.parse().map_err(|_| Error::invalid("`limit` is how many lines, a whole number"))?
            }
            None => feed::USUAL,
        };
        let (window, last) = self.window((project, name), &table, held, after, limit).await?;
        Ok(json!({ "lines": window.lines, "next": window.next, "finished": last, "kinds": kinds::KINDS }))
    }

    /// A window of the lines of the table `name` of `project` that `held`
    /// takes, newest first, after `after` and at most `limit` (held to
    /// [`feed::MOST`]), each said as whoever reads it is shown it: what a
    /// blueprint's step did by the agent whose decision it was, else by the
    /// bot. And the column a card is finished in, of a board. `table` is
    /// that table, as its reader was let read it.
    pub(crate) async fn window(
        &self,
        (project, name): (&str, &str),
        table: &studio::Collection,
        held: feed::Held,
        after: Option<feed::After>,
        limit: usize,
    ) -> Result<(feed::Window, Option<String>)> {
        let last = self.last(project, name).await;
        let kept = feed::kept_as(
            project,
            name,
            matches!(table.store, studio::Store::Documents | studio::Store::Mockups),
        );
        let ending = last.clone();
        let read =
            self.studio.collections.journal_of(project).db().call(move |connection| {
                feed::read(connection, &kept, &held, after, ending.as_deref(), limit)
            });
        let mut window = read.await?;
        let bot = self.studio.channels.speaker.name();
        for line in &mut window.lines {
            (line.who, line.said) = kernel::worded::as_called(&line.who, &line.said, &line.data, &bot);
        }
        Ok((window, last))
    }

    /// Who looked at a table and its records, by day and by viewer, and
    /// who did what to its records, between `since` and `until` (thirty
    /// days back to now where nothing is said); `offset` is how far the
    /// asker's clock is ahead of the factory's, in minutes, for their days.
    pub async fn summary(
        &self,
        project: &str,
        name: &str,
        asked: &HashMap<String, String>,
        by: &Principal,
    ) -> Result<Value> {
        let table = self.table(project, name, by).await?;
        let now = self.now();
        let since = time_of(asked.get("since"), now, "since")?.unwrap_or(now - 30 * 24 * 3600 * 1000);
        let until = time_of(asked.get("until"), now, "until")?.unwrap_or(now);
        let offset = match asked.get("offset") {
            Some(said) => said.parse::<i64>().map_err(|_| {
                Error::invalid("`offset` is how many minutes the asker's clock is ahead, a whole number")
            })?,
            None => 0,
        } * 60_000;
        let (kept, off) = self.settings().await;
        let hidden = off.clone();
        let last = self.last(project, name).await;
        let ending = last.clone();
        let history = feed::kept_as(
            project,
            name,
            matches!(table.store, studio::Store::Documents | studio::Store::Mockups),
        );
        let (project_, name_) = (project.to_string(), name.to_string());
        let placed = history::Placed::of(&table, by);
        let read = self.studio.collections.journal_of(project).db().call(move |connection| {
            let (placed, span) = (placed.as_ref(), (Some(since), Some(until)));
            let views =
                viewed::read(connection, (&project_, &name_), (since, until, offset), &hidden, placed)?;
            let counts = counted::counted(connection, &history, span, ending.as_deref(), placed)?;
            Ok((views, counts))
        });
        let ((viewers, days), mut counts) = read.await?;
        let mut named = viewers;
        for viewer in &mut named {
            viewer.who =
                studio::history::who(&self.studio.identity, &Source::actor(viewer.viewer.clone())).await;
        }
        let bot = self.studio.channels.speaker.name();
        for count in &mut counts {
            if count.actor == "system" {
                count.who = bot.clone();
            }
        }
        Ok(json!({
            "since": since, "until": until, "finished": last,
            "views": { "kept": kept, "own": !off.contains(&by.actor()), "viewers": named, "days": days },
            "counts": counts,
        }))
    }

    /// Whether the factory keeps views, and who said theirs are not kept.
    async fn settings(&self) -> (bool, HashSet<String>) {
        if let Ok(memory) = self.memory.lock()
            && let (Some(kept), Some(off)) = (memory.kept, &memory.off)
        {
            return (kept, off.clone());
        }
        let listed = self.journal.kv_list(NAMESPACE).await.unwrap_or_default();
        let kept =
            listed.iter().find(|(key, _)| key == KEPT).and_then(|(_, kept)| kept.as_bool()).unwrap_or(true);
        let off: HashSet<String> = listed
            .iter()
            .filter(|(_, off)| off.as_bool() == Some(true))
            .filter_map(|(key, _)| key.strip_prefix(OFF).map(str::to_string))
            .collect();
        if let Ok(mut memory) = self.memory.lock() {
            (memory.kept, memory.off) = (Some(kept), Some(off.clone()));
        }
        (kept, off)
    }

    /// What `by` is told of the settings: whether the factory keeps views,
    /// and whether theirs are, where they are a person.
    pub async fn told(&self, by: &Principal) -> Value {
        let (kept, off) = self.settings().await;
        json!({ "kept": kept, "own": !off.contains(&by.actor()), "may": by.can(MANAGE) })
    }

    /// Says whether views are kept: the factory's (`kept`), or `by`'s own (`keep`).
    pub async fn said(&self, factory: bool, body: &Value, by: &Principal) -> Result<Value> {
        match factory {
            true => self.keep(body, by).await,
            false => self.keep_own(body, by).await,
        }
    }

    /// Says whether the factory keeps views from now on (`{ "kept": false }`): its manager's to say.
    pub async fn keep(&self, body: &Value, by: &Principal) -> Result<Value> {
        by.require(MANAGE)?;
        let kept = flag(body, "kept")?;
        self.settings().await;
        let source = Source::actor(by.actor());
        self.journal
            .write(move |writing| {
                writing.keep(NAMESPACE, KEPT, &json!(kept))?;
                writing.say(events::KEPT, source, json!({ "kept": kept }))
            })
            .await?;
        if let Ok(mut memory) = self.memory.lock() {
            memory.kept = Some(kept);
        }
        Ok(self.told(by).await)
    }

    /// Says whether what `by` looks at is kept, and shown among who looked:
    /// a person's own to say, for themselves alone (`{ "keep": false }`).
    pub async fn keep_own(&self, body: &Value, by: &Principal) -> Result<Value> {
        let keep = flag(body, "keep")?;
        if by.kind != PrincipalKind::User {
            return Err(Error::invalid(
                "only a person says whether what they look at is kept; an agent's views are kept as the factory says",
            ));
        }
        self.settings().await;
        let owner = by.actor();
        let source = Source::actor(owner.clone()).taking(Some(&kernel::principal::own(&owner)));
        let key = format!("{OFF}{owner}");
        let data = json!({ "owner": owner, "keep": keep });
        self.journal
            .write(move |writing| {
                writing.keep(NAMESPACE, &key, &json!(!keep))?;
                writing.say(events::OWN, source, data)
            })
            .await?;
        if let Ok(mut memory) = self.memory.lock()
            && let Some(off) = memory.off.as_mut()
        {
            match keep {
                true => off.remove(&owner),
                false => off.insert(owner),
            };
        }
        Ok(self.told(by).await)
    }

    /// Keeps that the client showed `by` the table `collection` of
    /// `project`, or its record `record`, where they may read it. Of a row
    /// held to a place they do not open, as of one nobody has, nothing is
    /// kept, and they are answered as ever: which it is is not said.
    pub async fn shown(
        &self,
        by: &Principal,
        project: &str,
        collection: &str,
        record: Option<&str>,
    ) -> Result<()> {
        let table = self.table(project, collection, by).await?;
        if table.held_by_place(by)
            && let Some(id) = record.filter(|id| !id.is_empty())
            && self.studio.collections.row_for(&table, id, by).await?.is_none()
        {
            return Ok(());
        }
        self.viewed(by, project, collection, record).await;
        Ok(())
    }

    /// Keeps that `by` looked at the table `collection` of `project`, or at
    /// its record `record`: once in each half hour, where the factory keeps
    /// views and `by` has not said not to keep theirs. A view not kept is
    /// no failure of what was read, and says nothing.
    pub async fn viewed(&self, by: &Principal, project: &str, collection: &str, record: Option<&str>) {
        if !matches!(by.kind, PrincipalKind::User | PrincipalKind::Agent) {
            return;
        }
        let viewer = by.actor();
        let (kept, off) = self.settings().await;
        if !kept || off.contains(&viewer) {
            return;
        }
        let now = self.now();
        let page =
            (project.to_string(), collection.to_string(), record.unwrap_or_default().to_string(), viewer);
        if let Ok(mut memory) = self.memory.lock() {
            if memory.half != viewed::half_of(now) {
                memory.half = viewed::half_of(now);
                memory.seen.clear();
            }
            if !memory.seen.insert(page.clone()) {
                return;
            }
        }
        let Ok(table) = self.studio.collections.get(project, collection).await else { return };
        let source = Source::actor(page.3.clone()).taking(table.reads.as_deref());
        let mut data = json!({ "project": page.0, "collection": page.1, "viewer": page.3 });
        if !page.2.is_empty() {
            data["record"] = json!(page.2);
        }
        let written = self.studio.collections.journal_of(project).write(move |writing| {
            if viewed::keep(writing.transaction(), &page.0, &page.1, &page.2, &page.3, now)? {
                writing.say(events::VIEWED, source, data)?;
            }
            Ok(())
        });
        let took = std::time::Instant::now();
        let ok = written.await.is_ok();
        self.journal.measure_quietly("views.kept", &[], took.elapsed().as_secs_f64() * 1000.0, ok);
    }
}
