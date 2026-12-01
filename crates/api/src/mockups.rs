//! Mockups and a project's pages, served: the routes, each a call of
//! `served::mockups` or `served::pages`, which came out of here when this
//! crate was at its ceiling; `served::ways` says what a way in is and what
//! everything under one is sent with.

use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::http::header::HOST;
use axum::response::{Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::Error;
use serde_json::{Value, json};
use served::mockups::{mockup, way_into};
use served::pages;
use served::ways::Kind;

use crate::http::ApiResult;
use crate::state::{App, Auth};
use crate::through::Opened;

/// Follows the folders of the projects whose pages are open, for as long as the daemon runs.
pub async fn follow(app: App) {
    served::pages::follow(&app.studio, &app.ways, &app.journal, app.hosting.watch()).await;
}

/// What is asked of the API about mockups and pages.
pub fn api() -> Router<App> {
    Router::new().route("/mockups/way", post(way)).route("/pages/way", post(page_way))
}

pub fn routes() -> Router<App> {
    Router::new()
        .route("/mockups/{id}", get(address))
        .route(
            "/mockups/in/{name}",
            get(|Path(name): Path<String>| async move { to_way(Kind::Mockup, &name) }),
        )
        .route("/mockups/in/{name}/", get(|app, headers, name| page(app, headers, Kind::Mockup, name)))
        .route("/mockups/in/{name}/{*path}", get(|app, headers, at| file(app, headers, Kind::Mockup, at)))
        .route("/pages/{project}/{*path}", get(page_address))
        .route("/pages/in/{name}", get(|Path(name): Path<String>| async move { to_way(Kind::Page, &name) }))
        .route("/pages/in/{name}/", get(|app, headers, name| page(app, headers, Kind::Page, name)))
        .route("/pages/in/{name}/{*path}", get(|app, headers, at| file(app, headers, Kind::Page, at)))
}

/// Gives whoever may read a mockup a way in to its files, for showing it.
async fn way(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    let id = body["id"].as_str().ok_or_else(|| Error::invalid("say which mockup, as `id`"))?;
    let (collection, folder) = mockup(&app.studio, &who, id).await?;
    let now = app.journal.now_ms();
    let (name, until) = app.ways.open(&collection.project, &folder, now);
    Ok(Json(
        json!({ "path": way_into(&name), "address": format!("/mockups/{id}"), "expires": until, "left": until - now }),
    ))
}

/// Gives whoever may read a project's files a way in to its pages, for
/// showing one: `path` is the page under the way in.
async fn page_way(
    State(app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let said =
        |key: &str| body[key].as_str().ok_or_else(|| Error::invalid(format!("say which page, as `{key}`")));
    let (project, path) = (said("project")?, said("path")?);
    let now = app.journal.now_ms();
    let (name, until) = pages::open(&app.studio, &app.ways, &who, project, path, now).await?;
    let (path, address) = (pages::under(&name, path), pages::address_of(project, path));
    // How long it has left, as well as when that is: a page that shows it
    // asks for a new one before then by its own clock, which need not be
    // the daemon's (a device elsewhere).
    Ok(Json(json!({ "path": path, "address": address, "expires": until, "left": until - now })))
}

/// A mockup's own address: for whoever is signed in and may read it, the
/// way in to it. Opened in a browser, it is asked as a library's pages are
/// (`crate::through`).
async fn address(State(app): State<App>, opened: Opened, Path(id): Path<String>) -> ApiResult<Redirect> {
    let (collection, folder) = mockup(&app.studio, &opened.who, &id).await?;
    let (name, _) = app.ways.open(&collection.project, &folder, app.journal.now_ms());
    Ok(Redirect::to(&way_into(&name)))
}

/// A page's own address: for whoever is signed in and may read the
/// project's files, the page under a way in, asked as a mockup's address is.
async fn page_address(
    State(app): State<App>,
    opened: Opened,
    Path((project, path)): Path<(String, String)>,
) -> ApiResult<Redirect> {
    let (name, _) =
        pages::open(&app.studio, &app.ways, &opened.who, &project, &path, app.journal.now_ms()).await?;
    Ok(Redirect::to(&pages::under(&name, &path)))
}

/// A way in is a folder's address: what its page links to is beside it.
fn to_way(kind: Kind, name: &str) -> Redirect {
    Redirect::temporary(&kind.into(name))
}

async fn page(
    app: State<App>,
    headers: HeaderMap,
    kind: Kind,
    Path(name): Path<String>,
) -> ApiResult<Response> {
    serve(app, headers, kind, name, String::new()).await
}

async fn file(
    app: State<App>,
    headers: HeaderMap,
    kind: Kind,
    Path((name, path)): Path<(String, String)>,
) -> ApiResult<Response> {
    serve(app, headers, kind, name, path).await
}

async fn serve(
    State(app): State<App>,
    headers: HeaderMap,
    kind: Kind,
    name: String,
    path: String,
) -> ApiResult<Response> {
    let host = headers.get(HOST).and_then(|host| host.to_str().ok());
    let now = app.journal.now_ms();
    Ok(served::ways::serve(&app.studio, &app.ways, kind, now, host, &name, &path).await?)
}
