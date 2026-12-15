//! The factory's Agent requests (card 1245): every time an agent was asked, wherever from (a channel's message, a
//! reply, a card, a page or a document, an article's words read beside a page, a council's seat, a blueprint's step),
//! and every time a name of one was said
//! and asked nobody, with why. A table of the factory's own (`@/agent-requests`, `kernel::place::AGENT_REQUESTS`),
//! declared as every node starts, so that a factory has it from its first start and one from before is given it as it
//! starts again; its rows are written by the factory alone (`by_hand: false`), read by whoever may read the agents
//! (`reads: agents:read`), and each held to whoever opens both where it was asked and the agent's project
//! (`kernel::Opens::row_opened`).
//!
//! **Kept from events, as they come** (`Requested::follow`): the name that asked an agent or did not
//! (`agent.named`, said by `agents::named`), and what became of its turn (`agent.turn.queued`, `.started`,
//! `.finished`, `.called_off`, `.handed`, `.again`). What each comes to is [`rows::of`]; each event's rows are written
//! with where the following got to, in one write, so a daemon stopped anywhere writes each once.
//!
//! **Why not a pipeline that fills a table** (`docs/recording.md`): a pipeline is a project's, hears only what may be
//! said from outside (no turn's events, which only the factory says), writes each event's fields as they came, where
//! a row here is how a turn stands as several events say it (waited, worked), and holds a table's rows to whoever may
//! read the table, where one here is held row by row to its place and its agent.
//!
//! **What it leaves out**: what was said in a channel kept to its members, or on a table kept private, is not a row:
//! who may read one is the channel's members or the holders of a scope, which no table's rows are held to. Its
//! channel and the agent's own history keep it.
//!
//! **How long rows are kept** is the factory's setting (`agent-requests`/`keep` of its journal's kv, [`DAYS`] where
//! nothing says): as rows are written, at most once an hour, those asked before then go to the Trash a window at a
//! time (`Collections::expire`), said `agent.requests.expired`.

pub mod events;
pub mod rows;

use std::sync::{Arc, Mutex};

use journal::Journal;
use kernel::place::{AGENT_REQUESTS, FACTORY};
use kernel::{Error, Event, Principal, Result, Source};
use serde_json::{Map, Value, json};
use studio::Studio;
use studio::laid::Wanted;
use studio::window::{Asked as Windowed, Reading};

use crate::rows::{Change, KEY};

/// The table, at the factory's own place: what no resource type may be called (`resources::types::DECLARED_IN_RUST`).
pub const TABLE: &str = AGENT_REQUESTS;

/// Where the following got to, and how long rows are kept, in the factory's journal's kv.
const KV: &str = "agent-requests";
const CURSOR: &str = "cursor";
const KEEP: &str = "keep";

/// Which declaration of the table this program makes: one more each time what it declares changes, so that a factory
/// declared by an earlier program is declared again as it starts.
const DECLARED: u64 = 4;

/// The cell a removal finds the rows of a comment by.
pub use rows::SAID_AT;

/// The most letters of what was said that a row keeps: its first line, so far.
const WORDS: usize = 200;

/// The most rows read at once to find those a cell names.
const FOUND: usize = 200;

/// What a row's words say once what said them was removed.
pub const REMOVED: &str = "(removed with what said it)";

/// How many days a row is kept where nothing says.
pub const DAYS: u32 = 90;

/// The most days that may be said: ten years.
pub const MOST_DAYS: u32 = 3650;

/// How long at least between two trimmings, in milliseconds.
const TRIMMED_EVERY: i64 = 3_600_000;

