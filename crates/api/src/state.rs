//! What every request handler can reach, and who is asking.

use std::net::SocketAddr;
use std::sync::Arc;

use agents::Agents;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use gateway::Gateway;
use hosting::Hosting;
use journal::Journal;
use kernel::{Error, Principal};
use runner::Engine;
use studio::Studio;

use crate::http::ApiError;
use served::client::Client;

/// The name of the cookie a browser holds its session in, for a factory
/// with no profile.
///
/// A browser keeps cookies by host and not by port, so two factories on one
/// device would each overwrite the other's session if both called it this:
/// signing in to one would sign the page out of the other. A factory with
/// a profile therefore calls its cookie after itself ([`cookie_for`]).
pub const SESSION_COOKIE: &str = "session";

/// What a factory calls its session cookie: the usual name, and for one
/// with a profile the factory's own id after it. Not the profile's
/// name, which two factories may share.
pub(crate) fn cookie_for(stamp: Option<&crate::profile::Stamp>) -> String {
    match stamp {
        Some(stamp) => format!("{SESSION_COOKIE}-{}", stamp.id),
        None => SESSION_COOKIE.to_string(),
    }
}

#[derive(Clone)]
pub struct App {
    inner: Arc<Inner>,
}

pub struct Inner {
    pub(crate) pairing: crate::routes::pairing::Queue,
    pub journal: Journal,
    pub engine: Engine,
    /// What is asked of comparisons, which the engine asks too.
    pub comparisons: comparisons::Comparisons,
    pub hosting: Hosting,
    pub studio: Studio,
    pub agents: Agents,
    pub gateway: Gateway,
    pub client: Client,
    pub addr: SocketAddr,
    /// The names this daemon answers to besides its own addresses.
    pub names: Arc<served::Names>,
    /// The ways in to mockups and pages that are open now (`served::ways`).
    pub ways: served::ways::Ways,
    /// The client's files gzipped once each, as they were first asked for (`served::squeezed`).
    pub squeezed: served::squeezed::Kept,
    /// What each project's signals received over OTLP are held to, as they are now (`crate::routes::otlp`).
    pub otlp: crate::routes::otlp::Buckets,
    pub(crate) terminals: crate::routes::terminals::Terminals,
    /// Each file being connected, held while a decision of it is checked
    /// and said, so that two sent at once are said once (`sources::Deciding`).
    pub deciding: sources::Deciding,
    /// Told when the owner asks the daemon to stop.
    pub stop: tokio::sync::Notify,
    /// Its drain, once it was asked to stop when what is in hand is done.
    pub drain: served::drain::Drain,
    /// How far it has come in taking up what it was doing, as it starts.
    pub resuming: crate::resuming::Resuming,
    /// What kind of factory this is, and how it is known on this device.
    pub place: Place,
    /// The behaviours the factory keeps, each version loaded
    /// (`routes::behaved`).
    pub behaviours: Arc<modules::Kept>,
    /// The behaviours the packages installed bring, each version kept
    /// (`shaped::packaged`).
    pub brought: Arc<modules::Brought>,
    /// Each project's settings files, kept with its rows (`settings`).
    pub settings: settings::Settings,
    /// The factory's own parts, as files of its application project (`shaped`).
    pub shaped: shaped::Shaped,
    /// Each table's Analytics, and who looked at what lately (`analytics`).
    pub analytics: analytics::Analytics,
    /// The topics' pages written by several at once, and who is on each: in memory alone (`topics::live`).
    pub live: topics::live::Rooms,
    /// A page's blocks of code, run behind the wall (`ran`).
    pub ran: ran::Ran,
    /// The conductors: what the runner asks who looks after what it makes, and their actions.
    pub conducting: conducting::Conducting,
    /// The daemon stopped and started again by what keeps it running (`folders::restarting`).
    pub restarting: Arc<folders::restarting::Restarting>,
    /// What the factory takes on disk, counted when asked (`storage`).
    pub storage: storage::Storage,
}

/// Where a factory stands among the factories on its device.
pub struct Place {
    /// What its profile is called, when it has one.
    pub profile: Option<String>,
    /// Its data folder, which is what tells it from every other factory.
    pub data: std::path::PathBuf,
    /// The list of the factories on this device, when one is kept.
    pub registry: Option<crate::registry::Registry>,
    /// What this factory calls a browser's session cookie.
    pub cookie: String,
}

