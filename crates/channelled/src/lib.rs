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
use kernel::{Error, ErrorKind, Principal};
use resources::{Caller, Refused};
use runner::Engine;
use serde_json::Value;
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

/// The texts of the list at `key` of a body, where it has one.
pub fn strings(body: &Value, key: &str) -> Option<Vec<String>> {
    body.get(key)
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(|item| item.as_str().map(str::to_string)).collect())
}

/// What a request says a channel belongs to: a project or a workspace,
/// and never both. With neither, nothing is said: which a channel that
/// is being made takes for the usual workspace, and one that is there
/// is refused.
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

/// Where a channel is to be made or moved, asked as `who`: the id of the project or the workspace that is said, or of
/// the usual workspace where neither is, and none only while the factory has no workspace. A route that names a project
/// in its path is held to who opens it before its handler (`api::doors`); one that names where a channel goes in its
/// body asks here, before it makes or moves anything and before any answer that could tell a place that is there from
/// one that is not.
///
/// A project `who` does not open, and a workspace they are not shown (decision 0012, D1 and D8), are answered as one
/// nobody has, in the words it was asked by: never by the id a workspace has beside its name, nor by the id a project
/// has now where this is one it had. A workspace they are shown only because they open a project of it is refused
/// plainly: they know it is there, and its own channels are its members'.
pub async fn opened(studio: &Studio, belongs: Belongs<'_>, who: &Principal) -> Result<Option<String>, Error> {
    match belongs {
        Belongs::Nothing => {
            let usual = studio.workspaces.usual().await?;
            unsaid(usual.as_deref().map_or(Belongs::Nothing, Belongs::Workspace), who)?;
            Ok(usual)
        }
        Belongs::Project(project) if !who.opens(project) => {
            Err(Error::not_found(format!("there is no project `{project}`")))
        }
        Belongs::Project(project) => Ok(Some(studio.projects.get(project).await?.id)),
        Belongs::Workspace(workspace) => match studio.workspaces.asked(workspace, who).await {
            Ok(shown) if who.opens.workspace_opened(&shown.id) => Ok(Some(shown.id)),
            Ok(_) => Err(Error::denied(format!(
                "you open a project of the workspace `{workspace}` and not the workspace itself, whose own channels \
                 are for its people: say a `project` of it, or ask one of its people to let you in"
            ))),
            Err(refused) if refused.kind == ErrorKind::NotFound => {
                Err(Error::not_found(format!("there is no workspace `{workspace}`")))
            }
            Err(refused) => Err(refused),
        },
    }
}

/// Asks the same of where a channel goes when nobody says: `place` is the usual workspace for one being made, and what
/// a conversation belongs to for one being opened as a channel. Whoever does not open it is told to say a place, and
/// not which this one is: they did not name it, and may not know it is there.
pub fn unsaid(place: Belongs<'_>, who: &Principal) -> Result<(), Error> {
    let open = match place {
        Belongs::Nothing => true,
        Belongs::Project(project) => who.opens(project),
        Belongs::Workspace(workspace) => who.opens.workspace_opened(workspace),
    };
    if open {
        return Ok(());
    }
    Err(Error::denied(
        "with no `project` and no `workspace` said, this channel would go to a place you do not open: say a `project` \
         or a `workspace` that you do",
    ))
}
