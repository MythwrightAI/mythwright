//! What a channel's agents are held to (`talk::limited`): a channel's own,
//! read by whoever reads it and changed by whoever manages it, and the
//! factory's usual for every channel that says nothing, changed by
//! whoever manages the factory.

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/channels/{id}/limits", get(held).put(limit))
        .route("/channel-limits", get(usual).put(limit_usual))
}

async fn held(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let reader = app.studio.channels.may_read(&id, &who).await?;
    Ok(Json(json!(app.studio.channels.limits(&reader, &id).await?)))
}

async fn limit(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let (reader, channel) = app.studio.channels.writable(&id, &who).await?;
    Ok(Json(json!(app.studio.channels.limit(&reader, &channel.id, &body, &who).await?)))
}

async fn usual(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("channels:read")?;
    Ok(Json(json!(app.studio.channels.usual_limits().await)))
}

async fn limit_usual(
    State(app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    Ok(Json(json!(app.studio.channels.limit_usual(&body, &who).await?)))
}
