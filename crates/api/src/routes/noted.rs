//! The private notes somebody keeps on members, each read by its writer
//! alone (`people::noted`).
//!
//! No route here takes whose notes are meant: they are always those of
//! whoever asks, a person (or a key as its maker, where the key itself was
//! given the scope) or an agent. A member is said as an actor
//! (`user:<id>`, `agent:<name>`), or as a card's assignee is found: a
//! person's handle or email, or an agent's name.

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use kernel::Error;
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new().route("/notes", get(all)).route("/notes/{member}", get(read).put(keep).delete(clear))
}

/// Whom `word` names, as an actor: one as it is written, else a person's handle or email or an agent's name.
async fn member_of(app: &App, word: &str) -> Result<String, Error> {
    let word = word.trim();
    if word.starts_with("user:") || word.starts_with("agent:") {
        return Ok(word.to_string());
    }
    let agents: Vec<String> = app.agents.slots().await?.into_iter().map(|slot| slot.name).collect();
    let accounts = app.studio.identity.accounts().await?;
    studio::handle::assignee(word, &agents, &accounts).map_err(Error::invalid)
}

/// Every note the asker keeps: `{ "notes": [{ "member": ..., "note": ..., "nth": ..., "changed": ... }] }`.
async fn all(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "notes": app.studio.noted.all(&who).await? })))
}

/// The asker's note on a member: `{ "member": "user:..", "note": null, "nth": 0, "changed": null }` where they keep none.
async fn read(State(app): State<App>, Auth(who): Auth, Path(member): Path<String>) -> ApiResult<Json<Value>> {
    who.require(studio::noted::READ)?;
    let member = member_of(&app, &member).await?;
    Ok(Json(json!(app.studio.noted.of(&who, &member).await?)))
}

/// Keeps the asker's note on a member whole: `{ "note": "..." }`; one of nothing but spaces clears it.
async fn keep(
    State(app): State<App>,
    Auth(who): Auth,
    Path(member): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    who.require(studio::noted::WRITE)?;
    let Some(note) = body.get("note").and_then(Value::as_str) else {
        return Err(Error::invalid("Say what the note says: `{ \"note\": \"...\" }`.").into());
    };
    let member = member_of(&app, &member).await?;
    Ok(Json(json!(app.studio.noted.keep(&who, &member, note).await?)))
}

/// Clears the asker's note on a member, deleting it: `{ "member": ..., "note": null, "cleared": true }`,
/// `cleared` false where there was none.
async fn clear(
    State(app): State<App>,
    Auth(who): Auth,
    Path(member): Path<String>,
) -> ApiResult<Json<Value>> {
    who.require(studio::noted::WRITE)?;
    let member = member_of(&app, &member).await?;
    let (note, cleared) = app.studio.noted.clear(&who, &member).await?;
    Ok(Json(json!({ "member": note.member, "note": null, "nth": 0, "changed": null, "cleared": cleared })))
}
