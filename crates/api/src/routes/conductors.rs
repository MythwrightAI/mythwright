//! The conductors, as `mw conductor` and the client read them: each, and
//! one with what it looks after (`conducting::routes`).

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::Value;

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new().route("/conductors", get(all)).route("/conductors/{project}", get(one))
}

/// Each conductor, the factory's first.
async fn all(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("blueprints:read")?;
    Ok(Json(conducting::routes::conductors(&app.engine).await?))
}

/// The conductor of a project (`@` for the factory's): what it looks
/// after, and what of its project nothing live looks after.
async fn one(State(app): State<App>, Auth(who): Auth, Path(project): Path<String>) -> ApiResult<Json<Value>> {
    who.require("blueprints:read")?;
    Ok(Json(conducting::routes::conductor(&app.engine, &app.journal, &project).await?))
}
