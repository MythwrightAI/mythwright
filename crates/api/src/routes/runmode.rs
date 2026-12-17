//! How a project's work is run (card 1426): its mode, read and said, the one
//! row of its table `run-mode` (`settings::run_mode`), changed here as by a
//! cell, its `process` file and `mw project mode`.

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use kernel::Error;
use serde_json::{Value, json};
use typed::run_mode::{MODES, SAID};

use crate::http::ApiResult;
use crate::state::{App, Auth};

/// What each mode does, in a line, where a person chooses one.
const DOES: &[(&str, &str)] = &[
    ("guided", "steps are checked, and you approve each gate"),
    (
        "autopilot",
        "steps are checked, and a gate passes as its checks pass; you are asked when a step runs out of rounds, or spends, publishes or deletes",
    ),
    ("agent", "its agent decides the next step by its own judgment"),
    ("direct", "you direct it, step by step in the channel"),
];

pub fn routes() -> Router<App> {
    Router::new().route("/projects/{project}/run-mode", get(said).put(say))
}

fn answer(mode: &str) -> Value {
    let modes: Vec<Value> = MODES
        .iter()
        .map(|one| {
            let said = SAID.iter().find(|(word, _)| word == one).map_or(*one, |(_, said)| *said);
            let does = DOES.iter().find(|(word, _)| word == one).map_or("", |(_, does)| *does);
            json!({ "mode": one, "said": said, "does": does })
        })
        .collect();
    json!({ "mode": mode, "modes": modes })
}

/// `GET /api/projects/<project>/run-mode`: the mode it runs in, and each it may.
async fn said(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    app.studio.projects.get(&project).await?;
    Ok(Json(answer(app.studio.run_mode(&project).await?)))
}

/// `PUT /api/projects/<project>/run-mode` with `{ "mode": "guided" }`.
async fn say(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let mode = body["mode"].as_str().unwrap_or_default();
    if !MODES.contains(&mode) {
        return Err(Error::invalid(format!(
            "`mode` is one of {}",
            MODES.iter().map(|one| format!("`{one}`")).collect::<Vec<_>>().join(", ")
        ))
        .into());
    }
    let now = settings::run_mode::keep(&app.studio, &project, mode, &who).await?;
    Ok(Json(answer(now)))
}
