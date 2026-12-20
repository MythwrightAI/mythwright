//! A topic's page written by several at once, as Google Docs is: what the
//! daemon holds of each document of it that is open, in memory alone, and
//! is the one authority over.
//!
//! **Steps.** Each document open somewhere (a topic's body, its summary) is a
//! room: the text the page last saved (`base`, at version `based`) and every
//! step sent since, each numbered by the version it makes. A page sends its
//! steps at the version it has; the room takes them only at its own
//! version, and refuses a page that is behind, handing it the steps it has
//! not seen, which it puts under its own and sends again. Every step taken
//! is passed on to whoever may read the page (`topic.live.steps`, never
//! kept). What a step says is the client's (a ProseMirror step, as JSON): the
//! daemon keeps and hands it on, and reads nothing of it.
//!
//! **Saving** stays as `Topics::save` makes it: one page of those writing a
//! document saves it, at a version, and the room then holds what the document
//! says at that version as its base, which a page joining goes from (the text
//! saved, or, where that holds steps of the page's own the room had not yet
//! taken, the text the save names as the room's there: card 1063); the steps it takes in are kept a
//! while for a page still behind it, handed them as any page behind is (card
//! 1005: told to join afresh, such a page put back the saved text over what
//! it had typed). A whole text saved by any other
//! door (an agent's) is put together with the page's by that save.
//!
//! **Rewritten by another door** while the room stands: the room remembers the text the page was kept as when it last
//! knew (`kept`), and one that joins a room whose page is kept as another is handed the room only where somebody is in
//! it to put the two together (card 1687). Nobody heard from lately, the room is made afresh from what is kept. Somebody
//! counted in it has a moment to bring the rewrite ([`BROUGHT_WITHIN_MS`]). Steps sent before the rewrite say
//! nothing about whether that page is still open. A room made afresh has another name:
//! a page still in the one before is told to
//! join afresh as it next sends, and saves what it shows first.
//!
//! **Who is here** (`topic.live.here`) is never kept: each page says where its
//! cursor and its selection are, by the positions of the document at its
//! version, and that it goes; one not heard from for `GONE_AFTER_MS` is
//! counted gone the next time anyone asks.
//!
//! A project's design canvas (D8, `crate::designs`) is a room of the same
//! kind for who is here: each page says where on the canvas it is (its
//! page, pointer, selection and view: `canvas`), and nothing of steps.
//!
//! Nothing of it outlives the daemon: started again, it has no rooms, and a
//! page that sends to one that is not there, or at a version it never made,
//! is told to read the page again and join afresh.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// How many rooms were made in this daemon's life: a room's name is made of one of these and of what is drawn at random
/// for each, so that it is never another's, in this life or the one before.
static NAMES: AtomicU64 = AtomicU64::new(1);

use serde_json::{Value, json};
use tokio::sync::Notify;

/// How long a page may go unheard from before it is counted gone.
pub const GONE_AFTER_MS: i64 = 60_000;
/// How long whoever joins a page rewritten by another door (an agent's whole text) waits for a page counted in it to
/// put what was written into the room (card 1687): an open one does at once, as it hears of the change, and one that
/// went without saying so never does.
pub const BROUGHT_WITHIN_MS: i64 = 2_000;
/// The most steps a room holds unsaved: a page that sends more is asked to save first.
pub const MOST_STEPS: usize = 20_000;
/// How many steps a room keeps from before its base, for a page still behind a save (card 1005): one that sent its
/// own at a version the save went past is handed what it has not seen, as any page behind is, and not told to join
/// afresh, which put back over what it had typed the text the room was saved as.
pub const KEPT_BEHIND: u64 = 2_000;

/// One step taken: the version it made, what it says, and which page sent it.
#[derive(Clone, Debug)]
pub struct Stepped {
    pub version: u64,
    pub step: Value,
    pub client: String,
}

/// Where a page says it is: the document its cursor is in, where the other end of its selection and its cursor are,
/// and the version of the document those are at.
pub type Said = (Option<String>, Option<u64>, Option<u64>, u64);

/// Somebody with a page open: who, by which page, and where in which document.
#[derive(Clone, Debug)]
pub struct Here {
    pub client: String,
    pub actor: String,
    pub name: String,
    /// The document their cursor is in, and where it and their selection's other end are, at `version`.
    pub field: Option<String>,
    pub anchor: Option<u64>,
    pub head: Option<u64>,
    pub version: u64,
    /// When they were last heard from.
    pub at: i64,
    pub agent: bool,
    /// Whether they may write it: only somebody who may is among those who save it.
    pub writes: bool,
    /// Where they are on a design's canvas, as their page says it (`crate::designs`): nothing on a topic's page.
    pub canvas: Option<Value>,
}

