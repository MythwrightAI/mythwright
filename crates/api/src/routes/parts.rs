//! The factory's own parts (`shaped`): every part and how it stands, one
//! part with what waits of it, what becomes of a part whose new version
//! waits, and yes or no to the workspace offered. Reading takes
//! `projects:read`; the rest, what managing the factory takes.

use axum::extract::{Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::Error;
use serde_json::Value;

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/parts", get(listed))
        .route("/parts/part", get(shown))
        .route("/parts/settle", post(settle))
        .route("/parts/workspace", post(answer))
}

#[derive(serde::Deserialize)]
struct Asked {
    path: String,
}

fn said<'a>(body: &'a Value, key: &str, what: &str) -> Result<&'a str, Error> {
    body.get(key).and_then(Value::as_str).ok_or_else(|| Error::invalid(format!("`{key}` is needed: {what}")))
}

async fn listed(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    Ok(Json(shaped::settled::listed(&app.shaped)))
}

async fn shown(
    State(app): State<App>,
    Auth(who): Auth,
    Query(asked): Query<Asked>,
) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    Ok(Json(shaped::settled::shown(&app.shaped, &asked.path)?))
}

/// `{ "path": ..., "how": "take" | "keep" | "leave" | "hand" }`.
async fn settle(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    let path = said(&body, "path", "the part, as `GET /api/parts` lists it")?;
    let how = shaped::settled::How::read(said(&body, "how", "`take`, `keep`, `leave` or `hand`")?)?;
    Ok(Json(shaped::settled::settle(&app.shaped, path, how, &who).await?))
}

/// `{ "set_up": true }` gives the workspace offered; `false` turns it down.
async fn answer(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    let yes = body.get("set_up").and_then(Value::as_bool).ok_or_else(|| {
        Error::invalid(
            "`set_up` is needed: true to be given the workspace, or false to be offered it no more",
        )
    })?;
    Ok(Json(shaped::offered::answer(&app.shaped, yes, &who).await?))
}
