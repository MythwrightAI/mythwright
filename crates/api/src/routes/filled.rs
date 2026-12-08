//! A project's pipelines that fill a table (`settings::fills`), each as
//! whoever asks: listed with their steps, one shown with its contract and
//! versions, a contract set, one switched on or paused, one removed.

use axum::extract::{Path, Query, State};
use axum::routing::{get, put};
use axum::{Json, Router};
use serde_json::{Value, json};
use settings::Fills;

use crate::http::ApiResult;
use crate::state::{App, Auth};

type Said = Query<std::collections::BTreeMap<String, String>>;

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/fills", get(list))
        .route("/fills/{project}", put(set))
        .route("/fills/{project}/{name}", get(show).delete(remove))
        .route("/fills/{project}/{name}/on", put(switch))
}

fn door(app: &App) -> Fills {
    Fills::new(&app.studio, &app.engine)
}

/// `?project=shop&since=<ms>`: what each step came to since then (the day's start, as whoever asks has it).
async fn list(State(app): State<App>, Auth(who): Auth, said: Said) -> ApiResult<Json<Value>> {
    let project = said.get("project").cloned().unwrap_or_default();
    let since = said.get("since").and_then(|since| since.parse().ok()).unwrap_or(0);
    let listed = door(&app).list(&project, since, &who, &|run| app.told_of(&who, run)).await?;
    Ok(Json(json!({ "pipelines": listed })))
}

async fn show(State(app): State<App>, Auth(who): Auth, at: Path<(String, String)>) -> ApiResult<Json<Value>> {
    Ok(Json(door(&app).show(&at.0.0, &at.0.1, &who, &|run| app.told_of(&who, run)).await?))
}

/// `{ "contract": "<TOML>" }`: the pipeline, and what its table was given (`said`).
async fn set(
    State(app): State<App>,
    Auth(who): Auth,
    at: Path<String>,
    body: Json<Value>,
) -> ApiResult<Json<Value>> {
    let text = body.get("contract").and_then(Value::as_str).unwrap_or_default();
    let (pipeline, said) = door(&app).set_told(&at, text, &who).await?;
    Ok(Json(json!({ "pipeline": pipeline, "said": said })))
}

/// `{ "on": true }` to switch it on, `false` to pause it.
async fn switch(
    State(app): State<App>,
    Auth(who): Auth,
    at: Path<(String, String)>,
    body: Json<Value>,
) -> ApiResult<Json<Value>> {
    let now = body.get("on").and_then(Value::as_bool).unwrap_or(true);
    Ok(Json(json!({ "pipeline": door(&app).switch(&at.0.0, &at.0.1, now, &who).await? })))
}

async fn remove(
    State(app): State<App>,
    Auth(who): Auth,
    at: Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "trash": door(&app).remove(&at.0.0, &at.0.1, &who).await? })))
}