impl Here {
    pub fn said(&self) -> Value {
        let mut said = json!({
            "client": self.client, "by": self.actor, "name": self.name, "field": self.field,
            "anchor": self.anchor, "head": self.head, "version": self.version, "agent": self.agent,
            "writes": self.writes,
        });
        if let Some(canvas) = &self.canvas {
            said["canvas"] = canvas.clone();
        }
        said
    }
}

#[derive(Default)]
struct Room {
    /// What the room is called, made as it is: a page that has another's versions (the daemon was started again since,
    /// or every page left and it was let go) is to join afresh.
    name: String,
    version: u64,
    based: u64,
    base: String,
    /// The text the page was kept as when the room last knew: another kept now was written by another door.
    kept: String,
    /// A rewrite already on disk when an editor sent steps, even before another page joined.
    rewrite: Option<String>,
    /// The document `base` is, where the page that saved it said it was not what its text is read as: what a page that
    /// joins goes from.
    doc: Option<Value>,
    /// The steps after `from`: those after `based` are unsaved, and those before it are kept for a page still behind.
    steps: Vec<Stepped>,
    from: u64,
}

/// What joining a document hands a page: the text the steps go from, the version that text is at, the steps since, and
/// the version they come to.
#[derive(Clone, Debug)]
pub struct Joined {
    pub room: String,
    pub base: String,
    pub based: u64,
    /// The document the base is, where its text is read as another (the client's JSON): what the page goes from.
    pub doc: Option<Value>,
    pub steps: Vec<Stepped>,
    pub version: u64,
}

/// Why steps were not taken.
#[derive(Clone, Debug)]
pub enum Refused {
    /// The page is behind: these are the steps it has not seen, to the version the room is at.
    Behind { steps: Vec<Stepped>, version: u64 },
    /// The room does not know the version the page says (it was started again, or the page is from another time): the
    /// page reads the topic again and joins afresh.
    Unknown,
    /// Too much is unsaved: the page saves first.
    Full,
}

/// Every document open somewhere, and who is here, of every topic: in memory, for the daemon's life.
#[derive(Clone, Default)]
pub struct Rooms {
    rooms: Arc<Mutex<HashMap<(String, String), Room>>>,
    here: Arc<Mutex<HashMap<String, HashMap<String, Here>>>>,
    /// What a sitting last saved of a document, as it is kept (`Topics::save`), by the topic and the field: the
    /// sitting's own, which a later save of the same sitting is newer than (card 847).
    own: Arc<Mutex<HashMap<(String, String), Own>>>,
    /// Told as a room is sent steps or is saved: what one that waits to join it wakes for.
    stirred: Arc<Notify>,
}

/// The sitting that saved a document last, and what the document read as once it had.
type Own = (String, String);