/// The table, as a behaviour would declare it.
fn declared() -> Map<String, Value> {
    let statuses = rows::STATUSES;
    let colours = json!({
        "not-asked": "grey", "waiting": "yellow", "working": "blue", "answered": "green", "failed": "red",
        "called-off": "brown", "handed": "purple",
    });
    let hidden = json!({ "type": "text", "hidden": true, "quiet": true });
    let number = json!({ "type": "number", "hidden": true, "quiet": true });
    let fields = json!({
        "words": { "type": "text", "quiet": true, "description": "The first line of what asked it" },
        "agent": { "type": "actor", "description": "The agent asked" },
        "status": { "type": "choice", "of": statuses, "colours": colours, "description": "How the ask stands" },
        "from": { "type": "choice", "of": rows::FROM, "description": "Where it was asked from" },
        "asked_by": { "type": "actor", "description": "Who asked it" },
        "where": { "type": "text", "description": "Where it was asked, to open" },
        "article": { "type": "text", "description": "The address of the article whose words it was asked on" },
        "asked_at": { "type": "date", "description": "When it was asked" },
        "picked_at": { "type": "date", "description": "When the agent took it up" },
        "finished_at": { "type": "date", "description": "When it ended" },
        "waited": { "type": "number", "description": "How long it waited to be taken up, in seconds" },
        "worked": { "type": "number", "description": "How long the agent worked on it, in seconds" },
        "answer": { "type": "text", "description": "Where it was answered, to open" },
        "why": { "type": "text", "description": "Why it was not asked, failed or was handed on" },
        "helpers": { "type": "number", "description": "How many helpers its agent's program said it started" },
        "helped": { "type": "text", "quiet": true, "description": "What each helper was given to do" },
        "turn": hidden, "said_at": hidden, "project": hidden, "workspace": hidden, "agent_project": hidden,
        "asked_ms": number, "picked_ms": number,
    });
    let order = json!([
        "words",
        "agent",
        "status",
        "from",
        "asked_by",
        "where",
        "article",
        "asked_at",
        "picked_at",
        "finished_at",
        "waited",
        "worked",
        "answer",
        "why",
        "helpers",
        "helped",
    ]);
    let views = json!({
        // Newest first: a view says what it is sorted by as `sorts`, each column with which way (card 1461).
        "all": { "kind": "table", "sorts": [{ "field": "asked_at", "down": true }] },
        "by agent": { "kind": "table", "group": "agent", "sorts": [{ "field": "asked_at", "down": true }] },
    });
    let mut args = Map::new();
    for (key, value) in [
        ("fields", fields),
        ("order", order),
        ("views", views),
        ("reads", json!("agents:read")),
        ("by_hand", json!(false)),
        ("title", json!("Agent requests")),
        (
            "description",
            json!("Every time an agent was asked, wherever from, and every name of one that asked nobody"),
        ),
    ] {
        args.insert(key.into(), value);
    }
    args
}

/// The keeper of the Agent requests.
#[derive(Clone)]
pub struct Requested {
    journal: Journal,
    studio: Studio,
    /// When rows were last trimmed, in milliseconds: none since the node started.
    trimmed: Arc<Mutex<Option<i64>>>,
}

impl Requested {
    pub fn new(journal: Journal, studio: Studio) -> Requested {
        Requested { journal, studio, trimmed: Arc::new(Mutex::new(None)) }
    }

    /// Declares the table as the node starts, where the factory has none or has it as an earlier program declared
    /// it ([`DECLARED`]): declared again, the views somebody saved beside it stay.
    pub async fn open(&self) -> Result<()> {
        // Where the following begins, written down before anything can be said: the follower is started a moment after
        // the node, and what is asked meanwhile is kept all the same.
        if self.journal.kv_get(KV, CURSOR).await?.is_none() {
            self.journal.kv_set(KV, CURSOR, &self.journal.now().kept()).await?;
        }
        let there = self.studio.collections.find(FACTORY, AGENT_REQUESTS).await?.is_some();
        let declared_as = self.journal.kv_get(KV, "declared").await?.and_then(|said| said.as_u64());
        if there && declared_as == Some(DECLARED) {
            return Ok(());
        }
        let spec = studio::declared(&declared(), "")?;
        self.studio.collections.ensure(FACTORY, TABLE, spec, None, &Principal::system()).await?;
        self.journal.kv_set(KV, "declared", &json!(DECLARED)).await
    }

