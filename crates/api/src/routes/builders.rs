//! The builders of a project's environments: the blueprints its Run can
//! hand a branch (those that take `branch`: the project's own, then the
//! factory's), each with what it says it does; and New, which writes one
//! of a few shapes as a blueprint of the project's own
//! (`behaviours::builders`), loads it as any blueprint is loaded, held to
//! what whoever asks holds, and says it is the builder of an environment
//! where one is named.

use std::collections::BTreeMap;

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use behaviour::Kind;
use conductor::environs::Environment;
use kernel::{Error, Source};
use serde_json::{Map, Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new().route("/projects/{id}/builders", get(listed).post(made))
}

/// Whether what a blueprint says of itself takes a branch.
fn takes_branch(meta: &Value) -> bool {
    meta["takes"].as_array().is_some_and(|takes| takes.iter().any(|one| one["name"] == "branch"))
}

/// The builders there are for `project`, the project's own first, each once.
pub(super) fn builders(app: &App, project: &str) -> Vec<Value> {
    let own = app.behaviours.list_own(project).into_iter().map(|one| (one, true));
    let factory = app.behaviours.list().into_iter().map(|one| (one, false));
    let mut found: Vec<Value> = Vec::new();
    for (one, own) in own.chain(factory) {
        let name = one["name"].as_str().unwrap_or_default();
        if takes_branch(&one["meta"]) && !found.iter().any(|was| was["name"] == name) {
            found.push(json!({ "name": name, "description": one["meta"]["description"], "own": own }));
        }
    }
    found
}

async fn listed(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    app.studio.projects.get(&id).await?;
    let shapes = behaviours::builders::shapes();
    Ok(Json(json!({ "project": id, "builders": builders(&app, &id), "shapes": shapes })))
}

/// New: `shape`, `name` and what each of its fields is (`fields`), written,
/// loaded as the project's own and, where `environment` names one, said as
/// the builder it is loaded by. A name the project's own has already is
/// refused, so that nothing of somebody's is written over.
async fn made(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    who.require("blueprints:run")?;
    let environment = body["environment"].as_str().filter(|named| !named.is_empty());
    if environment.is_some() {
        environments::asked::may_change(&who)?;
    }
    app.studio.projects.get(&id).await?;
    let name = super::required(&body, "name")?.trim().to_string();
    let shape = super::required(&body, "shape")?;
    let fields = body["fields"].as_object().cloned().unwrap_or_else(Map::new);
    let text = behaviours::builders::written(&id, shape, &name, &fields).map_err(Error::invalid)?;
    if app.behaviours.own_of(&id, &name).is_some() {
        return Err(Error::conflict(format!(
            "`{id}` has a blueprint of its own called `{name}` already: choose another name, or change that one"
        ))
        .into());
    }
    if let Some(environment) = environment {
        app.engine
            .environment_of(&id, environment)
            .await?
            .ok_or_else(|| environments::asked::missing(&id, environment))?;
    }
    let vouch = super::behaved::vouch_as(&app.engine, &who);
    let words = BTreeMap::new();
    let loading = modules::Loading {
        kind: Kind::Script,
        source: &text,
        by: &who,
        project: Some(&id),
        name: Some(&name),
        vouch: &vouch,
        words: &words,
    };
    let loaded = app.behaviours.load_in(loading).await?;
    let mut answer = json!({ "name": loaded.name, "version": loaded.version, "project": id, "source": text });
    if let Some(environment) = environment {
        let change = |listed: &mut Environment| listed.say_deploy(Some(&name));
        let source = Source::actor(who.actor());
        let (listed, _) = app.engine.change_environment(&id, environment, change, &who, source).await?;
        answer["environment"] = super::environments::shown(&app, &id, &listed, &who);
    }
    Ok(Json(answer))
}
