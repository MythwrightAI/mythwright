//! The factory's own parts (`shaped`): every part and how it stands, one
//! part with what waits of it, what becomes of a part whose new version
//! waits, and yes or no to the workspace offered. Reading takes
//! `projects:read`; the rest, what managing the factory takes.
//!
//! And the factory's own stylesheet (`shaped::styled`), which every page
//! of the client wears: read as a theme is (`themes:read`), its text, what
//! it names beside it and how it stands; switched on or off by whoever
//! manages the factory.
//!
//! And the start screen (`shaped::started`), what a window shows where no
//! tab is open: read as a theme is, as the file says it where it reads, and
//! as it ships otherwise, with why.
//!
//! And the tabs every channel's Tools panel comes with (`shaped::tooled`),
//! read as a theme is, as the file says them where it reads.
//!
//! And the loading screen (`shaped::booted`), which the daemon writes into
//! the client's page itself: how it stands, read as a theme is.

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, CONTENT_SECURITY_POLICY, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::Error;
use serde_json::Value;

const READ: &str = people::themes::READ;

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/parts", get(listed))
        .route("/parts/part", get(shown))
        .route("/parts/settle", post(settle))
        .route("/parts/workspace", post(answer))
        .route("/parts/style", get(style))
        .route("/parts/style/file", get(style_file))
        .route("/parts/css", get(styled).put(switch))
        .route("/parts/start", get(start))
        .route("/parts/tools", get(tools))
        .route("/parts/booting", get(booting))
}

#[derive(serde::Deserialize)]
struct Asked {
    path: String,
}

fn said<'a>(body: &'a Value, key: &str, what: &str) -> Result<&'a str, Error> {
    body.get(key).and_then(Value::as_str).ok_or_else(|| Error::invalid(format!("`{key}` is needed: {what}")))
}

async fn listed(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    Ok(Json(shaped::settled::listed(&app.shaped).await))
}

async fn shown(
    State(app): State<App>,
    Auth(who): Auth,
    Query(asked): Query<Asked>,
) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    Ok(Json(shaped::settled::shown(&app.shaped, &asked.path)?))
}

/// `{ "path": ..., "how": "take" | "keep" | "leave" | "hand" }`.
async fn settle(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    let path = said(&body, "path", "the part, as `GET /api/parts` lists it")?;
    let how = shaped::settled::How::read(said(&body, "how", "`take`, `keep`, `leave` or `hand`")?)?;
    Ok(Json(shaped::settled::settle(&app.shaped, path, how, &who).await?))
}

/// `{ "set_up": true }` gives the workspace offered; `false` turns it down.
/// With `"internal": "<project>"`, that project is the internal one in place
/// of one made.
async fn answer(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    let yes = body.get("set_up").and_then(Value::as_bool).ok_or_else(|| {
        Error::invalid(
            "`set_up` is needed: true to be given the workspace, or false to be offered it no more",
        )
    })?;
    let internal = body.get("internal").and_then(Value::as_str).filter(|id| !id.is_empty());
    let answer = shaped::offered::answer(&app.shaped, yes, internal, &who).await?;
    if yes {
        Box::pin(crate::moving::install(&app, &app.conducting)).await?;
    }
    Ok(Json(answer))
}

#[derive(serde::Deserialize)]
struct Styled {
    /// What the page shows beside the cookie (`served::carried::SHOWN`), said
    /// again in the address of each file the sheet names, which the browser
    /// fetches by itself.
    #[serde(default)]
    by: Option<String>,
}

/// The factory's own stylesheet as a page wears it, `204` where there is
/// none or it is switched off. Never kept by the browser: saved, it is read
/// again at once.
async fn style(State(app): State<App>, Auth(who): Auth, Query(asked): Query<Styled>) -> ApiResult<Response> {
    who.require(READ)?;
    let by =
        asked.by.filter(|by| !by.is_empty()).map(|by| format!("&by={}", kernel::addressed::written(&by)));
    let to = |path: &str| {
        format!(
            "/api/parts/style/file?path={}{}",
            kernel::addressed::written(path),
            by.as_deref().unwrap_or_default()
        )
    };
    Ok(match app.shaped.sheet(to) {
        Some(text) => (
            [
                (CONTENT_TYPE, "text/css; charset=utf-8"),
                (X_CONTENT_TYPE_OPTIONS, "nosniff"),
                (CACHE_CONTROL, "no-store"),
            ],
            text,
        )
            .into_response(),
        None => (StatusCode::NO_CONTENT, [(CACHE_CONTROL, "no-store")]).into_response(),
    })
}

/// A picture or a font of the application project that the sheet names:
/// inert opened by itself, as a project's file is.
async fn style_file(
    State(app): State<App>,
    Auth(who): Auth,
    Query(asked): Query<Asked>,
) -> ApiResult<Response> {
    who.require(READ)?;
    let (bytes, kind) = app.shaped.sheet_file(&asked.path).ok_or_else(|| {
        Error::not_found(format!(
            "`{}` is no picture or font of the application project: a sheet names those alone",
            asked.path
        ))
    })?;
    let said = [
        (CONTENT_TYPE, kind),
        (X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (CONTENT_SECURITY_POLICY, "sandbox; default-src 'none'; style-src 'unsafe-inline'"),
        (CACHE_CONTROL, "no-cache"),
    ];
    Ok((said, bytes).into_response())
}

/// How the sheet stands: where it is, whether it is there, and whether it is on.
async fn styled(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require(READ)?;
    Ok(Json(app.shaped.styled()))
}

/// `{ "on": true | false }`: the sheet worn by every page, or by none.
async fn switch(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    let on = body.get("on").and_then(Value::as_bool).ok_or_else(|| {
        Error::invalid(
            "`on` is needed: true for the factory's own stylesheet to be worn, false for it not to be",
        )
    })?;
    Ok(Json(app.shaped.switch_style(on, &who).await?))
}

/// The start screen a window shows where no tab is open, and how its file stands.
async fn start(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require(READ)?;
    Ok(Json(app.shaped.start_screen()))
}

/// The tabs every channel's Tools panel comes with (`shaped::tooled`): as the
/// file says them where it reads, and as they ship otherwise, with why.
async fn tools(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require(READ)?;
    Ok(Json(app.shaped.channel_tools()))
}

/// How the factory's own loading screen stands: its files, whether each is
/// used, why one is not, and what was left out of them.
async fn booting(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require(READ)?;
    Ok(Json(app.shaped.booting_stands()))
}
