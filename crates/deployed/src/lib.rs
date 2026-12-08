//! The routes of a project's environments: each one made, changed and taken away, its variables, secrets, rules and
//! members, what it is loaded with (its builder, New…) and run under it, the factory's own secrets, and a
//! project's feature flags in each environment; and comparisons, one behaviour started several ways side by side,
//! which a flag is raced through ([`compared`]). They came out of `api` when that crate was at its ceiling, and
//! `api` merges them into its router as they are, every path as it was (`api::routes::environs`).
//!
//! Who is asking is put on each request by `api`'s layer for `resources` (`resources::Caller`), which answers as
//! every route there does one who did not sign in; [`Auth`] reads it, and a refusal here is answered exactly as one
//! there is (`resources::Refused`). A run is handed to whoever asks as `api` hands every run (`api::handed::run`),
//! which this crate cannot name: `api` hands it in ([`App::hand`], asked through `handed::run`).

mod builders;
mod compared;
mod deploys;
mod environs;
mod flags;
mod handed;
mod secrets;

use std::sync::Arc;

use agents::Agents;
use axum::Router;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use hosting::Hosting;
use journal::Journal;
use kernel::{Error, Principal};
use resources::{Caller, Refused};
use runner::Engine;
use studio::Studio;

pub use handed::Hand;

/// What the routes here ask of the node: handles, each cheap to clone.
#[derive(Clone)]
pub struct App {
    pub journal: Journal,
    pub engine: Engine,
    pub studio: Studio,
    pub agents: Agents,
    pub hosting: Hosting,
    pub comparisons: comparisons::Comparisons,
    pub behaviours: Arc<modules::Kept>,
    pub hand: Hand,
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
        .merge(environs::routes())
        .merge(flags::routes())
        .merge(deploys::routes())
        .merge(builders::routes())
        .merge(secrets::routes())
        .merge(compared::routes())
}

/// What a behaviour loaded by `who` is held to before it is kept: that
/// they hold what it may use. A whole area a behaviour may use (`secrets`)
/// is held by whoever holds what there is to hold of it (`secrets:use`):
/// what it lists is what anything it calls may use at the most, not what
/// it uses.
pub fn vouch_as(
    engine: &runner::Engine,
    who: &kernel::Principal,
) -> impl Fn(&behaviour::Meta) -> kernel::Result<()> + Sync + use<> {
    let (engine, vouching) = (engine.clone(), who.clone());
    move |meta: &behaviour::Meta| -> kernel::Result<()> {
        let needs =
            engine.needs_of(meta).map_err(|why| Error::invalid(format!("it cannot run here: {why}")))?;
        let part = |need: &str| vouching.scopes.iter().any(|held| held.starts_with(&format!("{need}:")));
        match needs.iter().find(|need| !vouching.can(need) && !part(need)) {
            Some(need) => Err(Error::denied(format!(
                "{} may not load it: it may use `{need}`, which {} does not hold, and it runs as whoever starts \
                 what it is used in",
                vouching.name, vouching.name
            ))),
            None => Ok(()),
        }
    }
}