    /// Keeps the table from the events that say what came of each ask, from where the following last got to (written
    /// down first as the node opens it, so that nothing said while it starts is missed), for as long as the node runs.
    pub async fn follow(self) {
        let cursor = match self.journal.kv_get(KV, CURSOR).await {
            Ok(Some(cursor)) => journal::Places::from_kept(&cursor).unwrap_or_default(),
            _ => {
                let now = self.journal.now();
                let _ = self.journal.kv_set(KV, CURSOR, &now.kept()).await;
                now
            }
        };
        let mut heard = self.journal.follow_every(cursor, rows::HEARD);
        while let Ok(event) = heard.next().await {
            let began = self.journal.now_ms();
            let after = heard.places().kept();
            let kept = match event.is_durable() {
                true => self.keep(&event, after.clone()).await,
                false => Ok(false),
            };
            match kept {
                Ok(true) => {}
                Ok(false) => {
                    let _ = self.journal.kv_set(KV, CURSOR, &after).await;
                }
                // Written nowhere: measured as failing, and passed over, so that one event that cannot be kept holds
                // nothing up.
                Err(_) => {
                    let _ = self.journal.kv_set(KV, CURSOR, &after).await;
                }
            }
            let took = (self.journal.now_ms() - began) as f64;
            self.journal.measure(
                "agent.requests.kept",
                &[("topic", event.topic.as_str())],
                took,
                kept.is_ok(),
            );
        }
    }

    /// Writes what `event` comes to, with where the following got to (`after`) in the same write: whether anything
    /// was written.
    async fn keep(&self, event: &Event, after: Value) -> Result<bool> {
        // A channel kept to its members, or a table kept private, is not a row (see the module's words).
        if event.source.takes.is_some() {
            return Ok(false);
        }
        let Some(key) = rows::key_of(event) else { return Ok(false) };
        let found = self.found(KEY, &key).await?.into_iter().next();
        let changes = match event.topic.as_str() {
            "agent.named" if found.is_none() => {
                let mut named = event.clone();
                named.data["words"] = json!(self.words_of(event).await);
                rows::of(&named, None)
            }
            _ => rows::of(event, found.as_ref().map(|(_, cells)| cells)),
        };
        if changes.is_empty() {
            return Ok(false);
        }
        let mut wanted = Vec::new();
        let mut added = false;
        for change in changes {
            wanted.push(match change {
                Change::Add(cells) => {
                    added = true;
                    Wanted::Add { table: AGENT_REQUESTS.to_string(), cells }
                }
                Change::Update(cells) => match &found {
                    Some((id, _)) => Wanted::Change { id: id.clone(), cells },
                    None => continue,
                },
            });
        }
        let text = after.to_string();
        let also: studio::whole::Also = Box::new(move |writing| {
            writing.transaction().execute(
                "INSERT INTO kv (namespace, key, value) VALUES (?1, ?2, ?3)
                 ON CONFLICT (namespace, key) DO UPDATE SET value = excluded.value",
                [KV, CURSOR, text.as_str()],
            )?;
            Ok(())
        });
        let by = Principal::system();
        self.studio
            .records
            .lay(FACTORY, wanted, (&by, None), Some(also))
            .await
            .map_err(|refused| refused.error)?;
        if added {
            self.trim().await;
        }
        Ok(true)
    }

    /// The rows whose `cell` says `says`, by their ids and cells, at most [`FOUND`]: read as a view held to it is, a
    /// window at a time.
    async fn found(&self, cell: &str, says: &str) -> Result<Vec<(String, Map<String, Value>)>> {
        let view = json!({ "name": "keyed", "kind": "table", "filter": [{ "field": cell, "is": "any", "value": [says] }] });
        let mut asked =
            Windowed { view: Some("keyed".into()), drafted: Some(view), limit: FOUND, ..Windowed::default() };
        let by = Principal::system();
        let (mut found, mut read) = (Vec::new(), Vec::new());
        loop {
            let window = self.studio.records.window(FACTORY, AGENT_REQUESTS, &asked, &by).await?;
            for row in &window.rows {
                if let Some(id) = row["id"].as_str() {
                    found.push((id.to_string(), row["data"].as_object().cloned().unwrap_or_default()));
                }
            }
            // Read on only from a window that stopped looking before its end (`short`), as `rows.keyed` does: a full
            // window says where more begins too, and those are past what is wanted at once.
            match window.after {
                Some(after) if window.short && found.len() < FOUND && !read.contains(&after) => {
                    read.push(after.clone());
                    asked.reading = Reading::After(after);
                    // Each window given its turn, however soon it was read: nothing else waits behind a long walk.
                    tokio::task::yield_now().await;
                }
                _ => return Ok(found),
            }
        }
    }

