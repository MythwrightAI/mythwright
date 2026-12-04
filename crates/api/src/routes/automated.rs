//! A table's automations (`automations`), each as whoever asks: the rows
//! of a project's `automations`, made and changed here checked against
//! what they may do, and one tried on a row without doing anything.

use automations::Automations;
use axum::extract::{Path, Query, State};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use serde_json::{Map, Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

type Fields = Json<Map<String, Value>>;
type Said = Query<std::collections::BTreeMap<String, String>>;

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/automations", get(everywhere))
        .route("/projects/{id}/automations", get(list).post(make))
        .route("/projects/{id}/automations/try", post(tried))
        .route("/automations/{automation}", patch(change))
        .route("/records/{id}/press/{field}", post(pressed))
        .route("/records/{id}/press/{field}/{which}", post(pressed_nth))
}

/// A button of a row pressed: what it does, done as whoever pressed it (`automations::pressed`).
async fn pressed(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, field)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    Ok(Json(keeper(&app).press(&id, &field, 1, &who).await?))
}

/// One of the several buttons of a column, counted from 1 in the order they stand in its cells.
async fn pressed_nth(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, field, which)): Path<(String, String, usize)>,
) -> ApiResult<Json<Value>> {
    Ok(Json(keeper(&app).press(&id, &field, which, &who).await?))
}

fn keeper(app: &App) -> Automations {
    Automations::new(app.studio.clone())
}

async fn everywhere(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    Ok(Json(keeper(&app).everywhere(&app.engine, &who).await?))
}

async fn list(
    State(app): State<App>,
    Auth(who): Auth,
    at: Path<String>,
    said: Said,
) -> ApiResult<Json<Value>> {
    let table = said.get("table").map(String::as_str);
    Ok(Json(keeper(&app).list(&app.engine, &at, table, &who).await?))
}

async fn make(
    State(app): State<App>,
    Auth(who): Auth,
    at: Path<String>,
    body: Fields,
) -> ApiResult<Json<Value>> {
    Ok(Json(json!(keeper(&app).make(&app.engine, &at, body.0, &who).await?)))
}

async fn tried(
    State(app): State<App>,
    Auth(who): Auth,
    at: Path<String>,
    body: Fields,
) -> ApiResult<Json<Value>> {
    let mut fields = body.0;
    let record = fields.remove("record").and_then(|id| id.as_str().map(str::to_string));
    Ok(Json(keeper(&app).tried(&at, &fields, record.as_deref(), &who).await?))
}

async fn change(
    State(app): State<App>,
    Auth(who): Auth,
    at: Path<String>,
    body: Fields,
) -> ApiResult<Json<Value>> {
    Ok(Json(json!(keeper(&app).change(&app.engine, &at, body.0, &who).await?)))
}
