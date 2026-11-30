//! A project's settings files (`settings`): each as its rows say it, the
//! file asked for (written from the rows, and kept with them from then
//! on), and a file applied to the rows. And where its fleet reports, which
//! its team's file says (`settings::reports`), read and changed alone.
//!
//! A file applied writes rows of tables that steer what runs (a fleet's
//! stages and agents), so it is answered as a write of one of those rows
//! is, once what hears them has taken them (`crate::taken`).

use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use kernel::Error;
use serde_json::{Value, json};
use settings::file::{self, Kind};

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/projects/{id}/settings", get(listed))
        .route("/projects/{id}/settings/following", put(followed))
        .route("/projects/{id}/settings/{kind}", get(shown))
        .route("/projects/{id}/settings/{kind}/export", post(exported))
        .route("/projects/{id}/settings/{kind}/apply", post(applied))
        .route("/projects/{id}/fleet/channel", get(reports).put(report))
}

fn kind_of(name: &str) -> kernel::Result<&'static Kind> {
    file::kind(name).ok_or_else(|| {
        let kinds: Vec<&str> = file::KINDS.iter().map(|kind| kind.name).collect();
        Error::not_found(format!("there is no settings file `{name}`; there are: {}", kinds.join(", ")))
    })
}

/// Every file the project's tables can be said in, as its rows say it.
async fn listed(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
) -> ApiResult<Json<Value>> {
    let mut files = Vec::new();
    for kind in file::KINDS {
        let shown = app.settings.show(&project, kind, &who).await?;
        // A kind none of whose tables the project has says nothing.
        if shown.text.contains("\n[[") || shown.kept {
            files.push(shown);
        }
    }
    let following = app.settings.following(&project).await?;
    Ok(Json(json!({ "files": files, "following": following })))
}

/// Has the project's files followed as they change, applied as whoever
/// asks, or no longer (`on`).
async fn followed(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let on = body.get("on").and_then(Value::as_bool).unwrap_or(true);
    let following = app.settings.follow_files(&project, on, &who).await?;
    Ok(Json(json!({ "following": following })))
}

async fn shown(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, kind)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    let shown = app.settings.show(&project, kind_of(&kind)?, &who).await?;
    Ok(Json(json!(shown)))
}

fn over(body: &Value) -> bool {
    body.get("over").and_then(Value::as_bool).unwrap_or(false)
}

async fn exported(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, kind)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let shown = app.settings.export(&project, kind_of(&kind)?, &who, over(&body)).await?;
    Ok(Json(json!(shown)))
}

/// Applies the file handed (`text`), or the one on the disk.
async fn applied(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, kind)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let kind = kind_of(&kind)?;
    let text = body.get("text").and_then(Value::as_str);
    let before = crate::taken::mark(&app, &project);
    let applied = app.settings.apply(&project, kind, text, &who, over(&body)).await?;
    let mut answer = json!(applied);
    for table in kind.tables {
        crate::taken::said(&app, (&project, table), before, &mut answer).await;
        if answer.get("untaken").is_some() {
            break;
        }
    }
    Ok(Json(answer))
}

/// Where the project's fleet reports: `channel`, by its name, where it is
/// not the project's own.
async fn reports(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    app.studio.projects.get(&project).await?;
    let channel = app.settings.channel_said(&project).await;
    Ok(Json(json!({ "project": project, "channel": channel })))
}

/// Has the project's fleet report in `channel` (by its name or id), or in
/// the project's own where it is `null` or not said: the fleet is there,
/// its agents in the channel, by the answer.
async fn report(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let channel = body.get("channel").and_then(Value::as_str);
    let reports = app.settings.report_in(&project, channel, &who).await?;
    Ok(Json(json!(reports)))
}
