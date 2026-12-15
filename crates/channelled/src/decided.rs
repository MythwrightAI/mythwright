//! A question asked in a message answered where it is said (card 1372), as the routes ask `talk::decided`: a
//! message's `decide` blocks read with their answers and history, and one answered, each as whoever asks; and the
//! factory's settings of every question (card 1479), read by anybody signed in and changed by whoever holds `admin`.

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
        .route("/decide/settings", get(settings).put(tune))
}

/// `{ "settings": [{ "name", "value", "default", "least", "most", "sentence" }] }`: `decide.most` and
/// `decide.find_after` as the factory says them now, for anybody signed in, whose client draws its questions by them.
async fn settings(State(app): State<App>, Auth(_who): Auth) -> ApiResult<Json<Value>> {
    let limits = app.studio.channels.decide_limits().await?;
    Ok(Json(serde_json::json!({ "settings": limits.shown() })))
}

/// Changes them, each by its name (`most`, or `decide.most`), null for its default; the same answer as reading them.
async fn tune(
    State(app): State<App>,
    Auth(who): Auth,
    Json(changes): Json<serde_json::Map<String, Value>>,
) -> ApiResult<Json<Value>> {
    let limits = app.studio.channels.decide_tune(changes, &who).await?;
    Ok(Json(serde_json::json!({ "settings": limits.shown() })))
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
