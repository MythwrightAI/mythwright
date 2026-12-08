//! A take (`mw blueprint take <name> --project <project>`): what stands of
//! a blueprint in a project moved onto what its name finds there now
//! (`told::taken`). It came out of `api` when that crate was at its
//! ceiling, at its path as it was. An agent's take of what somebody else
//! applied is asked of whoever applied it, from where the agent asked.

use axum::extract::{Path, State};
use axum::routing::post;
use axum::{Json, Router};
use serde_json::Value;

use crate::asked::{asks, place_of};
use crate::{ApiResult, App, Auth};

pub(crate) fn routes() -> Router<App> {
    Router::new().route("/projects/{id}/blueprints/{name}/take", post(take))
}

/// Applies again every instance of `name` that stands in a project and
/// runs another version than its name finds there now, as whoever asks;
/// an agent's of what somebody else applied, asked of them.
async fn take(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name)): Path<(String, String)>,
    body: Option<Json<Value>>,
) -> ApiResult<Json<Value>> {
    let body = body.map(|Json(body)| body).unwrap_or_default();
    app.studio.projects.get(&project).await?;
    let place = place_of(&app, &who, &body).await?;
    Ok(Json(asks(&app).take(&who, (&project, &name), None, place).await?))
}
