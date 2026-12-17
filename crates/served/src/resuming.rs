//! A daemon answers while it takes up what it was doing.
//!
//! A daemon that starts again takes up what the one before it left: the
//! services and commands that were running, each instance and its runs,
//! the agents and the links to other devices. That took a fifth to half a
//! second at a hundred cards in flight, and longer with more, and nothing
//! was answered meanwhile. So it listens first (`api::Node::start`),
//! and while it takes up:
//!
//! - What is read is answered, from what is written. What reads a
//!   conductor that is taking up what it keeps waits for that conductor,
//!   as it would for one started again by itself.
//! - What changes anything waits until it is done, and is then answered
//!   as it would have been had it come a moment later: any write may be
//!   heard by a handler of an instance not yet in hand, and a daemon that
//!   took up before answering anybody is what every play of a restart
//!   was played against. Waited for rather than refused, since a client
//!   that is refused has to ask again and one that waits a moment does
//!   not; and a request sent just before is answered the same way.
//! - `/api/meta` and `/api/fleet` say that it is taking up and how far
//!   ([`Resuming::said`]), which is what `status` prints.
//! - `system.started` is emitted once it is done, before anything that
//!   waited is let through.
//!
//! A start that fails part way answers what waited with why, and stops:
//! however it ends short of done, by an error at any step or by being
//! dropped, what it holds is let go of as failed ([`Settling`]), and no
//! write waits for ever on a start that is over.
//!
//! It came out of the daemon (`api`) when that crate was at its ceiling:
//! what holds a request is handed what is being taken up, and `api`
//! offers it as `api::resuming` and holds each request by it.

use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use axum::Json;
use axum::extract::Request;
use axum::http::{Method, StatusCode, header::UPGRADE};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use runner::Engine;
use serde_json::{Value, json};

/// What a daemon taking up is doing now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Doing {
    /// Not yet begun: it was started a moment ago.
    #[default]
    Beginning,
    /// Finding the services and commands that were running.
    Services,
    /// Taking up each instance and its runs.
    Processes,
    /// Starting the agents and the links to other devices.
    Agents,
}

/// How far a daemon has come in taking up what it was doing, for as long
/// as it is.
#[derive(Default)]
pub struct Resuming {
    doing: Mutex<Doing>,
    /// Once it is over: what it came to, an error where it failed.
    over: Mutex<Option<Result<(), String>>>,
    ended: AtomicBool,
    /// Whether it came out well: only then is a write let through at once.
    up: AtomicBool,
    told: tokio::sync::Notify,
    /// Where a test holds the start, told of each request held.
    held: OnceLock<Arc<Held>>,
    /// Where the start's time went, phase by phase (`crate::started`).
    phases: OnceLock<Arc<crate::started::Phases>>,
}

impl Resuming {
    /// Has a test that holds the start told of each request held.
    pub fn tells(&self, held: Arc<Held>) {
        let _ = self.held.set(held);
    }

    /// Says what it is doing now.
    pub fn now(&self, doing: Doing) {
        *self.doing.lock().expect("resuming lock") = doing;
    }

    /// Keeps the phases of the start, marked from before the node was
    /// made, to be marked on as it takes up.
    pub fn keeps(&self, phases: Arc<crate::started::Phases>) {
        let _ = self.phases.set(phases);
    }

    /// Marks the end of a phase of the start, where it keeps them.
    pub fn mark(&self, name: &'static str) {
        if let Some(phases) = self.phases.get() {
            phases.mark(name);
        }
    }

    /// Where the start's time went (`crate::started::Phases::said`), so far
    /// while it takes up: nothing where it kept none.
    pub fn started(&self) -> Value {
        self.phases.get().map_or(Value::Null, |phases| phases.said())
    }

    /// Says it is over, as it came out, and lets through what waited.
    pub fn ends(&self, came: Result<(), String>) {
        let up = came.is_ok();
        *self.over.lock().expect("resuming lock") = Some(came);
        self.up.store(up, Ordering::SeqCst);
        self.ended.store(true, Ordering::SeqCst);
        self.told.notify_waiters();
    }

    /// What settles everything held however the start ends ([`Settling`]):
    /// made as the start begins to answer, and told it is up at its end.
    pub fn settling(&self) -> Settling<'_> {
        Settling { resuming: self, armed: true }
    }

    /// Whether it is over.
    pub fn is_over(&self) -> bool {
        self.ended.load(Ordering::SeqCst)
    }

    /// Whether it is over and came out well: what a write is let through at once by. One over and failed is not
    /// up, and a write that comes to the door after it is refused as one held was.
    pub fn is_up(&self) -> bool {
        self.up.load(Ordering::SeqCst)
    }

    /// Waits until it is over, and says how it came out.
    pub async fn over(&self) -> Result<(), String> {
        loop {
            // Listening before looking, so that its ending in between is heard.
            let told = self.told.notified();
            tokio::pin!(told);
            told.as_mut().enable();
            if let Some(came) = self.over.lock().expect("resuming lock").clone() {
                return came;
            }
            told.await;
        }
    }

    /// What is said of it: nothing once it is over, and otherwise what it
    /// is doing, how far it has come and a sentence that says so.
    pub fn said(&self, engine: &Engine) -> Value {
        if self.is_over() {
            return Value::Null;
        }
        let doing = *self.doing.lock().expect("resuming lock");
        let far = engine.how_far();
        let (what, sentence) = match doing {
            Doing::Beginning => ("beginning", "beginning".to_string()),
            Doing::Services => {
                ("services", "finding the services and commands that were running".to_string())
            }
            Doing::Processes => (
                "instances",
                format!(
                    "taking up instances: {} so far, from {} of {} journals",
                    far.processes, far.up, far.conductors
                ),
            ),
            Doing::Agents => ("agents", "starting its agents and its links to other devices".to_string()),
        };
        json!({
            "doing": what,
            "instances": far.processes,
            "journals": far.conductors,
            "journals_done": far.up,
            "says": format!(
                "It is still taking up what it was doing when it stopped ({sentence}). What is read is \
                 answered now; what changes anything waits until it is done."
            ),
        })
    }
}

