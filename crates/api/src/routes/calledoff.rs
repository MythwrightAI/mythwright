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
//! whoever asks is not there for them.

use axum::extract::{Path, State};
use axum::routing::post;
use axum::{Json, Router};
use kernel::{Error, Principal};
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new().route("/turns/{id}/stop", post(stop))
}

async fn stop(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    who.require("agents:read")?;
    let missing = || Error::not_found(format!("there is no turn `{id}`"));
    let turn = app.agents.turn(&id).await.map_err(|_| missing())?;
    let slot = app.agents.find(&turn.slot).await?.ok_or_else(missing)?;
    if !slot.shown_to(&who) {
        return Err(missing().into());
    }
    if !who.can("agents:write") && !asked(&app, &who, &turn).await {
        return Err(Error::denied(format!(
            "a turn is called off by whoever asked it, or by whoever may stop {} (`agents:write`), and you are \
             neither",
            turn.slot
        ))
        .into());
    }
    // Said by the name of whoever holds what asked, not the name of a key of theirs.
    let name = match app.studio.identity.holder(&who.actor()).await {
        Ok(Some(held)) => held.name,
        _ => who.name.clone(),
    };
    let ended = app.agents.call_off(&id, &who.actor(), &name).await?;
    Ok(Json(json!({ "ok": true, "turn": id, "slot": ended.slot, "status": ended.status, "by": name })))
}

/// Whether `who` asked the turn: wrote the message in a channel it answers, which they read.
async fn asked(app: &App, who: &Principal, turn: &agents::TurnInfo) -> bool {
    let (Some(channel), Some(message)) = (&turn.channel, &turn.reply_to) else { return false };
    let channels = &app.studio.channels;
    let Ok(reader) = channels.may_read(channel, who).await else { return false };
    channels.message(&reader, message).await.is_ok_and(|said| said.author == who.actor())
}
