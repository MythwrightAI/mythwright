//! What a card waits on of other boards, and what of other boards waits on
//! it (card 1079): `GET /api/board/items/{id}/across`, as whoever asks may
//! read each, and the cards of other boards a card's Waits on offers,
//! `GET /api/board/{project}/elsewhere?q=&limit=` (`studio::board::freed`).

use std::collections::BTreeMap;

use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

/// How many cards of other boards are offered at most, unless fewer are asked for.
const OFFERED: usize = 20;

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/board/items/{id}/across", get(across))
        .route("/board/{project}/elsewhere", get(elsewhere))
}

async fn across(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(app.studio.board.across(&id, &who).await?))
}

async fn elsewhere(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
    Query(asked): Query<BTreeMap<String, String>>,
) -> ApiResult<Json<Value>> {
    let typed = asked.get("q").map(String::as_str).unwrap_or_default();
    let limit = asked.get("limit").and_then(|limit| limit.parse().ok()).unwrap_or(OFFERED).min(OFFERED);
    let cards = app.studio.board.elsewhere(&project, typed, limit, &who).await?;
    Ok(Json(json!({ "cards": cards })))
}