fn locked<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl Rooms {
    /// Joins `field` of `topic`, whose text as saved is `saved`, as the page `client`: the room is made from that where
    /// there is none, or where the one there is of a text written over since and nobody is left in it to put the two
    /// together. Nothing while somebody counted in it is waited for, who may yet; `waited`: no longer.
    pub fn join(
        &self,
        (topic, field): (&str, &str),
        saved: &str,
        client: &str,
        now_ms: i64,
        waited: bool,
    ) -> Option<Joined> {
        let others = locked(&self.here).get(topic).is_some_and(|all| {
            all.values().any(|one| one.client != client && now_ms - one.at <= GONE_AFTER_MS)
        });
        let mut rooms = locked(&self.rooms);
        let at = (topic.to_string(), field.to_string());
        let text = saved.trim_end();
        if rooms.get(&at).is_some_and(|room| {
            room.kept.trim_end() != text && (!others || room.rewrite.as_deref() != Some(text))
        }) {
            if others && !waited {
                return None;
            }
            rooms.remove(&at);
        }
        let room = rooms.entry(at).or_insert_with(|| Room {
            name: format!(
                "r-{}-{}",
                NAMES.fetch_add(1, Ordering::Relaxed),
                kernel::id::random_below(1 << 40)
            ),
            base: saved.to_string(),
            kept: saved.to_string(),
            ..Room::default()
        });
        Some(Joined {
            room: room.name.clone(),
            base: room.base.clone(),
            based: room.based,
            doc: room.doc.clone(),
            steps: room.steps.iter().filter(|one| one.version > room.based).cloned().collect(),
            version: room.version,
        })
    }

    /// What tells one that waits to join a room that some room was sent steps or saved: asked for before looking, since
    /// it hears whatever is told from when it was asked for.
    pub fn stirred(&self) -> tokio::sync::futures::OwnedNotified {
        Arc::clone(&self.stirred).notified_owned()
    }

    /// Takes `steps` sent by `client` at `version` of the room `name`: the version they come to, or why not. Steps
    /// sent to a room of another name (one let go of, or of the daemon's life before) are to be sent afresh.
    pub fn send(
        &self,
        topic: &str,
        field: &str,
        saved: &str,
        (name, client): (&str, &str),
        version: u64,
        steps: Vec<Value>,
    ) -> Result<(u64, Vec<Stepped>), Refused> {
        let mut rooms = locked(&self.rooms);
        if rooms.get(&(topic.to_string(), field.to_string())).is_some_and(|room| room.name != name) {
            return Err(Refused::Unknown);
        }
        let Some(room) = rooms.get_mut(&(topic.to_string(), field.to_string())) else {
            return Err(Refused::Unknown);
        };
        if version > room.version || version < room.from {
            return Err(Refused::Unknown);
        }
        if version < room.version {
            let since = room.steps.iter().filter(|one| one.version > version).cloned().collect();
            return Err(Refused::Behind { steps: since, version: room.version });
        }
        let unsaved = room.steps.iter().filter(|one| one.version > room.based).count();
        if unsaved + steps.len() > MOST_STEPS {
            return Err(Refused::Full);
        }
        let taken: Vec<Stepped> = steps
            .into_iter()
            .enumerate()
            .map(|(at, step)| Stepped { version: version + at as u64 + 1, step, client: client.to_string() })
            .collect();
        // An empty catch-up request says nothing about whether the editor has brought the rewrite.
        if !taken.is_empty() {
            let text = saved.trim_end();
            room.rewrite = (room.kept.trim_end() != text).then(|| text.to_string());
        }
        room.version += taken.len() as u64;
        room.steps.extend(taken.iter().cloned());
        self.stirred.notify_waiters();
        Ok((room.version, taken))
    }

    /// The document was saved as `text` at `version` of the room `name`: that is the room's base now, which a page that
    /// joins goes from; the steps up to it are kept for a page still behind it, at most [`KEPT_BEHIND`] of them.
    /// A save at a version the room has gone past, or does not know, changes nothing of it. `doc`: the document the
    /// text is, where the page said its text is read as another; `kept`: what the page is kept as with it.
    pub fn saved(
        &self,
        (topic, field): (&str, &str),
        (name, version): (&str, u64),
        (text, doc): (&str, Option<&Value>),
        kept: &str,
    ) {
        let mut rooms = locked(&self.rooms);
        let Some(room) = rooms.get_mut(&(topic.to_string(), field.to_string())) else { return };
        // A save at a version of a room let go of (the daemon started again since) says nothing of this one's.
        if room.name != name || version < room.based || version > room.version {
            return;
        }
        room.base = text.to_string();
        room.kept = kept.to_string();
        room.rewrite = None;
        room.doc = doc.cloned();
        room.based = version;
        // Those before it are kept a while for a page behind, which is handed them as any page behind is.
        room.from = room.from.max(version.saturating_sub(KEPT_BEHIND));
        let from = room.from;
        room.steps.retain(|one| one.version > from);
        self.stirred.notify_waiters();
    }

    /// `sitting` saved `field` of `topic` as it then reads `kept`, nothing else put into it; or, with no sitting, the
    /// document was saved otherwise, and no sitting's text is the one kept.
    pub fn wrote(&self, topic: &str, field: &str, sitting: Option<&str>, kept: &str) {
        let mut own = locked(&self.own);
        let key = (topic.to_string(), field.to_string());
        match sitting {
            Some(sitting) => own.insert(key, (sitting.to_string(), kept.to_string())),
            None => own.remove(&key),
        };
    }

    /// Whether `there`, what `field` of `topic` reads now, is what `sitting` itself last saved of it.
    pub fn own(&self, topic: &str, field: &str, sitting: &str, there: &str) -> bool {
        locked(&self.own)
            .get(&(topic.to_string(), field.to_string()))
            .is_some_and(|(by, kept)| by == sitting && kept == there)
    }

    /// The version a room is at, where there is one.
    pub fn version(&self, topic: &str, field: &str) -> Option<u64> {
        locked(&self.rooms).get(&(topic.to_string(), field.to_string())).map(|room| room.version)
    }

    /// Somebody is here, or here somewhere else in it now: what is said of them.
    pub fn here(&self, topic: &str, now: Here) -> Value {
        let said = now.said();
        locked(&self.here).entry(topic.to_string()).or_default().insert(now.client.clone(), now);
        said
    }

    /// A page of the topic went: the rooms nobody is in are let go of, unsaved steps and all (the page saves as it goes).
    /// One not heard from for [`GONE_AFTER_MS`] is in none.
    pub fn gone(&self, topic: &str, client: &str, now_ms: i64) {
        let mut here = locked(&self.here);
        let empty = here.get_mut(topic).is_some_and(|all| {
            all.retain(|name, one| name != client && now_ms - one.at <= GONE_AFTER_MS);
            all.is_empty()
        });
        if empty {
            here.remove(topic);
            locked(&self.rooms).retain(|(one, _), _| one != topic);
        }
    }

    /// Who is here now, those not heard from for [`GONE_AFTER_MS`] counted gone.
    pub fn present(&self, topic: &str, now_ms: i64) -> Vec<Value> {
        let mut here = locked(&self.here);
        let Some(all) = here.get_mut(topic) else { return Vec::new() };
        all.retain(|_, one| now_ms - one.at <= GONE_AFTER_MS);
        let mut said: Vec<&Here> = all.values().collect();
        said.sort_by(|one, other| one.client.cmp(&other.client));
        said.into_iter().map(Here::said).collect()
    }
}

