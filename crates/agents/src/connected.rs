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
//! The last closing is said away only once its grace has run out with none opened again (`Slot::grace`, the usual
//! [`slotted::external::GRACE`]; card 1373): a program that waits a while, thinks and waits again
//! (`agent connect --wait`) stays connected between its waits, and is not said away and back each time. Until then
//! it reads as connected, and `agent.slot.closed`, kept nowhere, says that its last stream closed and when it is said
//! away. When it is, `left` is when that stream closed, not when the grace ran out. A grace of nothing says it away
//! at once. The grace is waited on the journal's clock, by a task that holds the count only weakly.
//!
//! A daemon that stops in order says every agent still connected away in one write before `system.stopped`, sent
//! through the same queue so that whatever was before it in the queue is written first; from then on a stream that
//! closes writes nothing ([`Agents::away_as_it_stops`]). One within its grace is said away there too, as having left
//! when its last stream closed. One that stopped without a word left the row as it was when the agent connected,
//! `{ since }` with no `left`: a daemon that starts holds nobody connected, so that agent reads as away, connected
//! until the factory stopped. When that was is not kept, which would take writing on a timer.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock, Weak};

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
    /// When each was last counted gone under this daemon: when it left, or when its grace after that ran out.
    gone: HashMap<String, i64>,
    /// The number the next stream is given.
    next: u64,
    /// Whether the daemon is stopping: from then on nothing opens or closes.
    stopped: bool,
}

struct Open {
    streams: HashSet<u64>,
    since: i64,
    /// How long it stays connected once its last stream closes, in milliseconds, as its slot said when one last
    /// opened or it was last changed.
    grace: u64,
    /// Where its last stream has closed and its grace has not run out: the number that closing was given, and when
    /// it closed.
    closed: Option<(u64, i64)>,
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
    /// Every agent still connected as the daemon stops, with since when and when it left (as it stops, or when its
    /// last stream closed for one within its grace), and who is told once that is written.
    Stopping {
        agents: Vec<(String, i64, i64)>,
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

    /// Counts a stream of `name`'s open, whose slot says `grace`: the number it is given, or none where the daemon is
    /// stopping. One opened within the grace of its last closing is the same connection's, and says nothing.
    fn opened(&self, name: &str, grace: u64) -> Option<u64> {
        let mut state = self.state();
        if state.stopped {
            return None;
        }
        state.next += 1;
        let number = state.next;
        let first = !state.open.contains_key(name);
        let now = self.journal.now_ms();
        let open = state.open.entry(name.to_string()).or_insert_with(|| Open {
            streams: HashSet::new(),
            since: now,
            grace,
            closed: None,
        });
        open.streams.insert(number);
        (open.grace, open.closed) = (grace, None);
        if first {
            // Sent under the lock, so that what is queued is in the order it was counted.
            self.send(Said::Connected { name: name.to_string(), since: now });
        }
        Some(number)
    }

    fn closed(self: &Arc<Self>, name: &str, number: u64) {
        let mut state = self.state();
        if state.stopped {
            return;
        }
        state.next += 1;
        let closing = state.next;
        let Some(open) = state.open.get_mut(name) else { return };
        if !open.streams.remove(&number) || !open.streams.is_empty() {
            return;
        }
        let (since, left, grace) = (open.since, self.journal.now_ms(), open.grace);
        if grace > 0 {
            open.closed = Some((closing, left));
            let until = left.saturating_add(grace as i64);
            let data = json!({ "slot": name, "since": since, "closed": left, "until": until });
            self.journal.emit_ephemeral("agent.slot.closed", Source::actor(format!("agent:{name}")), data);
            self.after_grace(name.to_string(), closing, until);
            return;
        }
        self.leaves(&mut state, name, since, left);
    }

    /// Counts `name` gone, having been connected since `since` and left at `left`, and queues saying it away.
    fn leaves(&self, state: &mut State, name: &str, since: i64, left: i64) {
        state.open.remove(name);
        state.left.insert(name.to_string(), left);
        state.gone.insert(name.to_string(), self.journal.now_ms());
        self.send(Said::Away { name: name.to_string(), since, left });
    }

    /// Waits until `until` on the journal's clock, and then says `name` away where its last stream closing is still
    /// `closing`: nothing opened since, it was not forgotten, and the daemon is not stopping. Held weakly, so a
    /// daemon that has gone is not kept by the wait.
    fn after_grace(self: &Arc<Self>, name: String, closing: u64, until: i64) {
        let Ok(runtime) = tokio::runtime::Handle::try_current() else { return };
        let (presence, clock): (Weak<Presence>, _) = (Arc::downgrade(self), self.journal.clock().clone());
        runtime.spawn(async move {
            clock.sleep_until(until).await;
            let Some(presence) = presence.upgrade() else { return };
            let mut state = presence.state();
            if state.stopped {
                return;
            }
            let Some(open) = state.open.get(&name) else { return };
            let Some((_, left)) = open.closed.filter(|(number, _)| *number == closing) else { return };
            let since = open.since;
            presence.leaves(&mut state, &name, since, left);
        });
    }

    /// `name` is stopped, and opens nothing again until it is let in again: it is said away as its last stream
    /// closes, at once where that has closed already, with no grace to wait out.
    pub(crate) fn ends_grace(&self, name: &str) {
        let mut state = self.state();
        if state.stopped {
            return;
        }
        let Some(open) = state.open.get_mut(name) else { return };
        open.grace = 0;
        if let Some((_, left)) = open.closed {
            let since = open.since;
            self.leaves(&mut state, name, since, left);
        }
    }

    /// `name`'s slot now says `grace`: from its next closing, where it is counted connected.
    pub(crate) fn regrace(&self, name: &str, grace: u64) {
        if let Some(open) = self.state().open.get_mut(name) {
            open.grace = grace;
        }
    }

    /// Forgets `name`, whose slot is being taken away: a stream of it that closes from now writes nothing.
    pub(crate) fn forget(&self, name: &str) {
        let mut state = self.state();
        state.open.remove(name);
        state.left.remove(name);
        state.gone.remove(name);
    }

    /// Whether `name` was counted connected at `at` under this daemon, its grace included: what was said to it then
    /// was said while it was there.
    pub(crate) fn there_at(&self, name: &str, at: i64) -> bool {
        let state = self.state();
        state.open.contains_key(name) || state.gone.get(name).is_some_and(|gone| *gone > at)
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
        let now = self.journal.now_ms();
        let left = |open: &Open| open.closed.map_or(now, |(_, closed)| closed);
        let agents: Vec<(String, i64, i64)> =
            state.open.drain().map(|(name, open)| (name, open.since, left(&open))).collect();
        // Nothing was ever queued: there is nothing before this to write, and nobody to say away.
        self.queue.get()?;
        let (done, written) = oneshot::channel();
        self.send(Said::Stopping { agents, done });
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
        Said::Stopping { agents, done } => {
            let wrote = journal.write(move |writing| {
                for (name, since, left) in &agents {
                    away(writing, name, *since, *left, Source::actor("system"), true)?;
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
        let grace = slotted::external::grace_of(&slot);
        let number = self.inner.presence.opened(&slot.name, grace)?;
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
