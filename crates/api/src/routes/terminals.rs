//! A shell belongs to a page. Other sessions of the same person may
//! see and end it, but cannot attach to it or send it input.
use crate::{
    http::{ApiError, ApiResult},
    state::{App, PAGE_KEY},
};
use axum::{
    Json, Router,
    body::Bytes,
    extract::{FromRequestParts, Path, State},
    http::request::Parts,
    response::sse::{Event, KeepAlive, Sse},
    routing::{get, post},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use futures_util::Stream;
use kernel::{Error, Principal};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{HashMap, VecDeque};
use std::convert::Infallible;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use tokio::sync::{mpsc, oneshot, watch};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/terminals", get(list).post(open))
        .route("/terminals/stream", get(stream))
        .route("/terminals/{id}/input", post(input))
        .route("/terminals/{id}/resize", post(resize))
        .route("/terminals/{id}/close", post(close))
}

#[derive(Clone, Hash, PartialEq, Eq)]
struct Page(String, String);
impl Page {
    async fn check(&self, app: &App) -> kernel::Result<Principal> {
        let who = app
            .studio
            .identity
            .authenticate_as(&self.0, people::Came::Cookie { page: Some(&self.1), shown: None })
            .await?;
        who.require("shell")?;
        Ok(who)
    }
}
struct Caller(Principal, Option<Page>);
impl FromRequestParts<App> for Caller {
    type Rejection = ApiError;
    async fn from_request_parts(parts: &mut Parts, app: &App) -> ApiResult<Self> {
        let refused = || Error::unauthenticated("Sign in with your own session.");
        let (token, cookie) = served::carried::carried(parts, &app.place.cookie).ok_or_else(refused)?;
        if cookie {
            let page = Page(
                token,
                parts.headers.get(PAGE_KEY).and_then(|v| v.to_str().ok()).ok_or_else(refused)?.into(),
            );
            return Ok(Self(page.check(app).await?, Some(page)));
        }
        if !token.starts_with("ses_") {
            return Err(refused().into());
        }
        let who = app.studio.identity.authenticate_as(&token, people::Came::Said).await?;
        who.require("shell")?;
        Ok(Self(who, None))
    }
}
impl Caller {
    fn page(self) -> kernel::Result<Page> {
        self.1.ok_or_else(|| Error::denied("Use the signed-in client page for this terminal."))
    }
}

#[derive(Default)]
pub(crate) struct Terminals {
    held: Mutex<Held>,
    opening: tokio::sync::RwLock<()>,
    program: OnceLock<PathBuf>,
}
impl App {
    /// An embedding process that cannot run itself as the terminal wrapper
    /// can supply the path to the factory executable at startup.
    pub fn terminal_program(&self, path: PathBuf) {
        self.terminals.program.set(path).expect("one terminal program");
    }
}
#[derive(Default)]
struct Held {
    stopped: bool,
    shells: HashMap<String, Shell>,
    streams: HashMap<Page, mpsc::Sender<Value>>,
}
struct Shell {
    page: Page,
    owner: String,
    info: Value,
    replay: VecDeque<u8>,
    disconnected: watch::Sender<Option<i64>>,
    end: watch::Sender<Option<&'static str>>,
    commands: mpsc::Sender<(Command, oneshot::Sender<std::io::Result<()>>)>,
}
enum Command {
    Input(Bytes),
    Resize(Size),
}
fn missing() -> Error {
    Error::not_found("There is no such open terminal.")
}
impl Terminals {
    fn held(&self) -> std::sync::MutexGuard<'_, Held> {
        self.held.lock().expect("open terminals")
    }
    pub(crate) fn halt(&self) {
        let mut held = self.held();
        held.stopped = true;
        held.streams.clear();
        for shell in held.shells.values() {
            shell.end.send_replace(Some("shutdown"));
        }
    }
    pub(crate) async fn stop(&self) {
        let _exclusive = self.opening.write().await;
        self.halt();
        let ends: Vec<_> = self.held().shells.values().map(|s| s.end.clone()).collect();
        for end in ends {
            end.closed().await;
        }
    }
}
impl Held {
    fn detach(&mut self, page: &Page, now: i64) {
        self.streams.remove(page);
        for s in self.shells.values().filter(|s| s.page == *page) {
            s.disconnected.send_replace(Some(now));
        }
    }
    fn send(&mut self, page: &Page, value: Value, now: i64) {
        if let Some(tx) = self.streams.get(page)
            && tx.try_send(value).is_err()
        {
            // A slow client reconnects for replay. Never block a shell on the browser.
            self.detach(page, now);
        }
    }
}

