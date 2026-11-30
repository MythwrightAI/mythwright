//! A file of a project posted as that file, and a copy made one: the
//! routes, each a call of `served::attachments`, which says what each
//! comes to.

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{Value, json};
use served::attachments::{seen, to_project as placed};

use super::required;
use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/attachments/{id}/seen", get(seen_one))
        .route("/attachments/{id}/project", post(to_project))
}

/// Something attached, as whoever asks may see it: for a message that
/// came by what was said of it, whose file was not looked at for them.
async fn seen_one(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let (mut found, _) = app.studio.channels.attached(&id, &who).await?;
    seen(&app.studio, &who, &mut found).await;
    Ok(Json(json!(found)))
}

/// Writes a copy attached to a message among the files of `project`, at
/// `path`, and has the message name that file from then on.
async fn to_project(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let (project, path) = (required(&body, "project")?, required(&body, "path")?);
    Ok(Json(json!(placed(&app.studio, &who, &id, project, path).await?)))
}
