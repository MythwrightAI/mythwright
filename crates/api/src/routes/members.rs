//! Who opens which project and workspace (`people::membered`, decision 0012): each change a call of what keeps them,
//! by whoever manages the factory (M5), which says it as theirs. Read by them too: who is a member of what is theirs to
//! say, and so theirs to read.

use axum::extract::{Path, State};
use axum::routing::{get, patch, put};
use axum::{Json, Router};
use kernel::{Error, Principal};
use serde_json::{Value, json};
use studio::membered::Reach;

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/members", get(kept).patch(defaults))
        .route("/projects/{id}/members/{member}", put(name).delete(unname))
        .route("/projects/{id}/reach", patch(open))
        .route("/workspaces/{id}/members/{member}", put(put_in).delete(take_out))
        .route("/workspaces/{id}/reach", patch(new_projects))
}

/// Everything kept of who opens what: each project's named members, each workspace's members with their reach, the
/// projects closed to their workspace, the workspaces whose new projects are made closed, and whether a workspace
/// made from now takes in everybody `whole` somewhere.
async fn kept(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("admin")?;
    Ok(Json(json!(app.studio.identity.membered().kept())))
}

/// A whether said in a body.
fn said(body: &Value, key: &str) -> Result<bool, Error> {
    body.get(key)
        .and_then(Value::as_bool)
        .ok_or_else(|| Error::invalid(format!("say `{key}`: true or false")))
}

/// The project of that id, as one that is not there is answered.
async fn project(app: &App, id: &str) -> Result<String, Error> {
    Ok(app.studio.projects.get(id).await?.id)
}

/// The workspace of that id or name, as one that is not there is answered.
async fn workspace(app: &App, id: &str) -> Result<String, Error> {
    Ok(app.studio.workspaces.get(id).await?.id)
}

/// Whom `word` names: `user:<id>`, `agent:<name>` and `group:<id>` as they are, and a person's handle or email, or an
/// agent's name, as a card's assignee is found. Every agent there is can be named by whoever holds `admin`, which each
/// route that asks this takes: they say who opens what, of projects they do not open themselves too.
async fn who_is(app: &App, word: &str, who: &Principal) -> Result<String, Error> {
    let word = word.trim();
    if ["user:", "agent:", "group:"].iter().any(|kind| word.starts_with(kind)) {
        return Ok(word.to_string());
    }
    app.agents.somebody_of_all(word, who).await
}

/// An agent named as a member is one there is.
async fn there(app: &App, member: &str) -> Result<(), Error> {
    if let Some(agent) = member.trim().strip_prefix("agent:") {
        app.agents.slot(agent).await?;
    }
    Ok(())
}

async fn defaults(
    State(app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let open = said(&body, "new_workspaces_open")?;
    app.studio.identity.set_new_workspaces_open(open, &who).await?;
    Ok(Json(json!({ "new_workspaces_open": open })))
}

/// Asked first, so that who is not the factory's manager learns nothing of what is there by being told it is not.
fn manages(who: &Principal) -> Result<(), Error> {
    who.require("admin")
}

async fn name(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, member)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    manages(&who)?;
    let member = who_is(&app, &member, &who).await?;
    let project = project(&app, &id).await?;
    there(&app, &member).await?;
    let named = |kept: &mut studio::membered::Kept| {
        kept.projects.entry(project.clone()).or_default().insert(member.trim().to_string());
    };
    super::fleetheld::member_held(&app, member.trim(), named).await?;
    app.studio.identity.name_member(&project, &member, &who).await?;
    Ok(Json(json!({ "project": project, "member": member.trim() })))
}

async fn unname(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, member)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    manages(&who)?;
    let member = who_is(&app, &member, &who).await?;
    let unnamed = |kept: &mut studio::membered::Kept| {
        if let Some(named) = kept.projects.get_mut(&id) {
            named.remove(member.trim());
        }
    };
    super::fleetheld::member_held(&app, member.trim(), unnamed).await?;
    app.studio.identity.unname_member(&id, &member, &who).await?;
    Ok(Json(json!({ "project": id, "member": member.trim() })))
}

async fn open(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    manages(&who)?;
    let open = said(&body, "open_to_workspace")?;
    let project = project(&app, &id).await?;
    // Closed or opened, what everybody of its workspace opens moves: held as any narrowing or widening is (§3).
    let reached = |kept: &mut studio::membered::Kept| {
        if open {
            kept.closed.remove(&project);
        } else {
            kept.closed.insert(project.clone());
        }
    };
    super::fleetheld::everyone_held(&app, reached).await?;
    app.studio.identity.open_project(&project, open, &who).await?;
    Ok(Json(json!({ "project": project, "open_to_workspace": open })))
}

async fn put_in(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, member)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    manages(&who)?;
    let member = who_is(&app, &member, &who).await?;
    let reach = Reach::parse(body.get("reach").and_then(Value::as_str).unwrap_or("whole"))?;
    let workspace = workspace(&app, &id).await?;
    there(&app, &member).await?;
    let put = |kept: &mut studio::membered::Kept| {
        kept.workspaces.entry(workspace.clone()).or_default().insert(member.trim().to_string(), reach);
    };
    super::fleetheld::member_held(&app, member.trim(), put).await?;
    app.studio.identity.put_member(&workspace, &member, reach, &who).await?;
    Ok(Json(json!({ "workspace": workspace, "member": member.trim(), "reach": reach })))
}

async fn take_out(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, member)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    manages(&who)?;
    let member = who_is(&app, &member, &who).await?;
    let workspace = workspace(&app, &id).await.unwrap_or(id);
    let taken = |kept: &mut studio::membered::Kept| {
        if let Some(members) = kept.workspaces.get_mut(&workspace) {
            members.remove(member.trim());
        }
    };
    super::fleetheld::member_held(&app, member.trim(), taken).await?;
    app.studio.identity.take_member(&workspace, &member, &who).await?;
    Ok(Json(json!({ "workspace": workspace, "member": member.trim() })))
}

async fn new_projects(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    manages(&who)?;
    let open = said(&body, "new_projects_open")?;
    let workspace = workspace(&app, &id).await?;
    app.studio.identity.set_new_projects_open(&workspace, open, &who).await?;
    Ok(Json(json!({ "workspace": workspace, "new_projects_open": open })))
}