async fn list(State(app): State<App>, Caller(who, page): Caller) -> Json<Value> {
    let rows: Vec<_> = app
        .terminals
        .held()
        .shells
        .values()
        .filter(|s| s.owner == who.id)
        .map(|s| {
            let mut info = s.info.clone();
            info["attached"] = json!(page.as_ref() == Some(&s.page));
            info
        })
        .collect();
    Json(json!({"terminals":rows}))
}
async fn close(
    State(app): State<App>,
    Caller(who, _): Caller,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    let end =
        app.terminals.held().shells.get(&id).filter(|s| s.owner == who.id).ok_or_else(missing)?.end.clone();
    end.send_replace(Some("closed"));
    end.closed().await;
    Ok(Json(json!({"closed":id})))
}
#[derive(Deserialize)]
struct Size {
    rows: u16,
    columns: u16,
}
impl Size {
    fn check(&self) -> kernel::Result<()> {
        if self.rows == 0 || self.columns == 0 {
            return Err(Error::invalid("Choose positive rows and columns."));
        }
        Ok(())
    }
}
#[derive(Deserialize)]
struct Start {
    project: String,
    folder: Option<PathBuf>,
    #[serde(flatten)]
    size: Size,
}

async fn open(State(app): State<App>, caller: Caller, Json(start): Json<Start>) -> ApiResult<Json<Value>> {
    let who = caller.0.clone();
    let page = caller.page()?;
    start.size.check()?;
    if !who.opens(&start.project) {
        return Err(Error::not_found("There is no such project.").into());
    }
    let base = PathBuf::from(app.studio.projects.get(&start.project).await?.path);
    let cwd = base.join(start.folder.unwrap_or_default());
    let identity = &app.studio.identity;
    let _opening = app.terminals.opening.read().await;
    if app.terminals.held().stopped {
        return Err(Error::unavailable("The factory is stopping.").into());
    }
    let expires = identity.session_expires(&page.0).await?;
    let settings = identity.terminal_settings().await?;
    let withdrawn = identity.withdrawn();
    let program = match app.terminals.program.get() {
        Some(path) => path.as_path(),
        None => hosting::wrapped::own().map_err(Error::unavailable)?,
    };
    let term = app
        .hosting
        .terminal(hosting::terminal::Open {
            identity,
            cookie: &page.0,
            page: &page.1,
            project: Some(&start.project),
            base: &base,
            cwd: &cwd,
            program,
            rows: start.size.rows,
            columns: start.size.columns,
        })
        .await?;
    #[cfg(not(unix))]
    match term {}
    #[cfg(unix)]
    {
        let id = term.id().to_owned();
        let info = json!({"id":id,"project":start.project,"folder":cwd});
        let mut held = app.terminals.held();
        let now = app.journal.now_ms();
        let (disconnected, away) = watch::channel((!held.streams.contains_key(&page)).then_some(now));
        let (end, ended) = watch::channel(None);
        let (commands, rx) = mpsc::channel(16);
        held.shells.insert(
            id.clone(),
            Shell {
                page: page.clone(),
                owner: who.id,
                info: info.clone(),
                replay: Default::default(),
                disconnected,
                end,
                commands,
            },
        );
        let run = Run { page, id, expires, settings, withdrawn, away, ended, last: now };
        tokio::spawn(run.serve(app.clone(), term, rx));
        Ok(Json(info))
    }
}

async fn input(
    State(app): State<App>,
    caller: Caller,
    Path(id): Path<String>,
    bytes: Bytes,
) -> ApiResult<Json<Value>> {
    command(app, caller.page()?, id, Command::Input(bytes)).await
}
async fn resize(
    State(app): State<App>,
    caller: Caller,
    Path(id): Path<String>,
    Json(size): Json<Size>,
) -> ApiResult<Json<Value>> {
    size.check()?;
    command(app, caller.page()?, id, Command::Resize(size)).await
}
async fn command(app: App, page: Page, id: String, command: Command) -> ApiResult<Json<Value>> {
    let sender =
        app.terminals.held().shells.get(&id).filter(|s| s.page == page).ok_or_else(missing)?.commands.clone();
    let (tx, rx) = oneshot::channel();
    sender.send((command, tx)).await.map_err(|_| missing())?;
    rx.await.map_err(|_| missing())??;
    Ok(Json(json!({"id":id})))
}

