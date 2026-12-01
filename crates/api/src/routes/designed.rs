//! A project's design worked on together (D8): who is on its canvas and
//! where, its comments pinned to a spot, and its history and versions,
//! each a call of `topics::designs`.

use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::Error;
use serde::Deserialize;
use serde_json::{Value, json};
use topics::designs::Designs;

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/projects/{id}/design/live/here", post(here))
        .route("/projects/{id}/design/pins", post(pin))
        .route("/projects/{id}/design/history", get(history))
        .route("/projects/{id}/design/history/{nth}", get(change))
        .route("/projects/{id}/design/versions", get(versions).post(name))
        .route("/projects/{id}/design/versions/{name}", get(version))
        .route("/projects/{id}/design/versions/{name}/restore", post(restore))
}

fn designs(app: &App) -> Designs {
    Designs::new(app.journal.clone(), app.studio.clone(), Some(app.engine.clone()))
}

/// Where the page `client` is on the canvas (`canvas`), or that it went (`gone`): said to whoever may read the
/// design, and who is here handed back.
async fn here(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let client = super::topics::client_of(&body)?;
    let canvas = match body.get("gone").and_then(Value::as_bool) {
        Some(true) => None,
        _ => Some(body.get("canvas").cloned().unwrap_or_else(|| json!({}))),
    };
    Ok(Json(designs(&app).here(&app.live, &id, &client, canvas, &who).await?))
}

/// A comment pinned to a spot of a frame: `{ frame, node, x, y, px, py, body }`.
async fn pin(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    Ok(Json(designs(&app).pin(&id, &body, &who).await?))
}

#[derive(Deserialize)]
struct Of {
    path: Option<String>,
}

/// `{ "changes": [...] }`: the design's changes, the newest first (of one file, with `?path=`).
async fn history(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(of): Query<Of>,
) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "changes": designs(&app).history(&id, of.path.as_deref(), &who).await? })))
}

/// What one change of the history held.
async fn change(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, nth)): Path<(String, i64)>,
) -> ApiResult<Json<Value>> {
    Ok(Json(designs(&app).change(&id, nth, &who).await?))
}

/// `{ "versions": [...] }`: the design's versions, the newest first.
async fn versions(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "versions": designs(&app).versions(&id, &who).await? })))
}

/// `{ "name": "Before checkout redesign" }`: the design as it is, named a version.
async fn name(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let name = body
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| Error::invalid("`name` is what the version is called"))?;
    Ok(Json(designs(&app).name(&id, name, &who).await?))
}

/// A version, every file of it whole.
async fn version(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, name)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    Ok(Json(designs(&app).version(&id, &name, &who).await?))
}

/// The design put back as the version has it; what it was named a version first.
async fn restore(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, name)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    Ok(Json(designs(&app).restore(&id, &name, &who).await?))
}
