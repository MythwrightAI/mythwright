//! A project's repository as its Git page shows it (`places::seen`), and
//! what an installed package says it shows of a repository it serves
//! (`agents::shown`), each for whoever may read the project; and being
//! told that a repository may have changed, which the page reads again by.
//!
//! The first only reads the repository, the one way git is asked. The
//! second runs a package's program, which reaches the service it is for:
//! it is done only when a page asks for that one part, and takes what
//! using the package's actions takes (`extensions:<package>`) of whoever
//! asks.

use std::time::Instant;

use axum::extract::{Path as Route, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::Error;
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/projects/{id}/git", get(seen))
        .route("/projects/{id}/git/{package}/{part}", get(part))
        .route("/projects/{id}/git/commits/known", post(known))
        .route("/projects/{id}/git/commits/{commit}", get(commit))
}

#[derive(serde::Deserialize)]
struct Words {
    words: Vec<String>,
}

/// Which of the words are commits of the project's repository, each with the commit whole (`places::commit`).
async fn known(
    State(app): State<App>,
    Auth(who): Auth,
    Route(id): Route<String>,
    Json(asked): Json<Words>,
) -> ApiResult<Json<Value>> {
    let dir = folder(&app, &who, &id).await?;
    Ok(Json(json!({ "project": id, "known": places::commit::known(&dir, &asked.words).await? })))
}

/// One commit of the project's repository, as its view shows it.
async fn commit(
    State(app): State<App>,
    Auth(who): Auth,
    Route((id, commit)): Route<(String, String)>,
) -> ApiResult<Json<Value>> {
    let dir = folder(&app, &who, &id).await?;
    let mut answer = json!(places::commit::shown(&dir, &commit).await?);
    answer["project"] = json!(id);
    Ok(Json(answer))
}

#[derive(serde::Deserialize)]
struct Asked {
    /// The branch whose commits are listed, whole as a branch is listed.
    branch: Option<String>,
}

/// The project's folder, for whoever may read the project.
async fn folder(app: &App, who: &kernel::Principal, id: &str) -> Result<std::path::PathBuf, Error> {
    who.require("projects:read")?;
    app.studio.projects.get(id).await?;
    app.studio.projects.dir_of(id).ok_or_else(|| Error::not_found(format!("there is no project `{id}`")))
}

async fn seen(
    State(app): State<App>,
    Auth(who): Auth,
    Route(id): Route<String>,
    Query(asked): Query<Asked>,
) -> ApiResult<Json<Value>> {
    let dir = folder(&app, &who, &id).await?;
    app.agents.looked().ask(&id);
    if !places::seen::is_repository(&dir) {
        let said =
            format!("`{id}`'s folder is no git repository of its own, so there is nothing of one to show");
        return Ok(Json(json!({ "project": id, "repository": false, "said": said })));
    }
    let started = Instant::now();
    let seen = places::seen::seen(&dir, asked.branch.as_deref()).await;
    let took = started.elapsed().as_secs_f64() * 1000.0;
    app.journal.measure("project.git_read", &[("project", id.as_str())], took, seen.is_ok());
    let seen = seen?;
    let remotes: Vec<(String, String)> =
        seen.remotes.iter().map(|remote| (remote.name.clone(), remote.fetch.clone())).collect();
    let mut answer = json!(seen);
    answer["project"] = json!(id);
    answer["repository"] = json!(true);
    answer["shows"] = json!(app.agents.shown_for(&remotes, &who));
    Ok(Json(answer))
}

async fn part(
    State(app): State<App>,
    Auth(who): Auth,
    Route((id, package, part)): Route<(String, String, String)>,
) -> ApiResult<Json<Value>> {
    let dir = folder(&app, &who, &id).await?;
    let started = Instant::now();
    app.agents.check_extension(&package, "views", Some(&id))?;
    app.agents.check_extension(&package, "actions", Some(&id))?;
    let read = app.agents.shown(&package, &part, &dir, &who).await;
    let took = started.elapsed().as_secs_f64() * 1000.0;
    let labels = [("project", id.as_str()), ("package", package.as_str())];
    app.journal.measure("project.git_shown", &labels, took, read.is_ok());
    Ok(Json(json!(read?)))
}

/// Follows the repository of every project, as `places::seen::follow` says.
pub async fn follow(app: App) {
    let (watch, looked, branched) = (app.hosting.watch().clone(), app.agents.looked(), app.agents.branches());
    let journal = app.journal.clone();
    let of = app.clone();
    let listed = move || {
        let app = of.clone();
        async move {
            let listed = app.studio.projects.list().await.unwrap_or_default().into_iter();
            listed.map(|one| places::seen::Followed {
                id: one.id,
                dir: one.path.into(),
                repository: one.repository,
            })
        }
    };
    let noted = move |project: String, dir: std::path::PathBuf, moved: Vec<_>, was| {
        let app = app.clone();
        async move { crate::coded::said(&app, &project, &dir, &moved, &was).await }
    };
    places::seen::follow(watch, looked, branched, journal, listed, noted).await;
}
