//! A new project's first steps, asked at the API's door (card 1422): each one
//! of the narrow actions under `projects:begin` (`setup::started`), done by the
//! runner as whoever asks, the same as the bot's door, the command line and a
//! process do it.

use axum::extract::{Path, State};
use axum::routing::post;
use axum::{Json, Router};
use kernel::Error;
use serde_json::Value;

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new().route("/begin/{step}", post(step))
}

/// `POST /api/begin/<step>` with what the step is handed, as `{ "project": "shop", ... }`.
async fn step(
    State(app): State<App>,
    Auth(who): Auth,
    Path(step): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let steps: Vec<&str> = setup::started::HOLDS.iter().map(|(name, _)| *name).collect();
    if !steps.contains(&step.as_str()) {
        return Err(Error::not_found(format!(
            "`{step}` is none of a new project's first steps: {}",
            steps.iter().map(|one| format!("`{one}`")).collect::<Vec<_>>().join(", ")
        ))
        .into());
    }
    setup::started::may_step(&who, &step)?;
    let Value::Object(args) = body else {
        return Err(
            Error::invalid("what a step is handed is a JSON object, as `{ \"project\": \"shop\" }`").into()
        );
    };
    let project = args.get("project").and_then(Value::as_str).map(str::to_string);
    if step == "team.apply"
        && let Some(id) = project.as_deref().map(str::trim).filter(|id| !id.is_empty() && who.opens(id))
    {
        setup::started::needs_fleet(&app.engine, &app.studio, id, &who).await?;
    }
    if step == "project.brief" {
        setup::started::may_brief(&app.engine, &who, &args).await?;
    }
    if step == "interview.start" {
        setup::started::may_interview(&app.engine, &app.studio, &who, &args).await?;
    }
    let done =
        app.engine.act(&step, project, who, args).await.map_err(|failed| Error::invalid(failed.message))?;
    Ok(Json(done))
}
