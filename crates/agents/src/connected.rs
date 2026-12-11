//! Whether an external agent is connected, or away (decision 0023; `docs/design/external-agents.md`, §1.3).
//!
//! Connected is: at least one event stream (`/api/events`) is open under the credential of an external agent whose
//! slot is in. Nothing else counts: a person, a key, the factory's bot and an agent the factory starts are never
//! connected, and any stream under its credential is, whatever it follows. So connected says a stream is open and no
//! more: a machine that went silent without closing its stream reads as connected until the system gives the
//! connection up.
//!
//! The stream holds what [`Agents::connected`] answers ([`Connected`]) for as long as it is open, and the first of an
//! agent's streams to open and the last to close are each one write of the factory's journal: its row in `kv`
//! ([`CONNECTED`]) and `agent.slot.connected` or `agent.slot.away`. A stream closes wherever its connection's task
//! drops it, which is no place to wait on the journal, so both go through one queue, in the order they happened, as a
//! device's link does (`gateway::hub`). The write that says an agent left asks first, inside the write, whether its
//! slot is still there and external, and writes nothing where it is not.
//!
//! A daemon that stops in order says every agent still connected away in one write before `system.stopped`, sent
//! through the same queue so that whatever was before it in the queue is written first; from then on a stream that
//! closes writes nothing ([`Agents::away_as_it_stops`]). One that stopped without a word left the row as it was when
//! the agent connected, `{ since }` with no `left`: a daemon that starts holds nobody connected, so that agent reads as
//! away, connected until the factory stopped. When that was is not kept, which would take writing on a timer.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock};

use journal::{Journal, Writing, optional};
use kernel::{Principal, PrincipalKind, Source};
use serde_json::{Value, json};
use tokio::sync::{mpsc, oneshot};

use crate::Agents;
use crate::external::{EXTERNAL, Standing};

pub use slotted::external::CONNECTED;

/// Who is connected, as this daemon has counted since it began.
pub(crate) struct Presence {
    journal: Journal,
    /// When this daemon began counting: of anything said before it, whether an agent was connected is not known here.
    pub(crate) began: i64,
    state: Mutex<State>,
    queue: OnceLock<mpsc::UnboundedSender<Said>>,
}

#[derive(Default)]
struct State {
    /// Each connected agent's open streams, by the number each was given, and since when the first was open.
    open: HashMap<String, Open>,
    /// When each agent that was connected under this daemon last left.
    left: HashMap<String, i64>,
    /// The number the next stream is given.
    next: u64,
    /// Whether the daemon is stopping: from then on nothing opens or closes.
    stopped: bool,
}

struct Open {
    streams: HashSet<u64>,
    since: i64,
}

/// A write for the queue to make.
enum Said {
    Connected {
        name: String,
        since: i64,
    },
    Away {
        name: String,
        since: i64,
        left: i64,
    },
    /// Every agent still connected as the daemon stops, and who is told once that is written.
    Stopping {
        agents: Vec<(String, i64)>,
        left: i64,
        done: oneshot::Sender<()>,
    },
}

/// Held by an event stream opened under an external agent's credential, for as long as it is open: while one is
/// held, the agent is connected.
pub struct Connected {
    presence: Arc<Presence>,
    name: String,
    number: u64,
}

impl Drop for Connected {
    fn drop(&mut self) {
        self.presence.closed(&self.name, self.number);
    }
}

impl Presence {
    pub(crate) fn new(journal: Journal) -> Presence {
        let began = journal.now_ms();
        Presence { journal, began, state: Mutex::default(), queue: OnceLock::new() }
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().expect("presence lock")
    }

    /// Counts a stream of `name`'s open: the number it is given, or none where the daemon is stopping.
    fn opened(&self, name: &str) -> Option<u64> {
        let mut state = self.state();
        if state.stopped {
            return None;
        }
        state.next += 1;
        let number = state.next;
        let first = !state.open.contains_key(name);
        let now = self.journal.now_ms();
        let open = state
            .open
            .entry(name.to_string())
            .or_insert_with(|| Open { streams: HashSet::new(), since: now });
        open.streams.insert(number);
        if first {
            // Sent under the lock, so that what is queued is in the order it was counted.
            self.send(Said::Connected { name: name.to_string(), since: now });
        }
        Some(number)
    }

    fn closed(&self, name: &str, number: u64) {
        let mut state = self.state();
        if state.stopped {
            return;
        }
        let Some(open) = state.open.get_mut(name) else { return };
        if !open.streams.remove(&number) || !open.streams.is_empty() {
            return;
        }
        let since = open.since;
        state.open.remove(name);
        let left = self.journal.now_ms();
        state.left.insert(name.to_string(), left);
        self.send(Said::Away { name: name.to_string(), since, left });
    }

    /// Forgets `name`, whose slot is being taken away: a stream of it that closes from now writes nothing.
    pub(crate) fn forget(&self, name: &str) {
        let mut state = self.state();
        state.open.remove(name);
        state.left.remove(name);
    }

    /// Since when `name` is connected, where it is; and when it last left under this daemon, where it did.
    fn of(&self, name: &str) -> (Option<i64>, Option<i64>) {
        let state = self.state();
        (state.open.get(name).map(|open| open.since), state.left.get(name).copied())
    }

    fn send(&self, said: Said) {
        let queue = self.queue.get_or_init(|| {
            let (queue, mut waiting) = mpsc::unbounded_channel::<Said>();
            let journal = self.journal.clone();
            if let Ok(runtime) = tokio::runtime::Handle::try_current() {
                runtime.spawn(async move {
                    while let Some(said) = waiting.recv().await {
                        write(&journal, said).await;
                    }
                });
            }
            queue
        });
        let _ = queue.send(said);
    }