// What a request to the daemon says of a page written with others, read here and not in its routes, which
// were at their ceiling.

/// The room a page writing with others saves from, the version of it, and what the document says there where that is
/// not the text saved: `{"room": "…", "version": 3}`, or with `"text"`.
pub struct SavedAt {
    pub room: String,
    pub version: u64,
    /// What the document says at `version`, where the text saved holds steps of the page's own the room had not yet
    /// taken (card 1063): a page that joined from the text saved would do those steps again.
    pub text: Option<String>,
    /// The document itself at `version`, where its text is read as another document (card 1209): what a page that
    /// joins goes from.
    pub doc: Option<Value>,
}

/// What a save says of the room it saves from (`live`), where it says it.
pub fn asked(body: &Value) -> Result<Option<SavedAt>, kernel::Error> {
    let Some(said) = body.get("live").filter(|said| !said.is_null()) else { return Ok(None) };
    let text = match said.get("text") {
        None | Some(Value::Null) => None,
        Some(Value::String(text)) => Some(text.clone()),
        Some(_) => {
            return Err(kernel::Error::invalid(
                "`live.text` is what the document says at the version named, as text",
            ));
        }
    };
    let doc = match said.get("doc") {
        None | Some(Value::Null) => None,
        Some(doc @ Value::Object(_)) => Some(doc.clone()),
        Some(_) => {
            return Err(kernel::Error::invalid(
                "`live.doc` is the document at the version named, as the page's editor writes one (an object)",
            ));
        }
    };
    match (said.get("room").and_then(Value::as_str), number(said, "version")?) {
        (Some(room), Some(version)) => Ok(Some(SavedAt { room: room.to_string(), version, text, doc })),
        _ => Err(kernel::Error::invalid(
            "`live` says the room a page writing with others saves from and its version there: \
             `{\"room\": \"…\", \"version\": 3}`",
        )),
    }
}

/// The documents a save sends that a room may be of; refused where it names one text for the room and sends several.
pub fn documents(
    fields: &serde_json::Map<String, Value>,
    at: Option<&SavedAt>,
) -> Result<Vec<&'static str>, kernel::Error> {
    let documents: Vec<&'static str> = ["body", "summary", typed::paged::PAGE]
        .into_iter()
        .filter(|field| fields.contains_key(*field))
        .collect();
    if at.is_some_and(|at| at.text.is_some() || at.doc.is_some()) && documents.len() > 1 {
        return Err(kernel::Error::invalid(
            "`live.text` and `live.doc` are what one document says at the version named: save one document at a time \
             with them",
        ));
    }
    Ok(documents)
}

impl Rooms {
    /// A save of `documents` (as `sent`) came to `record`: the room of each holds what it says at the version named,
    /// which is the text the save names (`text`) where the text saved holds steps the room had not yet taken (card
    /// 1063), and otherwise what was kept, where it was written as it was sent.
    pub fn saved_as(
        &self,
        record: &studio::Record,
        sent: &serde_json::Map<String, Value>,
        documents: &[&str],
        at: &SavedAt,
    ) {
        for field in documents {
            let kept = record.data.get(*field).and_then(Value::as_str);
            let text = match (&at.text, kept) {
                (Some(text), _) => text,
                (None, Some(kept)) if sent.get(*field).and_then(Value::as_str) == Some(kept) => kept,
                _ => continue,
            };
            let room = (at.room.as_str(), at.version);
            self.saved((&record.id, field), room, (text, at.doc.as_ref()), kept.unwrap_or_default());
        }
    }
}

/// A whole number of nought or more `body` says under `key`, where it says one.
pub fn number(body: &Value, key: &str) -> Result<Option<u64>, kernel::Error> {
    match body.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(said) => said
            .as_u64()
            .map(Some)
            .ok_or_else(|| kernel::Error::invalid(format!("`{key}` is a whole number of nought or more"))),
    }
}
