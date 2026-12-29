//! Smart connect (`sources::Connects`): a file of a project asked to be
//! made a table, each asked for listed and shown, and its proposal
//! approved or declined, as whoever asks; a file kept in sync synced now,
//! and one connected once kept in sync. What a body says is the door's.

use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{Value, json};
use sources::Connects;

use crate::http::ApiResult;
use crate::state::{App, Auth};

type Said = Query<std::collections::BTreeMap<String, String>>;

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/connect", get(list).post(ask))
        .route("/connect/{instance}", get(show).post(decide))
        .route("/fills/{project}/{name}/sync", post(sync))
        .route("/fills/{project}/{name}/keep", post(keep))
}

/// Sync now: a round of a pipeline kept in sync with a file, begun as whoever asks.
async fn sync(State(app): State<App>, Auth(who): Auth, at: Path<(String, String)>) -> ApiResult<Json<Value>> {
    Ok(Json(Connects::new(&app.studio, &app.engine).sync(&at.0.0, &at.0.1, &who).await?))
}

/// `{ "key": "<field>" }`: a pipeline connected once kept in sync from now on, each row known by that field.
async fn keep(
    State(app): State<App>,
    Auth(who): Auth,
    at: Path<(String, String)>,
    body: Json<Value>,
) -> ApiResult<Json<Value>> {
    let key = body.get("key").and_then(Value::as_str).unwrap_or_default();
    Ok(Json(
        json!({ "pipeline": Connects::new(&app.studio, &app.engine).keep(&at.0.0, &at.0.1, key, &who).await? }),
    ))
}

/// The agent it names (`agent`) is found here, before anything is read or begun: one whoever asks is not shown is a
/// name nobody has, and neither is asked anything. With none named it is whichever is free.
async fn ask(State(app): State<App>, Auth(who): Auth, body: Json<Value>) -> ApiResult<Json<Value>> {
    Connects::may_ask(&who)?;
    app.agents.may_name(body.get("agent").and_then(Value::as_str).unwrap_or_default(), &who).await?;
    Ok(Json(Connects::new(&app.studio, &app.engine).asked(&body, &who).await?))
}

async fn list(State(app): State<App>, Auth(who): Auth, said: Said) -> ApiResult<Json<Value>> {
    let project = said.get("project").cloned().unwrap_or_default();
    Ok(Json(json!({ "connects": Connects::new(&app.studio, &app.engine).list(&project, &who).await? })))
}

async fn show(State(app): State<App>, Auth(who): Auth, at: Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(Connects::new(&app.studio, &app.engine).show(&at, &who).await?))
}

/// Approving sets the project's pipelines that fill going first, so that what the file came to is kept among them.
/// The connect is held from the check to the saying, so that of two decisions sent at once one is said.
async fn decide(
    State(app): State<App>,
    Auth(who): Auth,
    at: Path<String>,
    body: Json<Value>,
) -> ApiResult<Json<Value>> {
    let door = Connects::new(&app.studio, &app.engine);
    let _held = app.deciding.hold(&at).await;
    let decision = door.decided(&at, &body, &who).await?;
    if decision.approved {
        settings::Fills::new(&app.studio, &app.engine).ready(&decision.project, &who).await?;
    }
    Ok(Json(door.say(decision).await?))
}
