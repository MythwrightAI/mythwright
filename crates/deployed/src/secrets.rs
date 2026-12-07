//! The secrets the factory keeps for the programs behaviours run.
//!
//! A value comes in once, in the body of the request that sets it, and is
//! never given out again by any route: what is listed is names. Setting
//! and taking away are the owner's. Seeing which there are is for whoever
//! may use them, since a behaviour that names one has to be written by
//! somebody who knows it is there.
//!
//! The owner may also ask where each is named (`?named=true`): which
//! agents are handed it, which services are started with it, which
//! running instances' texts name it. That is what says what would break
//! before one is taken away, and it is the owner's to see: it says who
//! holds which key.

use std::collections::BTreeMap;

use axum::extract::{Path, Query, State};
use axum::routing::{get, put};
use axum::{Json, Router};
use runner::ProcessFilter;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::ApiResult;
use crate::{App, Auth};
use kernel::body::required;

pub fn routes() -> Router<App> {
    Router::new()
        .route("/secrets", get(secrets))
        .route("/secrets/{name}", put(secret_set).delete(secret_remove))
}

#[derive(Deserialize)]
struct Asked {
    /// Each with where it is named, and who set it: the owner's to ask.
    #[serde(default)]
    named: bool,
    /// Of one workspace (card 1058): those something of its projects names, and those nothing of a project names.
    workspace: Option<String>,
}

async fn secrets(
    State(app): State<App>,
    Auth(who): Auth,
    Query(asked): Query<Asked>,
) -> ApiResult<Json<Value>> {
    who.require("secrets:use")?;
    let space = match asked.workspace.as_deref().filter(|said| !said.is_empty()) {
        Some(said) => Some(app.studio.workspaces.asked(said, &who).await?),
        None => None,
    };
    let mut kept = app.hosting.secrets()?.list();
    if !asked.named {
        if let Some(space) = &space {
            let named = named(&app).await?;
            kept.retain(|one| named.get(&one.name).is_none_or(|places| places.within(space).is_some()));
        }
        return Ok(Json(json!({ "secrets": kept })));
    }
    who.require("admin")?;
    let mut named = named(&app).await?;
    // Of one workspace: each secret named by something of it, or by nothing of a project, what names it there, and
    // whether it is the factory's (named by nothing of a project); the rest are not listed.
    let mut factory = std::collections::BTreeSet::new();
    if let Some(space) = &space {
        // Each once: one that is kept and named is in both.
        let names: std::collections::BTreeSet<String> =
            kept.iter().map(|one| one.name.clone()).chain(named.keys().cloned()).collect();
        for name in names {
            let places = named.remove(&name).unwrap_or_default();
            match places.within(space) {
                Some((places, theirs)) => {
                    if !theirs {
                        factory.insert(name.clone());
                    }
                    named.insert(name, places);
                }
                None => kept.retain(|one| one.name != name),
            }
        }
    }
    let by = set_by(&app).await;
    let mut listed: Vec<Value> = kept
        .iter()
        .map(|one| {
            json!({
                "name": one.name,
                "set": one.set,
                "set_by": by.get(&one.name),
                "kept": true,
                "named": named.remove(&one.name).unwrap_or_default().said(),
                "factory": factory.contains(&one.name),
            })
        })
        .collect();
    // What is named somewhere and kept nowhere: a program that wants it
    // will not start, and whoever looks should see that before it does.
    listed.extend(named.into_iter().map(|(name, places)| {
        let factory = factory.contains(&name);
        json!({ "name": name, "set": Value::Null, "set_by": Value::Null, "kept": false, "named": places.said(), "factory": factory })
    }));
    Ok(Json(json!({ "secrets": listed })))
}

/// Where one secret is named.
#[derive(Default)]
struct Places {
    agents: Vec<Value>,
    services: Vec<Value>,
    processes: Vec<Value>,
}

impl Places {
    fn said(&self) -> Value {
        json!({ "agents": self.agents, "services": self.services, "instances": self.processes })
    }

