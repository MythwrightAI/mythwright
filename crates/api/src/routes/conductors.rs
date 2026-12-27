//! The conductors, as `mw conductor` and the client read them: each, and
//! one with what it looks after (`conducting::routes`).

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::Value;

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/conductors", get(all))
        .route("/conductors/{project}", get(one))
        .route("/conductors/{project}/apply", axum::routing::post(apply))
}

/// Each conductor, the factory's first.
async fn all(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("blueprints:read")?;
    Ok(Json(conducting::routes::conductors(&app.engine, &who).await?))
}

/// The conductor of a project (`@` for the factory's): what it looks
/// after, and what of its project nothing live looks after.
async fn one(State(app): State<App>, Auth(who): Auth, Path(project): Path<String>) -> ApiResult<Json<Value>> {
    who.require("blueprints:read")?;
    Ok(Json(conducting::routes::conductor(&app.engine, &app.journal, &project).await?))
}

/// Applies the conductor of a project again now (`@` for the factory's),
/// with its settings file as it stands: as that conductor, looked after by
/// the factory's, by the function the factory's own `conductor.ensure` is.
/// Whoever asks adds no authority to it, and may apply that blueprint by its name (`run:std/conductor`) or any
/// (`blueprints:run`): it is what they cause to be applied (decision 0033).
async fn apply(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
) -> ApiResult<Json<Value>> {
    who.require_apply(behaviours::conducts::NAME)?;
    Ok(Json(conducting::routes::apply(&app.engine, &app.conducting, &project).await?))
}
