//! One turn called off, its agent and what waits for it kept (card 715):
//! `POST /api/turns/{id}/stop` (`agents::calledoff`).
//!
//! Who may: whoever may stop its agent (`agents:write`, as `DELETE
//! /api/agents/{name}` takes), since calling off one turn is less than
//! stopping all its work; and whoever asked it, by the message in a
//! channel it answers, who needs nothing more, since calling off what one
//! asked takes back no more than asking gave. Nobody else: a turn is
//! somebody's work, and one who may only read agents or talk in a channel
//! does not end what another asked. A turn of an agent not shown to
//! whoever asks is not there for them, nor is one asked in a project they
//! do not open or a channel they do not read. Nothing of the turn is
//! handed out but its agent and how it stands.

use axum::extract::{Path, State};
use axum::routing::post;
use axum::{Json, Router};
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new().route("/turns/{id}/stop", post(stop))
}

async fn stop(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    who.require("agents:read")?;
    // Said by the name of whoever holds what asked, not the name of a key of theirs.
    let name = match app.studio.identity.holder(&who.actor()).await {
        Ok(Some(held)) => held.name,
        _ => who.name.clone(),
    };
    let ended = app.agents.call_off(&id, &who, &name, who.can("agents:write")).await?;
    Ok(Json(json!({ "ok": true, "turn": id, "slot": ended.slot, "status": ended.status, "by": name })))
}