/// Settles what a start holds however the start ends. Told it is up
/// ([`Settling::up`]), it lets everything through; dropped before that,
/// by an error at any step or by the start itself being dropped, it ends
/// the start as failed, so that every write held at the door is answered
/// so and does nothing, rather than waiting for a start that is over.
pub struct Settling<'a> {
    resuming: &'a Resuming,
    armed: bool,
}

impl Settling<'_> {
    /// The start is up: what waited is let through.
    pub fn up(mut self) {
        self.armed = false;
        self.resuming.ends(Ok(()));
    }
}

impl Drop for Settling<'_> {
    fn drop(&mut self) {
        // One that failed and said why has already said so.
        if self.armed && !self.resuming.is_over() {
            self.resuming.ends(Err("its start ended before it had taken up what it was doing".to_string()));
        }
    }
}

/// Whether a request may change something: anything but a read, and a
/// read that would become something else.
fn changes(request: &Request) -> bool {
    !matches!(*request.method(), Method::GET | Method::HEAD | Method::OPTIONS)
        || request.headers().contains_key(UPGRADE)
}

/// Holds what may change anything until the daemon has taken up what it
/// was doing (`resuming`); lets everything else through at once.
pub async fn holds(resuming: &Resuming, request: Request, next: Next) -> Response {
    if resuming.is_up() || !changes(&request) {
        return next.run(request).await;
    }
    if let Some(held) = resuming.held.get() {
        held.waiting.add_permits(1);
    }
    let over = resuming.over().await;
    if let Some(held) = resuming.held.get() {
        held.let_go.add_permits(1);
    }
    match over {
        Ok(()) => next.run(request).await,
        Err(why) => {
            let message = format!(
                "the daemon could not take up what it was doing when it stopped, and is stopping: {why}. \
                 Its own terminal, or its log, says the rest; `{} up` starts it again.",
                brand::CLI
            );
            let body = json!({ "error": { "kind": "unavailable", "message": message } });
            (StatusCode::SERVICE_UNAVAILABLE, Json(body)).into_response()
        }
    }
}

/// A start held as it is about to take up what it was doing, already
/// answering, for a test to ask it things meanwhile and then let it go
/// on. Never said for a factory that is run.
pub struct Held {
    at: Mutex<Option<SocketAddr>>,
    reached: tokio::sync::Notify,
    go: tokio::sync::Notify,
    /// A permit for each request held until the start is over.
    waiting: tokio::sync::Semaphore,
    /// A permit for each request held that the start's end let go of.
    let_go: tokio::sync::Semaphore,
    /// Why the start is to fail once it has taken up, where a test says it is to.
    late: Mutex<Option<String>>,
}

impl Default for Held {
    fn default() -> Self {
        Held {
            at: Mutex::default(),
            reached: tokio::sync::Notify::new(),
            go: tokio::sync::Notify::new(),
            waiting: tokio::sync::Semaphore::new(0),
            let_go: tokio::sync::Semaphore::new(0),
            late: Mutex::default(),
        }
    }
}

impl Held {
    /// Waits until another request is held until the start is over.
    pub async fn holds_one(&self) {
        self.waiting.acquire().await.expect("never closed").forget();
    }

    /// Waits until a request held is let go of, as the start ends however it ends.
    pub async fn lets_one_go(&self) {
        self.let_go.acquire().await.expect("never closed").forget();
    }

    /// Has the start fail once it has taken up what it was doing, as one
    /// whose last steps fail would, saying `why`.
    pub fn fails_late(&self, why: &str) {
        *self.late.lock().expect("held lock") = Some(why.to_string());
    }

    /// For the start: why it is to fail once it has taken up, if it is.
    pub fn late(&self) -> Option<String> {
        self.late.lock().expect("held lock").clone()
    }

    /// Waits until a start has reached the place and answers there: the
    /// address it answers at.
    pub async fn reached(&self) -> SocketAddr {
        self.reached.notified().await;
        self.at.lock().expect("held lock").expect("said where it answers before it said it reached the place")
    }

    /// Lets the start go on.
    pub fn go(&self) {
        self.go.notify_one();
    }

    /// For the start: says it is here, at `addr`, and waits to be let go.
    pub async fn here(&self, addr: SocketAddr) {
        *self.at.lock().expect("held lock") = Some(addr);
        self.reached.notify_one();
        self.go.notified().await;
    }
}