impl served::drain::Daemon for App {
    fn journal(&self) -> &Journal {
        &self.journal
    }

    fn engine(&self) -> &Engine {
        &self.engine
    }

    fn agents(&self) -> &Agents {
        &self.agents
    }

    fn drain(&self) -> &served::drain::Drain {
        &self.drain
    }

    fn stop(&self) {
        self.stop.notify_one();
    }
}

impl std::ops::Deref for App {
    type Target = Inner;

    fn deref(&self) -> &Inner {
        &self.inner
    }
}

impl App {
    pub(crate) fn new(
        journal: Journal,
        engine: Engine,
        comparisons: comparisons::Comparisons,
        hosting: Hosting,
        studio: Studio,
        agents: Agents,
        gateway: Gateway,
        client: Client,
        addr: SocketAddr,
        names: Arc<served::Names>,
        place: Place,
        (behaviours, brought, shaped, ran, conducting, analytics, restarting): (
            Arc<modules::Kept>,
            Arc<modules::Brought>,
            shaped::Shaped,
            ran::Ran,
            conducting::Conducting,
            analytics::Analytics,
            Arc<folders::restarting::Restarting>,
        ),
    ) -> App {
        let stop = tokio::sync::Notify::new();
        let settings = settings::Settings::new(&studio).naming(&engine);
        let storage = storage::Storage::new(journal.clone(), studio.projects.clone(), place.data.clone());
        let inner = Inner {
            pairing: Default::default(),
            journal,
            engine,
            comparisons,
            hosting,
            studio,
            agents,
            gateway,
            client,
            addr,
            names,
            ways: served::ways::Ways::default(),
            squeezed: Default::default(),
            otlp: Default::default(),
            terminals: Default::default(),
            deciding: Default::default(),
            stop,
            drain: Default::default(),
            resuming: Default::default(),
            place,
            behaviours,
            brought,
            settings,
            shaped,
            analytics,
            live: Default::default(),
            ran,
            conducting,
            restarting,
            storage,
        };
        App { inner: Arc::new(inner) }
    }

    /// The app for as long as something else keeps it: for what the app
    /// itself holds, which must not keep the app in turn.
    pub(crate) fn weak(&self) -> std::sync::Weak<Inner> {
        Arc::downgrade(&self.inner)
    }

    /// The app, if it is still there.
    pub(crate) fn kept(weak: &std::sync::Weak<Inner>) -> Option<App> {
        weak.upgrade().map(|inner| App { inner })
    }
}

impl Inner {
    /// Whether `who` may be told of an event of this topic: whether it
    /// holds what reading the thing the event is about needs. A credential
    /// says what its bearer may do, and being told is one of those things:
    /// what is said in a channel is in the event that says so. The
    /// conductor asks the same of what a behaviour's handlers hear.
    pub fn may_hear(&self, who: &Principal, event: &kernel::Event) -> bool {
        // And what the event itself says hearing it takes: it was said of
        // something kept from those without that.
        self.journal.may_tell(who, event) && self.engine.may_hear(who, &event.topic)
    }
}

pub use served::carried::{PAGE_KEY, SHOWN, token_of};
use served::carried::{carried, shown};

/// How a request said who it is: its token, and how the token came. Kept
/// by what goes on answering after the request was let in (the stream of
/// events), so that it can ask again whether it would still be: a token
/// is the authority for as long as it is one, and no longer.
#[derive(Clone)]
pub struct Bearing {
    token: String,
    cookie: bool,
    page: Option<String>,
    shown: Option<String>,
}

impl Bearing {
    /// What `parts` carries, if it carries a token at all.
    pub fn of(parts: &Parts, app: &App) -> Option<Bearing> {
        let (token, cookie) = carried(parts, &app.place.cookie)?;
        let page = parts.headers.get(PAGE_KEY).and_then(|key| key.to_str().ok()).map(str::to_string);
        Some(Bearing { token, cookie, page, shown: shown(parts) })
    }

    /// What the address said beside the cookie (`by`), where the token
    /// came in one: what a page asked this way says again in its links.
    pub fn shown(&self) -> Option<&str> {
        self.shown.as_deref().filter(|_| self.cookie)
    }

