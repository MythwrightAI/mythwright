//! The routes of channels and of what is said to somebody: a channel, what is said and attached there, who is in it,
//! its documents and pins, kept to its members and opened again, renamed, archived and held to its limits;
//! conversations; somebody's inbox, and what waits for an external agent (`waiting`, beneath a route of
//! `api`'s); what they follow; changes asked for and decided; and a blueprint's
//! take. They came out of `api` when that crate was at its ceiling, and `api` merges them into its router as they
//! are, every path as it was (`api::routes::channels`).
//!
//! A crate below `api` can name neither how `api` says who is asking nor how it answers a refusal, so `api` puts
//! who is asking on each request by the layer that does it for `resources` (`resources::Caller`), which answers as
//! every route there does one who did not sign in; [`Auth`] reads it, and a refusal here is answered exactly as one
//! there is (`resources::Refused`, which the API suite's `refused_alike.rs` holds to `api::ApiError`).

mod archived;
mod asked;
mod channeldocs;
pub mod channels;
mod conversed;
mod decided;
mod emojied;
mod extending;
pub mod followers;
pub mod follows;
mod inbox;
mod invitations;
pub mod kept;
mod limits;
mod reacted;
mod renamed;
mod taking;
pub mod trashed;
mod unattached;
mod vouched;
pub mod waiting;

use agents::Agents;
use axum::Router;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use hosting::Hosting;
use journal::Journal;
use kernel::body::text;
use kernel::{Error, Principal};
use resources::{Caller, Refused};
use runner::Engine;
use serde_json::Value;
use studio::whereto::{self, Goes};
use studio::{Belongs, Studio};

pub use talk::bots::posts_in;

/// What the routes here ask of the node: handles, each cheap to clone.
#[derive(Clone)]
pub struct App {
    pub journal: Journal,
    pub engine: Engine,
    pub studio: Studio,
    pub agents: Agents,
    pub hosting: Hosting,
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
        .merge(channels::routes())
        .merge(unattached::routes())
        .merge(decided::routes())
        .merge(reacted::routes())
        .merge(emojied::routes())
        .merge(channeldocs::routes())
        .merge(inbox::routes())
        .merge(follows::routes())
        .merge(asked::routes())
        .merge(taking::routes())
        .merge(conversed::routes())
        .merge(extending::routes())
}

/// Where a channel is to be made or moved, asked as `who` before anything is ([`studio::whereto::opened`]).
pub async fn opened(studio: &Studio, belongs: Belongs<'_>, who: &Principal) -> Result<Option<String>, Error> {
    whereto::opened(studio, Goes::Channel, belongs, who).await
}

/// The texts of the list at `key` of a body, where it has one.
pub fn strings(body: &Value, key: &str) -> Option<Vec<String>> {
    body.get(key)
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(|item| item.as_str().map(str::to_string)).collect())
}

/// What a request says a channel belongs to: a project or a workspace,
/// and never both. With neither, nothing is said: which a channel that
/// is being made takes for the usual workspace, and one that is there
/// is refused. Whether whoever asks opens it is `studio::whereto`'s.
pub fn belonging(body: &Value) -> Result<Belongs<'_>, Error> {
    match (text(body, "project"), text(body, "workspace")) {
        (Some(_), Some(_)) => Err(Error::invalid(
            "a channel belongs to a project or to a workspace, and not to both: say one of `project` and `workspace`",
        )),
        (Some(project), None) => Ok(Belongs::Project(project)),
        (None, Some(workspace)) => Ok(Belongs::Workspace(workspace)),
        (None, None) => Ok(Belongs::Nothing),
    }
}
