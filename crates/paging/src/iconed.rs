//! A site's small icon before each link to it on a page (card 963), fetched by the factory and by nothing else.
//!
//! Fetching an icon tells the site that a link to it is kept here, so it is a setting of the factory, off for a new
//! one, turned on by whoever manages it in Settings ([`FETCHING`]). With it on, the factory fetches a site's icon
//! once, as a link to that site is first written into a page: what a page of a wiki says as a revision of it is kept,
//! and what a library's document says as its file is written by anybody or any blueprint; never as a page is viewed,
//! and a site asked once, whether it answered or not, is not asked again ([`crate::fetched`]). It asks the site itself
//! for `/favicon.ico`, over https where the link says so, at most 64 KB within five seconds, and no service of anybody
//! else's; the icon is kept in the data folder and handed to pages from here (`GET /api/icons/{site}`). With it off,
//! nothing is fetched, and a link is drawn with a plain mark.

use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, put};
use axum::{Json, Router};
use kernel::{Error, Source};
use serde_json::{Value, json};

use crate::ApiResult;
use crate::{App, Auth};

/// Where the setting and the sites tried are kept, in the factory's small state.
const NAMESPACE: &str = "icons";
/// Whether the factory fetches sites' icons: `true`, or nothing (off).
const FETCHING: &str = "fetching";
/// What an icon is kept as, by the site it is of, in the small state's namespace and the data folder's folder.
const KIND: &str = "icons-of";
/// The most an icon may be.
const MOST: usize = 64 * 1024;
/// What is said of the setting, and of an icon fetched or not had.
pub const TURNED: &str = "system.icons";
pub const KEPT: &str = "site.icon.kept";
pub const MISSING: &str = "site.icon.missing";

pub fn routes() -> Router<App> {
    Router::new()
        .route("/icons", get(listed))
        .route("/icons/fetching", put(turn))
        .route("/icons/{site}", get(icon))
}

/// Whether the factory fetches sites' icons.
pub async fn fetching(app: &App) -> kernel::Result<bool> {
    Ok(app.journal.kv_get(NAMESPACE, FETCHING).await?.and_then(|value| value.as_bool()).unwrap_or(false))
}

/// `GET /api/icons`: whether icons are fetched. Which sites have one is not listed: a page asks for the icon of each
/// site its own links name, which it may read, and no more is said of what other pages link to.
async fn listed(State(app): State<App>, Auth(_who): Auth) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "fetching": fetching(&app).await? })))
}

/// `PUT /api/icons/fetching`: `{ "on": true }`, by whoever manages the factory.
async fn turn(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    who.require("admin")?;
    let on =
        body.get("on").and_then(Value::as_bool).ok_or_else(|| Error::invalid("`on` is true or false"))?;
    let said = json!({ "on": on, "by": who.actor(), "by_name": who.name });
    let source = Source::actor(who.actor());
    app.journal
        .write(move |writing| {
            writing.keep(NAMESPACE, FETCHING, &json!(on))?;
            writing.say(TURNED, source, said)
        })
        .await?;
    Ok(Json(json!({ "fetching": on })))
}

/// `GET /api/icons/{site}`: a kept icon, to anybody signed in; nothing is fetched here.
async fn icon(State(app): State<App>, Auth(_who): Auth, Path(site): Path<String>) -> ApiResult<Response> {
    let Some(file) = kernel::sites::file_of(&site) else {
        return Err(Error::invalid(format!(
            "`{site}` is not a site: a host, with its port where it says one"
        ))
        .into());
    };
    let found = crate::fetched::Fetcher::new(&app.journal, &app.place.data, KIND)?.kept(&file);
    Ok(match found {
        Some(bytes) if fetching(&app).await? => (
            [
                (header::CONTENT_TYPE, kernel::sites::kind_of(&bytes)),
                (header::CACHE_CONTROL, "private, max-age=86400"),
            ],
            bytes,
        )
            .into_response(),
        _ => StatusCode::NOT_FOUND.into_response(),
    })
}

/// Follows what is written ([`crate::fetched::WRITTEN`]: a page's revision kept, a library's document written), and
/// fetches the icon of each site it links to that was never asked, while the setting is on. Never as a page is
/// viewed: a view writes nothing.
pub async fn follow(app: App) {
    let mut heard = app.journal.follow_every(app.journal.now(), crate::fetched::WRITTEN);
    let pages = topics::Topics::new(app.journal.clone(), app.studio.clone(), Some(app.engine.clone()));
    let Ok(fetcher) = fetcher(&app) else { return };
    while let Ok(event) = heard.next().await {
        if !fetching(&app).await.unwrap_or(false) {
            continue;
        }
        let Some((body, summary, _)) = crate::fetched::written(&app, &pages, &event).await else { continue };
        for linked in kernel::sites::linked(&format!("{body}\n{summary}")) {
            let _ = icon_of(&fetcher, &linked).await;
        }
    }
}

/// The fetcher of sites' icons.
pub fn fetcher(app: &App) -> kernel::Result<crate::fetched::Fetcher> {
    crate::fetched::Fetcher::new(&app.journal, &app.place.data, KIND)
}

/// Fetches the icon of the site `linked` names where it was never asked: as a link to it is written, or as a bookmark
/// of it is chosen (`bookmarked`).
pub async fn icon_of(
    fetcher: &crate::fetched::Fetcher,
    linked: &kernel::sites::Linked,
) -> kernel::Result<()> {
    let Some(file) = kernel::sites::file_of(&linked.site) else { return Ok(()) };
    let url = format!("{}://{}/favicon.ico", if linked.secure { "https" } else { "http" }, linked.site);
    let site = linked.site.clone();
    let said = move |kept: bool| (if kept { KEPT } else { MISSING }, json!({ "site": site }));
    let fits: fn(&[u8]) -> bool = |bytes| kernel::sites::kind_of(bytes) != "application/octet-stream";
    fetcher.once((&linked.site, &file), &url, (MOST, fits), said).await?;
    Ok(())
}
