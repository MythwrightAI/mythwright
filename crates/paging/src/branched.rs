//! A page's branches (card 1221, the page builder's P7; `topics::branched`): listed, one made from the page or from
//! another of its branches, and one chosen, its text and settings made the page's as one revision naming it. Each as
//! whoever asks: reading the page to list them, writing it to make or choose one.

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
        .route("/pages/{id}/branches", get(list).post(make))
        .route("/pages/{id}/choose", post(choose))
}

fn keeper(app: &App) -> Topics {
    Topics::new(app.journal.clone(), app.studio.clone(), Some(app.engine.clone()))
}

/// `{ "page", "branches": [{ "id", "name", "title" }] }`: the page (or a branch's page) and its branches, as made.
async fn list(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(keeper(&app).branches(&id, &who).await?))
}

/// `{ "name", "from"? }`: a branch of the page called `name`, a copy of the page, or of its branch `from` names (by
/// its id or name). `{ "page", "branch" }`, the branch as a page is handed out.
async fn make(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let name = body
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| Error::invalid("A branch is called something: say its `name`, as `Calm`."))?;
    let from = body.get("from").and_then(Value::as_str);
    Ok(Json(keeper(&app).branch(&id, name, from, &who).await?))
}

/// `{ "branch", "trash_others"? }`: the branch `branch` names (its id or name) made the page's, its text and settings,
/// as one revision of the page that names it; with `trash_others: true`, every other branch sent to the Trash.
/// `{ "page", "chosen", "changed", "trashed" }`.
async fn choose(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let branch = body
        .get("branch")
        .and_then(Value::as_str)
        .ok_or_else(|| Error::invalid("Say which `branch` is chosen, by its id or its name."))?;
    let trash_others = match body.get("trash_others") {
        None | Some(Value::Null) => false,
        Some(said) => said.as_bool().ok_or_else(|| Error::invalid("`trash_others` is true or false"))?,
    };
    Ok(Json(keeper(&app).choose(&app.live, &id, branch, trash_others, &who).await?))
}
