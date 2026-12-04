//! The routes of resources, a router of their own state (`Handles`), which `api` merges under `/api/resources` (design
//! §12, *Routes*). A crate below `api` can name neither how `api` says who is asking nor how it answers a refusal, so
//! `api` puts who is asking on each request (`Caller`, by one layer around this router), and a refusal here is answered
//! exactly as one there is (`Refused`, which `refused_alike.rs` of the API suite holds to `api::http::ApiError`).

use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use kernel::{Error, ErrorKind, Principal};
use serde_json::{Value, json};

use crate::addresses::Address;
use crate::resolved::resolve;

/// What the routes of resources ask of the daemon: its tables and records, projects and channels, the runner and the
/// agents. Each is a handle, cheap to clone.
#[derive(Clone)]
pub struct Handles {
    pub studio: studio::Studio,
    pub engine: conductor::Engine,
    pub agents: agents::Agents,
}

/// Who is asking, as `api` let them in: their principal, and what an event of what they do says did it (`key:<id>`
/// where they came with a key, as `api::state::Said` works it out).
#[derive(Clone, Debug)]
pub struct Caller {
    pub who: Principal,
    pub actor: String,
}

impl Caller {
    /// Who is asking, and the actor their writes say.
    pub fn of(who: Principal) -> Caller {
        let actor = who.key.as_ref().map(|id| format!("key:{id}")).unwrap_or_else(|| who.actor());
        Caller { who, actor }
    }
}

/// A refusal, answered with `api`'s statuses and body.
#[derive(Debug)]
pub struct Refused(pub Error);

impl<E: Into<Error>> From<E> for Refused {
    fn from(err: E) -> Self {
        Refused(err.into())
    }
}

impl IntoResponse for Refused {
    fn into_response(self) -> Response {
        let status = match self.0.kind {
            ErrorKind::NotFound => StatusCode::NOT_FOUND,
            ErrorKind::Invalid => StatusCode::BAD_REQUEST,
            ErrorKind::Denied | ErrorKind::Elevate => StatusCode::FORBIDDEN,
            ErrorKind::Unauthenticated => StatusCode::UNAUTHORIZED,
            ErrorKind::Conflict => StatusCode::CONFLICT,
            ErrorKind::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
            ErrorKind::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        };
        let body = json!({ "error": { "kind": self.0.kind.name(), "message": self.0.message } });
        (status, Json(body)).into_response()
    }
}

/// The routes, under `/api/resources`: the rest of the path is the address, whatever its record's id holds.
pub fn routes() -> Router<Handles> {
    Router::new().route("/{*address}", get(resolved))
}

/// `GET /api/resources/{*address}`: what an address names, for whoever asks.
async fn resolved(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Path(said): Path<String>,
) -> Result<Json<Value>, Refused> {
    let address = Address::parse(&said)?;
    Ok(Json(resolve(&handles, &address, &caller.who).await?.said()))
}
