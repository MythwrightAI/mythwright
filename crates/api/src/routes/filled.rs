//! A project's pipelines that fill a table (`settings::fills`), each as
//! whoever asks: listed with their steps, one shown with its contract and
//! versions, a contract set, one switched on or paused, one removed, and
//! its rounds a window at a time with the rows each wrote (card 1099).

use axum::extract::{Path, Query, State};
use axum::routing::{get, put};
use axum::{Json, Router};
use serde_json::{Value, json};
use settings::Fills;

use crate::handed::ToldRounds;
use crate::http::ApiResult;
use crate::state::{App, Auth};

type Said = Query<std::collections::BTreeMap<String, String>>;

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/fills", get(list))
        .route("/fills/{project}", put(set))
        .route("/fills/{project}/{name}", get(show).delete(remove))
        .route("/fills/{project}/{name}/on", put(switch))
        .route("/fills/{project}/{name}/rounds", get(rounds))
}

fn door(app: &App) -> Fills {
    Fills::new(&app.studio, &app.engine)
}

/// `?project=shop&since=<ms>`: what each step came to since then (the day's start, as whoever asks has it).
async fn list(State(app): State<App>, Auth(who): Auth, said: Said) -> ApiResult<Json<Value>> {
    let project = said.get("project").cloned().unwrap_or_default();
    let since = said.get("since").and_then(|since| since.parse().ok()).unwrap_or(0);
    let listed = door(&app).list(&project, since, &who, &ToldRounds(&app, &who)).await?;
    Ok(Json(json!({ "pipelines": listed })))
}

async fn show(State(app): State<App>, Auth(who): Auth, at: Path<(String, String)>) -> ApiResult<Json<Value>> {
    Ok(Json(door(&app).show(&at.0.0, &at.0.1, &who, &ToldRounds(&app, &who)).await?))
}

/// `?limit=50&after=<run>`: a window of its rounds, the latest first, going on after the round whose run is `after`.
async fn rounds(
    State(app): State<App>,
    Auth(who): Auth,
    at: Path<(String, String)>,
    said: Said,
) -> ApiResult<Json<Value>> {
    let limit = said.get("limit").and_then(|limit| limit.parse().ok()).unwrap_or(settings::fills::WINDOW);
    let after = said.get("after").map(String::as_str).filter(|after| !after.is_empty());
    Ok(Json(door(&app).rounds(&at.0.0, &at.0.1, after, limit, &who, &ToldRounds(&app, &who)).await?))
}

/// `{ "contract": "<TOML>" }`, or the contract as its pipeline is shown (`{ "contract": { "name": … } }`, what a
/// table's Telemetry sends, card 1206), written as its TOML: the pipeline, and what its table was given (`said`).
async fn set(
    State(app): State<App>,
    Auth(who): Auth,
    at: Path<String>,
    body: Json<Value>,
) -> ApiResult<Json<Value>> {
    let text = match body.get("contract") {
        Some(Value::Object(_)) => {
            let contract: typed::contract::Contract = serde_json::from_value(body["contract"].clone())
                .map_err(|error| kernel::Error::invalid(format!("`contract` is no contract: {error}")))?;
            typed::contract::render(&contract)
        }
        said => said.and_then(Value::as_str).unwrap_or_default().to_string(),
    };
    let (pipeline, said) = door(&app).set_told(&at, &text, &who).await?;
    Ok(Json(json!({ "pipeline": pipeline, "said": said })))
}

/// `{ "on": true }` to switch it on, `false` to pause it. Turned on after a pause longer than the factory keeps what
/// was said, the answer says its rows of that time are possibly incomplete (`incomplete`).
async fn switch(
    State(app): State<App>,
    Auth(who): Auth,
    at: Path<(String, String)>,
    body: Json<Value>,
) -> ApiResult<Json<Value>> {
    let now = body.get("on").and_then(Value::as_bool).unwrap_or(true);
    let (pipeline, incomplete) = door(&app).switched(&at.0.0, &at.0.1, now, &who).await?;
    let mut answer = json!({ "pipeline": pipeline });
    if let Some(said) = incomplete {
        answer["incomplete"] = json!(said);
    }
    Ok(Json(answer))
}

async fn remove(
    State(app): State<App>,
    Auth(who): Auth,
    at: Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "trash": door(&app).remove(&at.0.0, &at.0.1, &who).await? })))
}