    /// Who it is, as things stand now.
    pub async fn who(&self, app: &App) -> Result<Principal, Error> {
        let came = match self.cookie {
            false => studio::Came::Said,
            true => studio::Came::Cookie { page: self.page.as_deref(), shown: self.shown.as_deref() },
        };
        app.studio.identity.authenticate_as(&self.token, came).await
    }
}

/// Who a request is from, if it says, held to how its token came: and, where it is an external agent asking with its
/// own credential, it is at work (`agents::connected`, card 1490), which asks only memory.
pub async fn who(parts: &Parts, app: &App) -> Result<Principal, Error> {
    let who = who_as_is(parts, app).await?;
    app.agents.worked(&who);
    if let Some(asker) = parts.extensions.get::<crate::http::Asker>() {
        asker.heard(&who);
    }
    Ok(who)
}

/// Who a request is from, if it says, held to how its token came, and nothing more: for the event stream, whose
/// being open is being connected and is no request at work.
pub async fn who_as_is(parts: &Parts, app: &App) -> Result<Principal, Error> {
    // Asked inside the daemon for somebody it had already let in, as they
    // were let in (`crate::commands`). Nothing sent to it can say this.
    if let Some(within) = parts.extensions.get::<crate::commands::Within>() {
        return Ok(within.0.clone());
    }
    // Elevated for this request alone, as the layer around every route
    // found it was proved (`routes::elevated::layer`). Nothing sent can
    // say this either.
    if let Some(once) = parts.extensions.get::<crate::routes::elevated::Once>() {
        return Ok(once.0.clone());
    }
    // Worked out already by the layer that asks what a route's project is opened by (`doors`).
    if let Some(known) = parts.extensions.get::<crate::doors::Known>() {
        return Ok(known.0.clone());
    }
    let bearing = Bearing::of(parts, app).ok_or_else(|| Error::unauthenticated("sign in first"))?;
    bearing.who(app).await
}

/// Who is making the request. Every route that takes this refuses a request
/// without a valid credential; where the request came from proves nothing.
pub struct Auth(pub Principal);

/// Who is making the request, and what an event of what they do says did
/// it: the key, by its id, where they came with one somebody made, and
/// otherwise themselves. A key may hold less than the account it is of,
/// so what is done with one is said to be the key's doing wherever what
/// follows rests on what the doer holds.
pub struct Said {
    pub who: Principal,
    pub actor: String,
}

impl FromRequestParts<App> for Said {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, app: &App) -> Result<Self, Self::Rejection> {
        // Whoever was let in says which key they came with, where it was
        // one: so does somebody the daemon asks for inside itself, as they
        // were let in when they said what it is doing for them
        // (`crate::commands`), who carries no token here.
        let who = who(parts, app).await?;
        let actor = who.key.as_ref().map(|id| format!("key:{id}")).unwrap_or_else(|| who.actor());
        Ok(Said { who, actor })
    }
}

/// Through which door a request came, as what it makes keeps it (card 1462): the client, by the cookie it signs in
/// with; the command line, which says so; the factory's bot, asking as whoever spoke to it; and otherwise the API,
/// which a script or another application speaks. Nothing it may do rests on this: its credential alone says that.
pub struct Door(pub String);

impl Door {
    pub const CLIENT: &str = "the client";
    pub const BOT: &str = "the bot";
    pub const COMMAND_LINE: &str = "the command line";
    pub const API: &str = "the API";

    /// The door `parts` came through.
    pub fn of(parts: &Parts, app: &App) -> Door {
        if parts.extensions.get::<crate::commands::Within>().is_some() {
            return Door(Door::BOT.into());
        }
        if carried(parts, &app.place.cookie).is_some_and(|(_, cookie)| cookie) {
            return Door(Door::CLIENT.into());
        }
        let said = parts.headers.get(served::carried::DOOR).and_then(|said| said.to_str().ok());
        match said {
            Some(said) if said == served::carried::COMMAND_LINE => Door(Door::COMMAND_LINE.into()),
            _ => Door(Door::API.into()),
        }
    }
}

impl FromRequestParts<App> for Door {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, app: &App) -> Result<Self, Self::Rejection> {
        Ok(Door::of(parts, app))
    }
}

impl FromRequestParts<App> for Auth {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, app: &App) -> Result<Self, Self::Rejection> {
        Ok(Auth(who(parts, app).await?))
    }
}