    /// The daemon stops: every agent still counted is said away, after what was queued before; nothing opens or
    /// closes from now. What is waited on until that is written, where anything was ever queued.
    fn stopping(&self) -> Option<oneshot::Receiver<()>> {
        let mut state = self.state();
        state.stopped = true;
        let agents: Vec<(String, i64)> = state.open.drain().map(|(name, open)| (name, open.since)).collect();
        // Nothing was ever queued: there is nothing before this to write, and nobody to say away.
        self.queue.get()?;
        let (done, written) = oneshot::channel();
        self.send(Said::Stopping { agents, left: self.journal.now_ms(), done });
        Some(written)
    }
}

/// Makes one write the queue was sent. Nothing is waited for where the journal shut (a daemon that stops where it was
/// told to), and a write that fails is as one the daemon stopped before: the row says what it said before.
async fn write(journal: &Journal, said: Said) {
    match said {
        Said::Connected { name, since } => {
            let wrote = journal.write(move |writing| {
                let Some(project) = still(writing, &name)? else { return Ok(()) };
                writing.keep(CONNECTED, &name, &json!({ "since": since }))?;
                let data = of(json!({ "slot": name, "since": since }), project);
                writing.say_here("agent.slot.connected", Source::actor(format!("agent:{name}")), data)?;
                Ok(())
            });
            let _ = journal.unless_shut(wrote).await;
        }
        Said::Away { name, since, left } => {
            let wrote = journal.write(move |writing| {
                let source = Source::actor(format!("agent:{name}"));
                away(writing, &name, since, left, source, false)
            });
            let _ = journal.unless_shut(wrote).await;
        }
        Said::Stopping { agents, left, done } => {
            let wrote = journal.write(move |writing| {
                for (name, since) in &agents {
                    away(writing, name, *since, left, Source::actor("system"), true)?;
                }
                Ok(())
            });
            let _ = journal.unless_shut(wrote).await;
            let _ = done.send(());
        }
    }
}

/// Says `name` away inside `writing`, where its slot is still there and external.
fn away(
    writing: &mut Writing<'_>,
    name: &str,
    since: i64,
    left: i64,
    source: Source,
    stopping: bool,
) -> rusqlite::Result<()> {
    let Some(project) = still(writing, name)? else { return Ok(()) };
    writing.keep(CONNECTED, name, &json!({ "since": since, "left": left }))?;
    let mut data = of(json!({ "slot": name, "since": since, "left": left }), project);
    if stopping {
        data["stopping"] = json!(true);
    }
    writing.say_here("agent.slot.away", source, data)?;
    Ok(())
}

/// Whether `name` is still an external agent's slot, read inside the write: the project it is listed with, where it
/// is (`Some(None)` for none).
fn still(writing: &Writing<'_>, name: &str) -> rusqlite::Result<Option<Option<String>>> {
    optional(writing.transaction().query_row(
        "SELECT project FROM slots WHERE name = ?1 AND adapter = ?2",
        [name, EXTERNAL],
        |row| row.get::<_, Option<String>>(0),
    ))
}

fn of(mut data: Value, project: Option<String>) -> Value {
    if let Some(project) = project.filter(|project| !project.is_empty()) {
        data["project"] = json!(project);
    }
    data
}

impl Agents {
    /// What an event stream opened by `who` holds while it is open: where `who` is an external agent whose slot is in,
    /// asking with its own credential, it is connected until the last such stream closes. Nothing for anybody else.
    pub async fn connected(&self, who: &Principal) -> Option<Connected> {
        if who.kind != PrincipalKind::Agent || who.key.is_some() || !self.inner.hand.outside(&who.actor()) {
            return None;
        }
        let slot = self.find(&who.id).await.ok().flatten()?;
        if !slot.external() || !slot.active {
            return None;
        }
        let number = self.inner.presence.opened(&slot.name)?;
        Some(Connected { presence: self.inner.presence.clone(), name: slot.name, number })
    }

    /// Says every external agent still connected away, once, as the daemon stops in order: after serving has stopped
    /// and before anything else of the stop, so that it is said before `system.stopped`. What was queued before it is
    /// written first, and a stream that closes after it writes nothing.
    pub async fn away_as_it_stops(&self) {
        if let Some(written) = self.inner.presence.stopping() {
            let _ = self.inner.journal.unless_shut(written).await;
        }
    }

    /// Whether a stream is open under the credential of the external agent `name` now.
    pub fn is_connected(&self, name: &str) -> bool {
        self.inner.presence.of(name).0.is_some()
    }

    /// Whether an external agent is connected, and when it last was, into how it stands.
    pub(crate) async fn presence_of(&self, name: &str, standing: &mut Standing) -> kernel::Result<()> {
        let (since, left) = self.inner.presence.of(name);
        standing.connected = since;
        if since.is_some() {
            return Ok(());
        }
        if let Some(left) = left {
            standing.last_connected = Some(left);
            return Ok(());
        }
        let kept = self.inner.journal.kv_get(CONNECTED, name).await?.unwrap_or(Value::Null);
        match (kept["left"].as_i64(), kept["since"].as_i64()) {
            (Some(left), _) => standing.last_connected = Some(left),
            // Connected when a daemon stopped without a word: until then, whenever that was.
            (None, Some(since)) => (standing.last_connected, standing.until_stopped) = (Some(since), true),
            (None, None) => {}
        }
        Ok(())
    }
}