struct Feed {
    app: App,
    page: Page,
    rx: mpsc::Receiver<Value>,
    withdrawn: watch::Receiver<u64>,
    expires: i64,
    replay: VecDeque<Value>,
}
impl Drop for Feed {
    fn drop(&mut self) {
        let mut held = self.app.terminals.held();
        if !self.rx.is_closed() {
            held.detach(&self.page, self.app.journal.now_ms());
        }
    }
}
async fn stream(
    State(app): State<App>,
    caller: Caller,
) -> ApiResult<Sse<impl Stream<Item = Result<Event, Infallible>>>> {
    let page = caller.page()?;
    let withdrawn = app.studio.identity.withdrawn();
    page.check(&app).await?;
    let expires = app.studio.identity.session_expires(&page.0).await?;
    let (tx, rx) = mpsc::channel(128);
    let mut replay = VecDeque::new();
    {
        let mut held = app.terminals.held();
        if held.stopped {
            return Err(Error::unavailable("The factory is stopping.").into());
        }
        if held.streams.contains_key(&page) {
            return Err(Error::conflict("This page already has a terminal stream.").into());
        }
        for (id, s) in held.shells.iter_mut().filter(|(_, s)| s.page == page) {
            s.disconnected.send_replace(None);
            replay
                .push_back(json!({"id":id,"data":STANDARD.encode(s.replay.make_contiguous()),"replay":true}));
        }
        held.streams.insert(page.clone(), tx);
    }
    let feed = Feed { app, page, rx, withdrawn, expires, replay };
    let events = futures_util::stream::unfold(feed, |mut feed| async move {
        loop {
            let value = tokio::select! {
                biased;
                _ = feed.app.journal.clock().sleep_until(feed.expires) => return None,
                _ = feed.withdrawn.changed() => {
                    feed.page.check(&feed.app).await.ok()?;
                    continue
                }
                next = async {
                    match feed.replay.pop_front() {
                        Some(value) => Some(value),
                        None => feed.rx.recv().await,
                    }
                } => next?,
            };
            return Some((Ok(Event::default().data(value.to_string())), feed));
        }
    });
    Ok(Sse::new(events).keep_alive(KeepAlive::default()))
}

#[cfg(unix)]
struct Run {
    id: String,
    page: Page,
    expires: i64,
    last: i64,
    settings: people::terminal::Settings,
    withdrawn: watch::Receiver<u64>,
    away: watch::Receiver<Option<i64>>,
    ended: watch::Receiver<Option<&'static str>>,
}
#[cfg(unix)]
impl Run {
    async fn serve(
        mut self,
        app: App,
        term: hosting::terminal::Terminal,
        mut commands: mpsc::Receiver<(Command, oneshot::Sender<std::io::Result<()>>)>,
    ) {
        let clock = app.journal.clock();
        let reason = {
            let (typed, mut activity) = watch::channel(self.last);
            // A full input queue must not prevent reading output or ending the shell.
            let writer = async {
                while let Some((command, reply)) = commands.recv().await {
                    let result = match command {
                        Command::Input(bytes) => {
                            if !bytes.is_empty() {
                                typed.send_replace(clock.now_ms());
                            }
                            term.write(&bytes).await
                        }
                        Command::Resize(size) => term.resize(size.rows, size.columns),
                    };
                    let _ = reply.send(result);
                }
            };
            tokio::pin!(writer);
            let mut buf = [0; 8192];
            let mut warned = false;
            let idle = i64::from(self.settings.idle_minutes) * 60_000;
            loop {
                let now = clock.now_ms();
                if let Some(reason) = *self.ended.borrow_and_update() {
                    break reason;
                }
                if now >= self.expires {
                    break "expired";
                }
                let grace = self
                    .away
                    .borrow_and_update()
                    .map(|at| at + i64::from(self.settings.grace_seconds) * 1000)
                    .unwrap_or(i64::MAX);
                if now >= grace {
                    break "disconnected";
                }
                if now >= self.last + idle {
                    break "idle";
                }
                if !warned && now >= self.last + idle - 60_000 {
                    let warning = "This terminal will close in one minute without input or output.";
                    app.terminals.held().send(&self.page, json!({"id": self.id, "warning": warning}), now);
                    warned = true;
                }
                let deadline =
                    (self.last + idle - if warned { 0 } else { 60_000 }).min(grace).min(self.expires);
                tokio::select! {
                    biased;
                    _ = self.ended.changed() => (),
                    _ = self.away.changed() => (),
                    _ = self.withdrawn.changed() => {
                        if self.page.check(&app).await.is_err() { break "withdrawn" }
                    }
                    _ = activity.changed() => {
                        self.last = self.last.max(*activity.borrow_and_update());
                        warned = false;
                    }
                    _ = clock.sleep_until(deadline) => (),
                    _ = &mut writer => break "closed",
                    read = term.read(&mut buf) => {
                        let Ok(n @ 1..) = read else { break "exited" };
                        self.last = clock.now_ms();
                        warned = false;
                        let mut held = app.terminals.held();
                        let replay = &mut held.shells.get_mut(&self.id).expect("live terminal").replay;
                        replay.extend(&buf[..n]);
                        replay.drain(..replay.len().saturating_sub(256 * 1024));
                        let frame = json!({"id": self.id, "data": STANDARD.encode(&buf[..n])});
                        held.send(&self.page, frame, self.last);
                    }
                }
            }
        };
        let _ = term.finish(reason).await;
        let mut held = app.terminals.held();
        held.shells.remove(&self.id);
        held.send(&self.page, json!({"id":self.id,"closed":reason}), clock.now_ms());
    }
}
