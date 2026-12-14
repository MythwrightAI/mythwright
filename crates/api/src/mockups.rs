//! Mockups, a project's pages and its site, served: the routes, each a
//! call of `served::mockups`, `served::pages` or `served::sites`, which
//! came out of here when this crate was at its ceiling; `served::ways`
//! says what a way in is and what everything under one is sent with.

use axum::body::Bytes;
use axum::extract::{Path, RawQuery, State};
use axum::http::HeaderMap;
use axum::http::header::HOST;
use axum::response::{Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::Error;
use kernel::addressed::sent_on;
use serde_json::{Value, json};
use served::mockups::{mockup, way_into};
use served::pages;
use served::sites;
use served::ways::Kind;

use crate::http::ApiResult;
use crate::state::{App, Auth, SHOWN};
use crate::through::Opened;

/// Follows the folders of the projects whose pages are open, for as long as the daemon runs.
pub async fn follow(app: App) {
    served::pages::follow(&app.studio, &app.ways, &app.journal, app.hosting.watch()).await;
}

/// What is asked of the API about mockups and pages.
pub fn api() -> Router<App> {
    Router::new()
        .route("/mockups/way", post(way))
        .route("/livepages/way", post(page_way))
        .route("/sites/way", post(site_way))
        .route("/projects/{id}/design/publish", post(publish))
}

pub fn routes() -> Router<App> {
    Router::new()
        .route("/mockups/{id}", get(address))
        .route(
            "/mockups/in/{name}",
            get(
                |Path(name): Path<String>, RawQuery(query)| async move { to_way(Kind::Mockup, &name, query) },
            ),
        )
        .route("/mockups/in/{name}/", get(|app, headers, name| page(app, headers, Kind::Mockup, name)))
        .route("/mockups/in/{name}/{*path}", get(|app, headers, at| file(app, headers, Kind::Mockup, at)))
        .route("/pages/{project}/{*path}", get(page_address))
        .route(
            "/pages/in/{name}",
            get(|Path(name): Path<String>, RawQuery(query)| async move { to_way(Kind::Page, &name, query) }),
        )
        .route("/pages/in/{name}/", get(|app, headers, name| page(app, headers, Kind::Page, name)))
        .route("/pages/in/{name}/{*path}", get(|app, headers, at| file(app, headers, Kind::Page, at)))
        .route("/sites/{project}", get(site_address))
        .route(
            "/sites/in/{name}",
            get(|Path(name): Path<String>, RawQuery(query)| async move { to_way(Kind::Site, &name, query) }),
        )
        .route(
            "/sites/in/{name}/",
            get(|app, headers, Path(name), query| site(app, headers, (name, String::new()), query)),
        )
        .route(
            "/sites/in/{name}/{*path}",
            get(|app, headers, Path(at), query| site(app, headers, at, query)).post(site_form),
        )
}

/// Publishes a project's site into a folder of it (`to`, `site` unless
/// said), or, with `send`, hands its files over for the command line to
/// write where it runs.
async fn publish(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    if body["send"] == true {
        let three = app.client.dir();
        return Ok(Json(
            sites::files(&app.studio, &id, (&who, three.as_deref()), &modules::drawn::topics()).await?,
        ));
    }
    let to = body["to"].as_str().unwrap_or(sites::FOLDER);
    let three = app.client.dir();
    let published =
        sites::publish(&app.studio, &id, (to, three.as_deref()), &who, &modules::drawn::topics()).await?;
    Ok(Json(published.as_value()))
}

/// Gives whoever may read a project's design a way in to its site, drawn live.
async fn site_way(
    State(app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let project =
        body["project"].as_str().ok_or_else(|| Error::invalid("say which project, as `project`"))?;
    let (name, until) = sites::open(&app.studio, &app.ways, &who, project, app.journal.now_ms()).await?;
    Ok(Json(
        json!({ "path": Kind::Site.into(&name), "address": format!("/sites/{project}"), "expires": until }),
    ))
}

/// A site's own address: for whoever is signed in and may read the project's design, its way in.
async fn site_address(
    State(app): State<App>,
    opened: Opened,
    Path(project): Path<String>,
    RawQuery(query): RawQuery,
) -> ApiResult<Redirect> {
    let (name, _) = sites::open(&app.studio, &app.ways, &opened.who, &project, app.journal.now_ms()).await?;
    Ok(Redirect::to(&sent_on(&Kind::Site.into(&name), query.as_deref(), SHOWN)))
}

async fn site(
    State(app): State<App>,
    headers: HeaderMap,
    (name, path): (String, String),
    RawQuery(query): RawQuery,
) -> ApiResult<Response> {
    let host = headers.get(HOST).and_then(|host| host.to_str().ok());
    let (now, query) = (app.journal.now_ms(), query.unwrap_or_default());
    // Three, as this program ships it, before anything of the site (card 910).
    if let Some(rest) = path.strip_prefix(served::three::AT) {
        return Ok(
            served::three::serve(app.client.dir(), &app.ways, (Kind::Site, &name), now, host, rest).await?
        );
    }
    // The viewer a model block is drawn in, beside three (card 910, C8).
    if let Some(rest) = path.strip_prefix(served::three::VIEWER) {
        return Ok(
            served::three::viewer(app.client.dir(), &app.ways, (Kind::Site, &name), now, host, rest).await?
        );
    }
    let asked = sites::Asked { name: &name, path: &path, query: &query };
    Ok(sites::serve(&app.studio, &app.ways, now, host, asked, &modules::drawn::topics()).await?)
}

/// A form of a site drawn live, sent (`_forms/<screen>/<form>`).
async fn site_form(
    State(app): State<App>,
    headers: HeaderMap,
    Path((name, path)): Path<(String, String)>,
    RawQuery(query): RawQuery,
    body: Bytes,
) -> ApiResult<Response> {
    let host = headers.get(HOST).and_then(|host| host.to_str().ok());
    let parts: Vec<&str> = path.split('/').collect();
    let ["_forms", screen, form] = parts.as_slice() else {
        return Err(Error::not_found(format!("there is nothing at `{path}` to send a form to")).into());
    };
    let query = query.unwrap_or_default();
    let posted = sites::Posted { name: &name, screen, form, query: &query, body: &body };
    Ok(sites::sent(&app.studio, &app.ways, app.journal.now_ms(), host, posted, &modules::drawn::topics())
        .await?)
}

/// Gives whoever may read a mockup a way in to its files, for showing it.
async fn way(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    let id = body["id"].as_str().ok_or_else(|| Error::invalid("say which mockup, as `id`"))?;
    let (collection, folder) = mockup(&app.studio, &who, id).await?;
    let now = app.journal.now_ms();
    let (name, until) =
        app.ways.kept_on(Kind::Mockup, (&collection.project, &folder), None, body["holds"].as_str(), now);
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
    let (name, until) =
        pages::open(&app.studio, &app.ways, &who, (project, path), body["holds"].as_str(), now).await?;
    let (path, address) = (pages::under(&name, path), pages::address_of(project, path));
    // How long it has left, as well as when that is: a page that shows it
    // asks for a new one before then by its own clock, which need not be
    // the daemon's (a device elsewhere).
    Ok(Json(json!({ "path": path, "address": address, "expires": until, "left": until - now })))
}

/// A mockup's own address: for whoever is signed in and may read it, the
/// way in to it. Opened in a browser, it is asked as a library's pages are
/// (`crate::through`).
async fn address(
    State(app): State<App>,
    opened: Opened,
    Path(id): Path<String>,
    RawQuery(query): RawQuery,
) -> ApiResult<Redirect> {
    let (collection, folder) = mockup(&app.studio, &opened.who, &id).await?;
    let (name, _) = app.ways.open(&collection.project, &folder, app.journal.now_ms());
    Ok(Redirect::to(&sent_on(&way_into(&name), query.as_deref(), SHOWN)))
}

/// A page's own address: for whoever is signed in and may read the
/// project's files, the page under a way in, asked as a mockup's address is.
/// What was asked after its `?` goes with it (card 1260): a page that reads
/// its own address (an engine opened at a frame) is opened by it in a tab.
async fn page_address(
    State(app): State<App>,
    opened: Opened,
    Path((project, path)): Path<(String, String)>,
    RawQuery(query): RawQuery,
) -> ApiResult<Redirect> {
    let (name, _) =
        pages::open(&app.studio, &app.ways, &opened.who, (&project, &path), None, app.journal.now_ms())
            .await?;
    Ok(Redirect::to(&sent_on(&pages::under(&name, &path), query.as_deref(), SHOWN)))
}

/// A way in is a folder's address: what its page links to is beside it, and
/// what was asked after its `?` goes with it.
fn to_way(kind: Kind, name: &str, query: Option<String>) -> Redirect {
    Redirect::temporary(&sent_on(&kind.into(name), query.as_deref(), SHOWN))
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
    // Three, as this program ships it, before the folder's own files: `_app/` of a way in is the program's (card 910).
    if let Some(rest) = path.strip_prefix(served::three::AT) {
        return Ok(served::three::serve(app.client.dir(), &app.ways, (kind, &name), now, host, rest).await?);
    }
    if let Some(rest) = path.strip_prefix(served::three::VIEWER) {
        return Ok(served::three::viewer(app.client.dir(), &app.ways, (kind, &name), now, host, rest).await?);
    }
    Ok(served::ways::serve(&app.studio, &app.ways, kind, now, host, &name, &path).await?)
}
