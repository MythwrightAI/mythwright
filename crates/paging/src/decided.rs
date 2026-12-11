//! A page's questions answered where they are written (card 1237): its `decide` blocks read with their answers and
//! history, and one answered, each as whoever asks (`topics::decided`); and its layout blocks listed by their ids
//! (card 1221, `topics::laid`).

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::Error;
use serde_json::Value;
use topics::Topics;

use crate::ApiResult;
use crate::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/pages/{id}/decided", get(decided))
        .route("/pages/{id}/decide", post(decide))
        .route("/pages/{id}/blocks", get(blocks))
}

fn keeper(app: &App) -> Topics {
    Topics::new(app.journal.clone(), app.studio.clone(), Some(app.engine.clone()))
}

/// `{ "page", "blocks": [...] }`: each `decide` block of the page in the order it stands, with its answer and history.
async fn decided(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(keeper(&app).decided(&id, &who).await?))
}

/// `{ "page", "blocks": [...] }`: each layout block of the page in the order it stands, with its id where it says one,
/// its kind, its first words and the block it is inside (card 1221).
async fn blocks(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(keeper(&app).laid(&id, &who).await?))
}

/// Answers a block: `block` (its id, as `decided` says it), and `choice` (its words or its number), `comment`, or
/// both. `{ "page", "block" }`, the block as it is answered now.
async fn decide(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let text = |key: &str| body.get(key).and_then(Value::as_str);
    let block = text("block").ok_or_else(|| Error::invalid("Say which `block` of the page, by its id."))?;
    let choice = match body.get("choice") {
        Some(Value::Number(number)) => Some(number.to_string()),
        _ => text("choice").map(str::to_string),
    };
    Ok(Json(keeper(&app).decide(&id, block, choice.as_deref(), text("comment"), &who).await?))
}