    /// The first line of what a name was said in, read from the event that said it, as it is now: nothing where its
    /// words were removed, or it is no longer kept.
    async fn words_of(&self, event: &Event) -> String {
        let said = event.data["said"].as_u64().unwrap_or_default();
        let journal = self.journal.of(event.data["said_in"].as_str());
        let asked = journal::EventQuery {
            after: said.saturating_sub(1),
            before: said + 1,
            limit: 1,
            ..Default::default()
        };
        let read = journal.read(asked).await.unwrap_or_default();
        let body = read.first().and_then(|one| one.data["body"].as_str()).unwrap_or_default().to_string();
        let first = body.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or_default();
        first.chars().take(WORDS).collect()
    }

    /// Takes the words out of every row whose `cell` says `says`: of a comment removed (`said_at`, `<record>#<number>`),
    /// or of a channel taken away (`where`), so that what was removed is found in no row, as it is found nowhere else
    /// the factory keeps it (`served::removed`, `agents::heard`'s `forget_channel`). Done again, it does nothing.
    pub async fn forget_words(&self, cell: &str, says: &str) -> Result<usize> {
        // A factory that keeps none (a crate's own suite, with no node to declare it) has nothing to forget.
        if self.studio.collections.find(FACTORY, AGENT_REQUESTS).await?.is_none() {
            return Ok(0);
        }
        let mut forgot = 0;
        loop {
            let found = self.found(cell, says).await?;
            let wanted: Vec<Wanted> = found
                .iter()
                .filter(|(_, cells)| {
                    cells.get("words").and_then(Value::as_str).is_some_and(|words| words != REMOVED)
                })
                .map(|(id, _)| {
                    let mut cells = Map::new();
                    cells.insert("words".into(), json!(REMOVED));
                    Wanted::Change { id: id.clone(), cells }
                })
                .collect();
            if wanted.is_empty() {
                return Ok(forgot);
            }
            forgot += wanted.len();
            let by = Principal::system();
            self.studio
                .records
                .lay(FACTORY, wanted, (&by, None), None)
                .await
                .map_err(|refused| refused.error)?;
        }
    }

    /// How many days rows are kept.
    pub async fn kept(&self) -> u32 {
        match self.journal.kv_get(KV, KEEP).await {
            Ok(Some(kept)) => kept["days"].as_u64().map_or(DAYS, |days| days as u32),
            _ => DAYS,
        }
    }

    /// Says how many days rows are kept, by whoever may change the agents, and trims at once to it.
    pub async fn keep_for(&self, days: u32, by: &Principal) -> Result<u32> {
        by.require("agents:write")?;
        if !(1..=MOST_DAYS).contains(&days) {
            return Err(Error::invalid(format!(
                "agent requests are kept from 1 to {MOST_DAYS} days, and {days} is not among them"
            )));
        }
        self.journal.kv_set(KV, KEEP, &json!({ "days": days, "by": by.actor() })).await?;
        *self.trimmed.lock().expect("trimmed") = None;
        self.trim().await;
        Ok(days)
    }

    /// Sends the rows asked before the days kept to the Trash, a window at a time, at most once an hour.
    async fn trim(&self) {
        let now = self.journal.now_ms();
        {
            let mut trimmed = self.trimmed.lock().expect("trimmed");
            if trimmed.is_some_and(|last| now - last < TRIMMED_EVERY) {
                return;
            }
            *trimmed = Some(now);
        }
        let Ok(table) = self.studio.collections.get(FACTORY, AGENT_REQUESTS).await else { return };
        let cut = now - i64::from(self.kept().await) * 86_400_000;
        // A window is a thousand rows: so many at most each time, so that a trimming long put off takes no hour.
        for _ in 0..20 {
            let also: studio::expired::Said = Box::new(|writing, rows, entry| {
                let data = json!({ "rows": rows, "trash": entry });
                writing.say("agent.requests.expired", Source::actor(Principal::system().actor()), data)?;
                Ok(())
            });
            let expiring = studio::expired::Expiring {
                past: studio::expired::Past::Written(cut),
                most: (1000, 8 << 20),
                trash_days: Some(1),
                also,
                forever: false,
                credit: None,
            };
            match self.studio.collections.expire(&table, expiring, &Principal::system()).await {
                Ok(expired) if expired.rows > 0 => continue,
                _ => break,
            }
        }
    }
}
