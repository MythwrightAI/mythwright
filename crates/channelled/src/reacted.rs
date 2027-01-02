//! Reactions on a message (card 1168), as the routes ask `talk::reacted`:
//! an emoji put on by whoever may read the message, taken back by them, and
//! the message's reactions read, each emoji with who put it there. A
//! comment's are `api`'s, beside what else is done to a comment. And
//! what somebody marked with an emoji, messages and comments together
//! (card 1177): an agent's ⏳ on what it began and did not finish.

use axum::extract::{Path, Query, State};
use axum::routing::{get, put};
use axum::{Json, Router};
use serde_json::{Value, json};

use crate::{ApiResult, App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/reactions", get(marked))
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

#[derive(serde::Deserialize)]
struct Marking {
    emoji: String,
    /// Whose, as an actor (`agent:maker`) or an agent's name; whoever asks, where unsaid.
    by: Option<String>,
}

/// What somebody put an emoji on, of what whoever asks may read: messages across channels and comments across cards
/// and pages, each the oldest first.
async fn marked(
    State(app): State<App>,
    Auth(who): Auth,
    Query(asked): Query<Marking>,
) -> ApiResult<Json<Value>> {
    let actor = match asked.by.filter(|by| !by.is_empty()) {
        Some(by) if by.contains(':') => by,
        Some(name) => format!("agent:{}", app.agents.slot_for(&name, &who).await?.name),
        None => who.actor(),
    };
    Ok(Json(app.agents.marked(&actor, &asked.emoji, &who).await?))
}
