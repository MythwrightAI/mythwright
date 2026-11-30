//! A table's Analytics (`analytics`): everything that happened to its
//! records, a window at a time; who looked at it and who did what; what
//! the client says it showed; and whether views are kept, the factory's
//! and each person's own.

use std::collections::HashMap;

use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

type Table = Path<(String, String)>;
type Asked = Query<HashMap<String, String>>;

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/board/{project}/activity", get(board_activity))
        .route("/collections/{project}/{name}/activity", get(activity))
        .route("/collections/{project}/{name}/analytics", get(summary))
        .route("/collections/{project}/{name}/viewed", post(viewed))
        .route("/system/views", get(told).put(keep))
        .route("/me/views", get(told).put(keep_own))
}

async fn activity(
    State(app): State<App>,
    Auth(who): Auth,
    Path(at): Table,
    asked: Asked,
) -> ApiResult<Json<Value>> {
    Ok(Json(app.analytics.activity(&at.0, &at.1, &asked, &who).await?))
}

async fn summary(
    State(app): State<App>,
    Auth(who): Auth,
    Path(at): Table,
    asked: Asked,
) -> ApiResult<Json<Value>> {
    Ok(Json(app.analytics.summary(&at.0, &at.1, &asked, &who).await?))
}

async fn board_activity(
    app: State<App>,
    who: Auth,
    Path(at): Path<String>,
    asked: Asked,
) -> ApiResult<Json<Value>> {
    activity(app, who, Path((at, studio::board::BOARD.into())), asked).await
}

/// The client showed the table, or its record `record`, to whoever asks.
async fn viewed(
    State(app): State<App>,
    Auth(who): Auth,
    Path(at): Table,
    body: Json<Value>,
) -> ApiResult<Json<Value>> {
    app.analytics.shown(&who, &at.0, &at.1, body.get("record").and_then(Value::as_str)).await?;
    Ok(Json(json!({ "ok": true })))
}

async fn told(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    Ok(Json(app.analytics.told(&who).await))
}

/// `{ "kept": false }`: the factory keeps no views from now on.
async fn keep(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    Ok(Json(app.analytics.keep(&body, &who).await?))
}

/// `{ "keep": false }`: what the asker looks at is not kept, nor shown.
async fn keep_own(
    State(app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    Ok(Json(app.analytics.keep_own(&body, &who).await?))
}
