//! What the program says of itself, for the client's page about it: what it is for (`docs/about.md`), the guides of
//! `docs/` marked public, each as a page, the packages installed and
//! whether each is the one that came, to whoever may read them, and where
//! this factory keeps its data, to whoever may manage it. All of it came with the program
//! (`manual::guides`), as the notes of each release did, and nothing is
//! fetched to show it. A guide made a page is `served::documented`'s.

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use kernel::Error;
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};
use served::documented::{ABOUT, guide_page as page_of, guide_title as title_of};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/about", get(about))
        .route("/about/guides/{name}", get(guide))
        .route("/routes", get(routes_served))
}

/// Every route the daemon serves, by area, as the API guide writes it
/// down (`manual::routes`), to anybody signed in: what a route takes is
/// no secret, and what it does for whoever asks is still held to them.
async fn routes_served(Auth(_): Auth) -> Json<Value> {
    Json(json!({
        "areas": manual::routes::areas(),
        "routes": manual::routes::routes(),
        "sender": manual::routes::sender(),
    }))
}

/// What the program is for, as a page; the guides there are, by name and
/// what each calls itself, in the order they are kept; and, to whoever may
/// manage the factory and nobody else, the folder its data is kept in.
async fn about(State(app): State<App>, Auth(who): Auth) -> Json<Value> {
    let guides: Vec<Value> = manual::guides::GUIDES
        .iter()
        .filter(|(name, _)| *name != ABOUT)
        .map(|(name, text)| json!({ "name": name, "title": title_of(name, text) }))
        .collect();
    let about = manual::guides::guide(ABOUT);
    let mut told =
        json!({ "title": title_of(ABOUT, about), "html": page_of(ABOUT, about), "guides": guides });
    // The packages installed, to whoever may read them: each the one that
    // came with this version, another than the one that came, or one that
    // came with none (installed from a manifest of somebody's own).
    if who.can("agents:read") {
        let (came, behind) = (app.agents.came_names(), app.agents.behind_by());
        let packages: Vec<Value> = app
            .agents
            .extensions()
            .iter()
            .map(|one| {
                let stands = match (came.contains(&one.name), behind.contains_key(&one.name)) {
                    (false, _) => "own",
                    (true, true) => "differs",
                    (true, false) => "came",
                };
                json!({ "name": one.name, "title": one.title, "stands": stands })
            })
            .collect();
        told["packages"] = json!(packages);
    }
    if who.can("admin") {
        let data = kernel::whole::whole(&app.place.data).unwrap_or_else(|_| app.place.data.clone());
        told["data"] = json!(data.to_string_lossy());
    }
    Json(told)
}

/// One guide as a page, by its name, for anybody signed in.
async fn guide(Auth(_): Auth, Path(name): Path<String>) -> ApiResult<Json<Value>> {
    let (name, text) = manual::guides::GUIDES
        .iter()
        .find(|(called, _)| *called == name && *called != ABOUT)
        .ok_or_else(|| Error::not_found(format!("there is no guide called `{name}`")))?;
    Ok(Json(json!({ "name": name, "title": title_of(name, text), "html": page_of(name, text) })))
}
