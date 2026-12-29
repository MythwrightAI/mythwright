//! The routes of resources, a router of their own state (`Handles`), which `api` merges under `/api/resources` (design
//! §12, *Routes*). A crate below `api` can name neither how `api` says who is asking nor how it answers a refusal, so
//! `api` puts who is asking on each request (`Caller`, by one layer around this router), and a refusal here is answered
//! exactly as one there is (`Refused`, which `refused_alike.rs` of the API suite holds to `api::http::ApiError`).

use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use kernel::{Error, ErrorKind, Principal};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::addresses::Address;
use crate::resolved::resolve;

/// What the routes of resources ask of the daemon: its tables and records, projects and channels, the runner and the
/// agents. Each is a handle, cheap to clone.
#[derive(Clone)]
pub struct Handles {
    pub journal: journal::Journal,
    pub studio: studio::Studio,
    pub engine: runner::Engine,
    pub agents: agents::Agents,
    /// The factory's own parts, for where its application project is (`crate::typefile`).
    pub shaped: shaped::Shaped,
    /// What a project's environments keep secret, which its captured exports are redacted by as they are read again
    /// (`crate::captured`); none for a factory told nowhere to keep secrets.
    pub secrets: Option<hosting::secrets::Secrets>,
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
            ErrorKind::Denied | ErrorKind::Elevate | ErrorKind::InboxClosed => StatusCode::FORBIDDEN,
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

/// The routes at their whole paths under `/api`, which `api` hands to this router as they come: a workspace's tree
/// (`/workspaces/{id}/tree`), a project's insights (`/projects/{id}/insights`) and its telemetry
/// (`/projects/{id}/telemetry`, its service keys under `/keys` and its captured exports under `/captured`), and what a
/// page measured of its own
/// frames (`/client/frames`) and whether it is kept (`/client/frames/kept`).
pub fn trees() -> Router<Handles> {
    Router::new()
        .route("/workspaces/{id}/tree", get(tree).post(arrange))
        .route("/projects/{id}/insights", get(insights).put(insights_switch))
        .route("/projects/{id}/telemetry", get(telemetry).put(telemetry_switch))
        .route("/projects/{id}/telemetry/keys", post(service_key_make))
        .route("/projects/{id}/telemetry/keys/{service}", delete(service_key_withdraw))
        .route("/projects/{id}/telemetry/captured", get(crate::captured::download))
        .route("/projects/{id}/telemetry/captured/again", post(crate::captured::again))
        .route("/client/frames", post(frames_said))
        .route("/client/frames/kept", get(frames_kept).put(frames_keep))
}

/// `POST /api/client/frames`: what a page measured of its frames for the minute just gone (`crate::frames`).
async fn frames_said(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Json(said): Json<Value>,
) -> Result<StatusCode, Refused> {
    handles.frames_said(&said, &caller.who, &caller.actor).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/client/frames/kept`: whether what pages measure is kept as rows, and where.
async fn frames_kept(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
) -> Result<Json<Value>, Refused> {
    Ok(Json(handles.frames_kept(None, &caller.who).await?))
}

/// What keeping them says: on or off.
#[derive(Deserialize)]
struct Keep {
    on: bool,
}

/// `PUT /api/client/frames/kept`: `{ "on": true }` keeps what pages measure as rows of Client frames.
async fn frames_keep(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Json(asked): Json<Keep>,
) -> Result<Json<Value>, Refused> {
    Ok(Json(handles.frames_kept(Some(asked.on), &caller.who).await?))
}

/// `GET /api/projects/{id}/insights`: each of the project's insights, and whether it is on.
async fn insights(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Path(said): Path<Said>,
) -> Result<Json<Value>, Refused> {
    Ok(Json(handles.insights(workspace(&said), &caller.who).await?))
}

/// What switching insights says: on or off, and which (every one where none is said).
#[derive(Deserialize)]
struct Switched {
    on: bool,
    #[serde(default)]
    insights: Vec<String>,
}

/// `PUT /api/projects/{id}/insights`: `{ "on": true, "insights": ["builds"] }`.
async fn insights_switch(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Path(said): Path<Said>,
    Json(asked): Json<Switched>,
) -> Result<Json<Value>, Refused> {
    let project = workspace(&said);
    Ok(Json(match asked.on {
        true => handles.insights_on(project, &asked.insights, &caller.who).await?,
        false => handles.insights_off(project, &asked.insights, &caller.who).await?,
    }))
}

/// `GET /api/projects/{id}/telemetry`: whether the project's telemetry is on, each table, and whether its key is out.
async fn telemetry(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Path(said): Path<Said>,
) -> Result<Json<Value>, Refused> {
    Ok(Json(handles.telemetry(workspace(&said), &caller.who).await?))
}

/// What switching telemetry says.
#[derive(Deserialize)]
struct TelemetrySwitched {
    on: bool,
}

/// `PUT /api/projects/{id}/telemetry`: `{ "on": true }`, answered with the key's token once where it made it.
async fn telemetry_switch(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Path(said): Path<Said>,
    Json(asked): Json<TelemetrySwitched>,
) -> Result<Json<Value>, Refused> {
    let project = workspace(&said);
    Ok(Json(match asked.on {
        true => handles.telemetry_on(project, &caller.who).await?,
        false => handles.telemetry_off(project, &caller.who).await?,
    }))
}

/// What making a service's key says: the service, as its `service.name` says it.
#[derive(Deserialize)]
struct ServiceAsked {
    service: String,
}

/// `POST /api/projects/{id}/telemetry/keys`: `{ "service": "checkout" }`, a key that sends the project's telemetry as
/// that service alone, answered with its token once (card 1121, `crate::servicekeys`).
async fn service_key_make(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Path(said): Path<Said>,
    Json(asked): Json<ServiceAsked>,
) -> Result<Json<Value>, Refused> {
    Ok(Json(handles.service_key_made(workspace(&said), &asked.service, &caller.who).await?))
}

/// `DELETE /api/projects/{id}/telemetry/keys/{service}`: the service's key withdrawn, and no other.
async fn service_key_withdraw(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Path(said): Path<Said>,
) -> Result<Json<Value>, Refused> {
    let service = said.get("service").map(String::as_str).unwrap_or_default();
    Ok(Json(handles.service_key_withdrawn(workspace(&said), service, &caller.who).await?))
}

/// `GET /api/workspaces/{id}/tree`: the tree as whoever asks may see it, the implied nodes in place.
async fn tree(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Path(said): Path<Said>,
) -> Result<Json<Value>, Refused> {
    Ok(Json(handles.tree(workspace(&said), &caller.who).await?))
}

/// What the path says: `api` hands this router the route it matched, whose parameters come with this one's.
pub(crate) type Said = std::collections::HashMap<String, String>;

/// The workspace, or the project, the path names.
pub(crate) fn workspace(said: &Said) -> &str {
    said.get("id").map(String::as_str).unwrap_or_default()
}

/// One operation of a tree, and the implied nodes the page drew that it does not name (`seen`).
#[derive(Deserialize)]
struct Arranged {
    #[serde(flatten)]
    op: Value,
    #[serde(default)]
    seen: Vec<String>,
}

/// `POST /api/workspaces/{id}/tree`: one operation, answered with the tree as whoever asks may see it.
async fn arrange(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Path(said): Path<Said>,
    Json(asked): Json<Arranged>,
) -> Result<Json<Value>, Refused> {
    Ok(Json(handles.arrange(workspace(&said), &asked.op, &asked.seen, &caller.who).await?))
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
