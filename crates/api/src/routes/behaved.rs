//! Behaviours the factory keeps: loaded from a text, listed, shown with
//! their versions, one made current, and one asked once with a view, with
//! nothing done of its answer.
//!
//! What a behaviour is and how it is read is `behaviour`'s; loading one and
//! running it held to its fuel, memory and time is `modules`', which keeps
//! each version (`modules::Kept`). These routes are the door to it, as the
//! command line's `behaviour` is.

use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use behaviour::Kind;
use kernel::Error;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/behaviours", get(list).post(load))
        .route("/behaviours/{name}", get(show))
        .route("/behaviours/{name}/current", put(current))
        .route("/behaviours/{name}/try", post(tried))
}

async fn list(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("blueprints:read")?;
    Ok(Json(json!({ "behaviours": app.behaviours.list() })))
}

#[derive(Deserialize)]
struct Load {
    source: String,
    /// `script` or `module`, where the file's name does not say.
    #[serde(default)]
    kind: Option<String>,
    /// The file it was read from, whose ending says its kind.
    #[serde(default)]
    file: Option<String>,
}

/// Loads a text as a behaviour and keeps it as a version, made current.
async fn load(State(app): State<App>, Auth(who): Auth, Json(asked): Json<Load>) -> ApiResult<Json<Value>> {
    who.require("blueprints:run")?;
    let kind = match (&asked.kind, &asked.file) {
        (Some(word), _) => modules::kind_of(word).map_err(Error::invalid)?,
        (None, Some(file)) => modules::kind_of_file(file).ok_or_else(|| {
            Error::invalid(format!(
                "`{file}` does not say what it is written as: a behaviour is a `.js` or a `.wat` file, or say its \
                 kind"
            ))
        })?,
        (None, None) => Kind::Script,
    };
    let loaded = app.behaviours.load(kind, &asked.source, &who).await?;
    Ok(Json(json!({
        "name": loaded.name, "version": loaded.version, "kind": modules::kind_word(loaded.kind), "new": loaded.new,
    })))
}

async fn show(State(app): State<App>, Auth(who): Auth, Path(name): Path<String>) -> ApiResult<Json<Value>> {
    who.require("blueprints:read")?;
    let versions = app.behaviours.versions(&name)?;
    Ok(Json(json!({ "name": name, "versions": versions })))
}

#[derive(Deserialize)]
struct Current {
    version: String,
}

async fn current(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
    Json(asked): Json<Current>,
) -> ApiResult<Json<Value>> {
    who.require("blueprints:run")?;
    app.behaviours.make_current(&name, &asked.version, &who).await?;
    Ok(Json(json!({ "name": name, "current": asked.version })))
}

#[derive(Deserialize)]
struct Tried {
    #[serde(default)]
    view: Value,
    #[serde(default)]
    version: Option<String>,
}

/// Asks a behaviour once with a view: its answer and whether it is read,
/// or why its asking failed. Nothing is done of it.
async fn tried(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
    Json(asked): Json<Tried>,
) -> ApiResult<Json<Value>> {
    who.require("blueprints:read")?;
    let view = match asked.view {
        Value::Null => json!({}),
        view => view,
    };
    Ok(Json(app.behaviours.ask(&name, asked.version.as_deref(), &view).await?))
}
