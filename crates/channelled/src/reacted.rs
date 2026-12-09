//! Reactions on a message (card 1168), as the routes ask `talk::reacted`:
//! an emoji put on by whoever may read the message, taken back by them, and
//! the message's reactions read, each emoji with who put it there. A
//! comment's are `api`'s, beside what else is done to a comment.

use axum::extract::{Path, State};
use axum::routing::{get, put};
use axum::{Json, Router};
use serde_json::{Value, json};

use crate::{ApiResult, App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/messages/{message}/reactions", get(reactions))
        .route("/messages/{message}/reactions/{emoji}", put(add).delete(take_back))
}

/// The message's reactions, as whoever asks may read it.
async fn reactions(
    State(app): State<App>,
    Auth(who): Auth,
    Path(message): Path<String>,
) -> ApiResult<Json<Value>> {
    let reader = app.studio.channels.may_read_message(&message, &who).await?;
    let read = app.studio.channels.message(&reader, &message).await?;
    Ok(Json(json!({ "message": read.id, "reactions": read.reactions })))
}

/// Puts the emoji on the message as whoever asks: whether it was not there and is now, and its reactions now.
async fn add(
    app: State<App>,
    who: Auth,
    Path((message, emoji)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    react(app, who, message, emoji, true).await
}

/// Takes back whoever asks's emoji: whether it was there, and the message's reactions now.
async fn take_back(
    app: State<App>,
    who: Auth,
    Path((message, emoji)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    react(app, who, message, emoji, false).await
}

async fn react(
    State(app): State<App>,
    Auth(who): Auth,
    message: String,
    emoji: String,
    on: bool,
) -> ApiResult<Json<Value>> {
    let (changed, reactions) = app.studio.channels.react(&message, &emoji, on, &who).await?;
    Ok(Json(json!({ "message": message, "changed": changed, "reactions": reactions })))
}
