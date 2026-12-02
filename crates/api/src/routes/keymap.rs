//! The keys somebody bound to the client's commands themselves, kept with
//! their account (`people::keymap`).
//!
//! No route here takes whose keymap is meant: it is always that of
//! whoever asks, a person, or a key as its maker where the key itself was
//! given the scope.

use axum::extract::State;
use axum::routing::{get, put};
use axum::{Json, Router};
use kernel::Error;
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new().route("/keymap", get(read).put(keep)).route("/keymap/vim", put(vim))
}

/// What the asker keeps: `{ "keymap": [...], "vim": false, "nth": ..., "changed": ... }`,
/// the keymap nothing where they never kept one.
async fn read(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    Ok(Json(json!(app.studio.keymaps.of(&who).await?)))
}

/// Keeps the asker's keymap whole: `[{ "context": "anywhere", "bindings": { "ctrl+shift+p": "palette.show", "ctrl+k": null } }]`.
async fn keep(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    Ok(Json(json!(app.studio.keymaps.keep(&who, &body).await?)))
}

/// Turns the asker's Vim mode on or off: `{ "vim": true }`.
async fn vim(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    let Some(on) = body.get("vim").and_then(Value::as_bool) else {
        return Err(Error::invalid(
            "Say whether Vim mode is on: `{ \"vim\": true }` or `{ \"vim\": false }`.",
        )
        .into());
    };
    Ok(Json(json!(app.studio.keymaps.vim(&who, on).await?)))
}
