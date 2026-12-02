//! A page's blocks of code, run behind the wall (`ran`). While no package
//! that says runners is installed, every route here but `GET /code` answers
//! that running blocks is off and nothing else; `GET /code` answers `off`
//! with that sentence, so that a page asking whether it is on is not told
//! "not found" each time it asks.

use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::Error;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/code", get(status))
        .route("/code/runs", get(runs))
        .route("/code/run", post(run))
        .route("/code/tests", get(tests).put(set_tests))
        .route("/code/projects/{project}", get(shown).put(set_shown))
}

/// Whether running blocks is on, each runner and whether it can run here
/// (and why not), the limits, the wall, and what the asker allowed once.
async fn status(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    match app.ran.status(&who).await {
        Ok(status) => Ok(Json(status)),
        Err(off) if off.kind == kernel::ErrorKind::NotFound => Ok(Json(json!({ "off": off.to_string() }))),
        Err(refused) => Err(refused.into()),
    }
}

#[derive(Deserialize)]
struct Paged {
    page: String,
}

/// The last run of each block of `?page=`, as its project keeps them for the asker.
async fn runs(State(app): State<App>, Auth(who): Auth, Query(paged): Query<Paged>) -> ApiResult<Json<Value>> {
    Ok(Json(app.ran.runs(&paged.page, &who).await?))
}

/// Runs a block (`ran::Asked::read` says what it is sent). Its run, or what
/// the asker is to be asked first (`asks`, `said`), in which case nothing ran.
async fn run(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    Ok(Json(app.ran.run(ran::Asked::read(&body)?, &who).await?))
}

/// The hidden tests of `?page=`, each by its name: for whoever may change the page alone.
async fn tests(
    State(app): State<App>,
    Auth(who): Auth,
    Query(paged): Query<Paged>,
) -> ApiResult<Json<Value>> {
    Ok(Json(app.ran.tests(&paged.page, &who).await?))
}

/// Keeps a block's hidden tests: `{ "page", "name", "tests" }`, empty tests taking them away.
async fn set_tests(
    State(app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let text = |name: &str| body.get(name).and_then(Value::as_str).unwrap_or_default();
    Ok(Json(app.ran.set_tests(text("page"), text("name"), text("tests"), &who).await?))
}

/// How a project keeps the last run of each block: `{ "shown": "all" | "own" }`.
async fn shown(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
) -> ApiResult<Json<Value>> {
    app.ran.on()?;
    Ok(Json(app.ran.shown(&project, &who).await?))
}

async fn set_shown(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    app.ran.on()?;
    let shown = body.get("shown").and_then(Value::as_str).ok_or_else(|| {
        Error::invalid("Say how the project keeps runs: `{ \"shown\": \"all\" }` or `\"own\"`.")
    })?;
    Ok(Json(app.ran.set_shown(&project, shown, &who).await?))
}
