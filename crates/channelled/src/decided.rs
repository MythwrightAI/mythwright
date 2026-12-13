//! A question asked in a message answered where it is said (card 1372), as the routes ask `talk::decided`: a
//! message's `decide` blocks read with their answers and history, and one answered, each as whoever asks.

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::Error;
use serde_json::Value;

use crate::{ApiResult, App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/messages/{message}/decided", get(decided))
        .route("/messages/{message}/decide", post(decide))
}

/// `{ "message", "channel", "blocks": [...] }`: each question of the message in the order it stands, with its answer
/// and history, as a page's are said.
async fn decided(
    State(app): State<App>,
    Auth(who): Auth,
    Path(message): Path<String>,
) -> ApiResult<Json<Value>> {
    Ok(Json(app.studio.channels.questions(&message, &who).await?))
}

/// Answers a question: `block` (its id, as `decided` says it), and `choice` (its words or its number, or a list of
/// them where the block says `many`), `comment` (words of the answerer's own), or both. `{ "message", "channel",
/// "block" }`, the question as it is answered now.
async fn decide(
    State(app): State<App>,
    Auth(who): Auth,
    Path(message): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let text = |key: &str| body.get(key).and_then(Value::as_str);
    let block =
        text("block").ok_or_else(|| Error::invalid("Say which `block` of the message, by its id."))?;
    let choice = kernel::topics::decide::asked_choices(body.get("choice"));
    Ok(Json(app.studio.channels.answer(&message, block, &choice, text("comment"), &who).await?))
}