    /// What of these names it in `space`, and whether any of it is of one of its projects: nothing where all of it is
    /// of another workspace's projects. What is of no project is every workspace's.
    fn within(&self, space: &studio::Workspace) -> Option<(Places, bool)> {
        let held = |all: &[Value]| -> Vec<Value> {
            all.iter().filter(|one| space.holds(one["project"].as_str())).cloned().collect()
        };
        let places = Places {
            agents: held(&self.agents),
            services: held(&self.services),
            processes: held(&self.processes),
        };
        let every = [&places.agents, &places.services, &places.processes];
        let theirs = every
            .iter()
            .any(|all| all.iter().any(|one| one["project"].as_str().is_some_and(|p| !p.is_empty())));
        let anything = [&self.agents, &self.services, &self.processes].iter().any(|all| !all.is_empty());
        let none_here = every.iter().all(|all| all.is_empty());
        if anything && none_here {
            return None;
        }
        Some((places, theirs))
    }
}

/// Every secret that is named somewhere, with where: by an agent that is
/// handed it, by a service that is started with it, and in the text of an
/// instance that is running.
async fn named(app: &App) -> kernel::Result<BTreeMap<String, Places>> {
    let mut all: BTreeMap<String, Places> = BTreeMap::new();
    for slot in app.agents.slots().await? {
        for (variable, name) in &slot.secrets {
            all.entry(name.clone()).or_default().agents.push(json!({
                "name": slot.name, "project": slot.project, "variable": variable, "active": slot.active,
            }));
        }
    }
    let live = ProcessFilter { live_only: true, limit: 100_000, ..ProcessFilter::default() };
    let processes = app.engine.processes(live).await?;
    for process in &processes {
        // What its environment lists is the environment's, and not the
        // factory's of the same name (`runner::environs`).
        let theirs = match (process.project.as_deref(), process.environment.as_str()) {
            (Some(project), under) if !under.is_empty() => app.engine.environment_of(project, under).await?,
            _ => None,
        };
        let names = hosting::secrets::names_in(&said_by(app, &process.source), &process.params).into_iter();
        for name in
            names.filter(|name| theirs.as_ref().is_none_or(|theirs| !theirs.secrets.contains_key(name)))
        {
            // A service the instance started is said as the service: once is enough.
            let places = all.entry(name).or_default();
            places.processes.push(json!({
                "id": process.id, "blueprint": process.behaviour, "key": process.key, "project": process.project,
            }));
        }
    }
    // Each once: one that is kept and named is in both.
    let names: std::collections::BTreeSet<String> =
        all.keys().cloned().chain(app.hosting.secrets()?.list().into_iter().map(|one| one.name)).collect();
    for name in names {
        for (service, variable) in app.hosting.services_handed(&name) {
            all.entry(name.clone()).or_default().services.push(json!({
                "name": service.name, "instance": service.instance, "project": service.project, "variable": variable,
            }));
        }
    }
    Ok(all)
}

/// What an instance runs, as it is written: a behaviour the factory keeps
/// is its script, where each `"secret": <name>` is read as a text's
/// `secret: <name>` is. One that ships says no secret by name.
pub(crate) fn said_by(app: &App, source: &str) -> String {
    let Some((name, version)) = behaviour::of_source(source) else { return source.to_string() };
    app.behaviours
        .source(name, Some(version))
        .map(|script| script.replace("\"secret\":", "secret: "))
        .unwrap_or_default()
}

/// Who last set each secret, as far as the journal still says.
async fn set_by(app: &App) -> BTreeMap<String, String> {
    let query = journal::EventQuery {
        topics: "secret.set".into(),
        limit: 10_000,
        newest_first: true,
        ..Default::default()
    };
    let mut by = BTreeMap::new();
    // Newest first: the first one said of a name is who set what is there.
    for event in app.journal.read_every(query).await.unwrap_or_default() {
        if let (Some(name), Some(who)) = (event.data["name"].as_str(), event.data["by_name"].as_str()) {
            by.entry(name.to_string()).or_insert_with(|| who.to_string());
        }
    }
    by
}

async fn secret_set(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    // Before anything is read of what was sent: who may send it.
    who.require("admin")?;
    app.hosting.set_secret(&name, required(&body, "value")?, &who).await?;
    Ok(Json(json!({ "name": name })))
}

async fn secret_remove(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
) -> ApiResult<Json<Value>> {
    who.require("admin")?;
    app.hosting.remove_secret(&name, &who).await?;
    Ok(Json(json!({ "ok": true })))
}
