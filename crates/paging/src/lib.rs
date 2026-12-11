//! The routes of pages (`topics`, the code's word for them) and of what is around them: a page made, read, saved,
//! written together, replied to, placed and followed (`topics`), its questions answered where they are written (`decided`), its branches (`branched`), its designs (`designed`), a project's outline of its
//! things (`outlined`), a row's page and where a page is put (`placed`), the workspaces that gather projects and
//! channels (`workspaces`), and the page about the program (`about`); and what the factory fetches of the web for
//! pages, once, behind its setting: a site's icon (`iconed`), a bookmark's page and picture (`bookmarked`), a link's
//! article (`articled`), each through `fetched`, with what is said of it (`events`). They came out of `api` when that
//! crate was at its ceiling (card 1134), and `api` merges them into its router as they are, every path as it was
//! (`api::routes::paging`), and starts what follows what is written for icons and bookmarks.
//!
//! Who is asking is put on each request by `api`'s layer for `resources` (`resources::Caller`), which answers as every
//! route there does one who did not sign in; [`Auth`] reads it, and a refusal here is answered exactly as one there is
//! (`resources::Refused`), as `channelled`'s are.

pub mod about;
pub mod articled;
pub mod bookmarked;
pub mod branched;
pub mod decided;
pub mod designed;
pub mod events;
pub mod fetched;
pub mod iconed;
pub mod outlined;
pub mod placed;
pub mod topics;
pub mod workspaces;

use std::path::PathBuf;

use agents::Agents;
use axum::Router;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use journal::Journal;
use kernel::{Error, Principal};
use resources::{Caller, Refused};
use runner::Engine;
use studio::Studio;

/// What the routes here ask of the node: handles, each cheap to clone.
#[derive(Clone)]
pub struct App {
    pub journal: Journal,
    pub engine: Engine,
    pub studio: Studio,
    pub agents: Agents,
    /// The pages written by several at once, and who is on each (`topics::live`).
    pub live: ::topics::live::Rooms,
    /// Where this factory is.
    pub place: Place,
    /// The node's handles as the routes of channels ask them, for a page followed as anything is.
    pub channels: channelled::App,
}

/// Where this factory is, as the routes here ask it.
#[derive(Clone)]
pub struct Place {
    /// Its data folder, where what it fetches is kept.
    pub data: PathBuf,
}

/// Who is making the request, as `api` let them in: every route here takes it.
pub struct Auth(pub Principal);

impl FromRequestParts<App> for Auth {
    type Rejection = Refused;

    async fn from_request_parts(parts: &mut Parts, _: &App) -> Result<Self, Self::Rejection> {
        match parts.extensions.get::<Caller>() {
            Some(caller) => Ok(Auth(caller.who.clone())),
            None => Err(Refused(Error::unauthenticated("sign in first"))),
        }
    }
}

/// What a route answers: its value, or a refusal answered as `api`'s are.
pub type ApiResult<T> = Result<T, Refused>;

/// The routes, at their whole paths under `/api`.
pub fn routes() -> Router<App> {
    Router::new()
        .merge(designed::routes())
        .merge(iconed::routes())
        .merge(bookmarked::routes())
        .merge(articled::routes())
        .merge(outlined::routes())
        .merge(topics::routes())
        .merge(decided::routes())
        .merge(branched::routes())
        .merge(placed::routes())
        .merge(about::routes())
        .merge(workspaces::routes())
}
