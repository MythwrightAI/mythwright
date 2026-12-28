//! Workspaces: what gathers the projects, and the channels, that belong
//! together ([`studio::workspaces`]). Grouping and nothing else: nothing
//! here lets anybody in or keeps anybody out.

use axum::extract::{Path, State};
use axum::routing::{get, put};
use axum::{Json, Router};
use kernel::Error;
use runner::ProcessFilter;
use serde_json::{Value, json};
use studio::Belongs;
use studio::whereto::{Goes, opened};

use crate::ApiResult;
use crate::{App, Auth};
use kernel::body::{required, text};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/workspaces", get(listed).post(create))
        .route("/workspaces/{id}", get(one).patch(rename).delete(remove))
        .route("/projects/{id}/workspace", put(place_project))
        .route("/channels/{id}/belongs", put(place_channel))
}

/// Every workspace, by what it is called, with what is in each, and
/// which of them is the usual one (`usual`: where a project goes when
/// nobody says). Whoever may read projects reads this: it says which of
/// them go together.
async fn listed(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    let all = app.studio.workspaces.list_for(&who).await?;
    let usual = all.iter().find(|one| one.usual).map(|one| one.id.clone());
    Ok(Json(json!({ "workspaces": all, "usual": usual })))
}

async fn one(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    let workspaces = &app.studio.workspaces;
    Ok(Json(json!(workspaces.shown_to(workspaces.get(&id).await?, &who).await?)))
}

async fn create(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    Ok(Json(json!(app.studio.workspaces.create(required(&body, "name")?, &who).await?)))
}

/// Calls one something else: `{ "name": ... }`. Its id stays.
async fn rename(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let workspaces = &app.studio.workspaces;
    // Of one whoever asks may see, and of no other, which is not there for them (decision 0012, D8).
    workspaces.shown_to(workspaces.get(&id).await?, &who).await?;
    let renamed = workspaces.rename(&id, required(&body, "name")?, &who).await?;
    Ok(Json(json!(workspaces.shown_to(renamed, &who).await?)))
}

/// Takes one away, and nothing that was in it: `{ "to": "<workspace>" }`
/// says where its projects and its own channels go, which one that holds
/// any is not taken away without. A request with no body is one that
/// says nowhere. The last workspace there is stays. Moving its channels
/// is asked what saying what a channel belongs to is asked, of whoever
/// removes it and for each channel it holds.
async fn remove(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    body: Option<Json<Value>>,
) -> ApiResult<Json<Value>> {
    let body = body.map(|Json(body)| body).unwrap_or_default();
    let to = text(&body, "to");
    // Of one whoever asks may see, into one they may see (decision 0012, D8).
    let workspaces = &app.studio.workspaces;
    workspaces.shown_to(workspaces.get(&id).await?, &who).await?;
    if let Some(to) = to {
        workspaces.shown_to(workspaces.get(to).await?, &who).await?;
    }
    let gone = app.studio.workspaces.remove(&id, to, &who).await?;
    // By its id, however it was named.
    let to = match to {
        Some(to) => app.studio.workspaces.get(to).await.ok().map(|one| one.id),
        None => None,
    };
    Ok(Json(json!({
        "id": gone.id, "name": gone.name, "projects": gone.projects, "channels": gone.channels, "to": to,
    })))
}

/// Puts a project in a workspace, out of the one it is in: `{ "workspace":
/// "<id>" }`. A project is always in one, so `null` is refused, saying so.
async fn place_project(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    // What it takes, before any workspace is looked for: whoever lacks it learns of none (card 1854).
    who.require("projects:write")?;
    who.require("admin")?;
    let Some(asked) = body.get("workspace") else {
        return Err(Error::invalid("`workspace` is needed: the workspace it is to be in").into());
    };
    // Into one whoever asks opens, and not only one they are shown (decision 0012, D8).
    let into = match asked.as_str() {
        Some(into) => opened(&app.studio, Goes::Project, Belongs::Workspace(into), &who).await?,
        None => None,
    };
    let workspace = app.studio.workspaces.place_project(&id, into.as_deref(), &who).await?;
    Ok(Json(json!({ "project": id, "workspace": workspace.id })))
}

/// Says what a channel belongs to: `{ "project": ... }` or `{ "workspace":
/// ... }`. Neither is refused: a channel is always a project's or a
/// workspace's. Refused while something that is
/// running for the channel's project says it posts there: that is the
/// project's own channel, where its fleet reports and where the factory's
/// bot is asked about that project.
async fn place_channel(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let reader = app.studio.channels.may_write(&id, &who).await?;
    let belongs = channelled::belonging(&body)?;
    let channel = app.studio.channels.get(&reader, &id).await?;
    if belongs == Belongs::Nothing {
        return Err(studio::workspaces::to_nothing(&channel.name).into());
    }
    // One whoever asks does not open is not there for them: asked before what posts in the channel is looked at.
    channelled::opened(&app.studio, belongs, &who).await?;
    if let Some(project) = &channel.project
        && belongs != Belongs::Project(project)
    {
        let filter = ProcessFilter { live_only: true, limit: 10_000, ..ProcessFilter::default() };
        let live = app.engine.processes(filter).await?;
        let posting = channelled::posts_in(&channel, &live);
        if let Some(first) = posting.iter().find(|one| one.project.as_deref() == Some(project.as_str())) {
            return Err(Error::conflict(format!(
                "#{} is the channel of `{project}`: `{}` ({}, {}) is running for that project and posts there. \
                 Stop it first (`{cli} stop {}`), and then say what the channel belongs to",
                channel.name,
                first.key,
                first.behaviour,
                first.id,
                first.id,
                cli = brand::CLI,
            ))
            .into());
        }
    }
    let channel = app.studio.workspaces.place_channel(&channel.id, belongs, &who).await?;
    let workspace = app.studio.workspaces.of_channel(&channel.id).await?;
    Ok(Json(
        json!({ "channel": channel.id, "name": channel.name, "project": channel.project, "workspace": workspace }),
    ))
}
