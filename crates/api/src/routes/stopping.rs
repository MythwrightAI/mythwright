//! The work of one project stopped for a while, and started again (decision 0048): how it stands, and the press.

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use conducting::stopping;
use kernel::Error;
use serde_json::Value;

use crate::http::ApiResult;
use crate::routes::text;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new().route("/projects/{id}/work", get(read).post(press))
}

async fn read(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    // Whoever stops and starts it reads how it stands, though its key holds nothing more.
    if !who.can(stopping::SCOPE) {
        who.require("projects:read")?;
    }
    let project = app.studio.projects.get(&id).await?.id;
    if !who.opens.project_opened(&project) {
        return Err(Error::not_found(format!("there is no project `{id}`")).into());
    }
    Ok(Json(stopping::standing(&app.engine, &project)))
}

/// `{ "stop": true, "for": "1h", "wait": true }` or `{ "stop": false }`.
async fn press(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let stop = body["stop"].as_bool().ok_or_else(|| {
        Error::invalid("say `stop`: true to stop the project's work, false to start it again")
    })?;
    who.require(stopping::SCOPE)?;
    let project = app.studio.projects.get(&id).await?.id;
    // Through a key, the person whose it is.
    let called = match &who.key {
        Some(_) => app.studio.identity.account(&who.id).await?.name,
        None => who.name.clone(),
    };
    let by = (&who, called.as_str());
    Ok(Json(match stop {
        true => stopping::stop(&app.engine, &project, by, text(&body, "for"), body["wait"] == true).await?,
        false => stopping::start(&app.engine, &project, by).await?,
    }))
}
