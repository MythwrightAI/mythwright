//! Behaviours the factory keeps: loaded from a text, listed, shown with
//! their versions, one made current, and one asked once with a view, with
//! nothing done of its answer; and the behaviours a project runs, each with
//! what it says of itself, what it is written in, its instances there and
//! its latest runs.
//!
//! What a behaviour is and how it is read is `behaviour`'s; loading one and
//! running it held to its fuel, memory and time is `modules`', which keeps
//! each version (`modules::Kept`). These routes are the door to it, as the
//! command line's `behaviour` is.

use std::collections::BTreeMap;

use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use behaviour::Kind;
use conductor::InstanceFilter;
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
        .route("/projects/{id}/behaviours", get(ran))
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

/// A behaviour's versions, with what each says of itself: those the
/// factory keeps, or, for one of the program's own (`std/…`), the one it
/// ships, which is the only one there is.
async fn show(State(app): State<App>, Auth(who): Auth, Path(name): Path<String>) -> ApiResult<Json<Value>> {
    who.require("blueprints:read")?;
    let kept = match app.behaviours.versions(&name) {
        Err(error) if name.contains('/') => error,
        versions => return Ok(Json(json!({ "name": name, "versions": versions? }))),
    };
    let meta = app.engine.behaviour_meta(&name).ok_or(kept)?;
    let version = json!({
        "name": meta.name, "version": meta.version, "kind": "shipped", "meta": shown(&meta), "by": "the program",
        "current": true,
    });
    Ok(Json(json!({ "name": name, "shipped": true, "versions": [version] })))
}

/// What a behaviour says of itself, as it is shown: all of it but its
/// cases, which hold it to its answers as it is loaded and are no part of
/// what it does.
pub(super) fn shown(meta: &behaviour::Meta) -> Value {
    let mut shown = serde_json::to_value(meta).unwrap_or_default();
    if let Some(fields) = shown.as_object_mut() {
        fields.remove("cases");
    }
    shown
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

/// How many of a project's instances are read for its behaviours, and how
/// many of its runs: as many as a list of one project's hands out at most.
const READ: usize = 500;

/// How many runs are handed with each behaviour: the latest, each opened
/// on its own page.
const RUNS: usize = 5;

/// What a behaviour of `name` is written in, and where it is from: what
/// ships in Rust or in JavaScript, what a package brought (JavaScript),
/// or what the factory keeps, as it was loaded.
fn written(app: &App, shipped: &behaviour::Shipped, name: &str) -> (&'static str, &'static str) {
    if behaviours::SCRIPTS.iter().any(|(called, _)| *called == name) {
        return ("javascript", "program");
    }
    if behaviour::Behaviours::find(shipped, name, None).is_ok() {
        return ("rust", "program");
    }
    if name.contains('/') {
        return ("javascript", "package");
    }
    let kind =
        app.behaviours.list().into_iter().find(|one| one["name"] == name).map(|one| one["kind"].clone());
    match kind.as_ref().and_then(Value::as_str) {
        Some("typescript") => ("typescript", "factory"),
        Some("module") => ("webassembly", "factory"),
        _ => ("javascript", "factory"),
    }
}

/// The behaviours a project runs: each whose instances are the project's,
/// by its name, with the version its newest instance runs, what it is
/// written in, what it says of itself (its settings among it), each of its
/// instances there, live ones first, and its latest runs. A text's
/// instance is no behaviour's, and is not listed: how many are running is
/// said (`texts`).
async fn ran(State(app): State<App>, Auth(who): Auth, Path(project): Path<String>) -> ApiResult<Json<Value>> {
    who.require("blueprints:read")?;
    app.studio.projects.get(&project).await?;
    let filter = InstanceFilter { project: Some(project.clone()), limit: READ, ..InstanceFilter::default() };
    let instances = app.engine.instances(filter).await?;
    let mut by_name: BTreeMap<String, Vec<runs::InstanceInfo>> = BTreeMap::new();
    // What runs there as a text and not as a behaviour, counted, so that a
    // page that lists none does not say nothing runs.
    let mut texts = 0;
    for one in instances {
        match behaviour::of_source(&one.source) {
            Some((name, _)) => by_name.entry(name.to_string()).or_default().push(one),
            None => texts += usize::from(one.status.is_live()),
        }
    }
    let recent = app.engine.recent_runs(READ, Some(project.clone())).await?;
    let shipped = behaviours::shipped();
    let mut listed = Vec::new();
    for (name, mut instances) in by_name {
        // Live first, and the newest of each first.
        instances.sort_by_key(|one| (!one.status.is_live(), std::cmp::Reverse(one.updated)));
        let version = behaviour::of_source(&instances[0].source).map(|(_, version)| version.to_string());
        let meta = app.engine.behaviour_meta(&instances[0].source);
        let ids: Vec<&str> = instances.iter().map(|one| one.id.as_str()).collect();
        let mine =
            recent.iter().filter(|run| ids.contains(&run.instance.as_str())).take(RUNS).cloned().collect();
        let runs = crate::handed::runs(&app, &who, mine);
        let (written, from) = written(&app, &shipped, &name);
        let live = instances.iter().filter(|one| one.status.is_live()).count();
        let each: Vec<Value> = instances
            .iter()
            .map(|one| {
                json!({
                    "id": one.id, "key": one.key, "status": one.status, "params": one.params,
                    "updated": one.updated,
                })
            })
            .collect();
        listed.push(json!({
            "name": name,
            "version": version,
            "written": written,
            "from": from,
            "meta": meta.as_ref().map(shown),
            "live": live,
            "instances": each,
            "runs": runs,
        }));
    }
    Ok(Json(json!({ "project": project, "behaviours": listed, "texts": texts })))
}
