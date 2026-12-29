//! An environment loaded from a branch: the branches of a project's
//! repository to choose from, fetched fresh when a person asks, the
//! behaviour an environment says it is loaded by, and Run.
//!
//! What a deploy does is the behaviour's, the project's own or one that
//! ships, and nothing here knows it: Run applies that behaviour for the
//! project under the environment, as whoever pressed it, through the one
//! door every apply goes through (`Engine::apply`), handed the branch as
//! its param `branch` (and the commit as `commit`, where it declares one).
//! It is applied under a key of the environment's own (`deploy-<env>`), so
//! that each environment has its one deploy, and with its steps run again
//! each time (`force`) taking the project's own behaviours as they are
//! then (`take`): Run is somebody asking, now. What the environment was
//! last loaded with is kept with it (`Environment::ran`); how that went
//! is the run's to say, and is read from the run as the environment is
//! shown ([`with_ran`]), never kept a second time.
//!
//! Git is asked the one way there is (`kernel::git`). Listing reads the
//! repository; fetching speaks to its remotes, which is the network, and
//! is done only when a person presses for it, as whoever runs the daemon,
//! with nobody prompted: a remote that wants a password is said to have
//! refused, in git's words. A fetch runs what the repository's settings
//! name for reaching a remote (a program to connect with, a helper), so it
//! takes `shell` beside writing the project, as a command does.

use std::path::PathBuf;

use axum::extract::{Path as Route, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use kernel::body::required;
use kernel::{Error, Fields, Source};
use runner::Apply;
use runner::environs::{Environment, Ran, last};
use serde_json::{Value, json};

use crate::ApiResult;
use crate::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/projects/{id}/branches", get(branches))
        .route("/projects/{id}/branches/fetch", post(fetch))
        .route("/projects/{id}/environments/{environment}/deploy", put(say_deploy))
        .route("/projects/{id}/environments/{environment}/run", post(run))
}

/// The key an environment's deploy is applied under in its project.
pub fn key_of(environment: &str) -> String {
    runner::environs::deploy_key(environment)
}

/// The project's folder where it is a repository of its own
/// (`places::fetched::repository`).
fn repository(app: &App, project: &str) -> Result<PathBuf, Error> {
    places::fetched::repository(project, app.studio.projects.dir_of(project))
}

/// The project's branches: for whoever may read the project. One that is
/// no repository says so, and has none.
async fn branches(
    State(app): State<App>,
    Auth(who): Auth,
    Route(id): Route<String>,
) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    app.studio.projects.get(&id).await?;
    Ok(Json(places::fetched::branches(&id, repository(&app, &id)).await?))
}

/// Asks every remote of the project's repository what it has now, as a
/// person pressed for it, and says what that brought
/// (`places::fetched::fetch`).
async fn fetch(State(app): State<App>, Auth(who): Auth, Route(id): Route<String>) -> ApiResult<Json<Value>> {
    who.require("projects:write")?;
    who.require("shell")?;
    app.studio.projects.get(&id).await?;
    let dir = repository(&app, &id)?;
    Ok(Json(places::fetched::fetch(&app.journal, &id, &dir).await?))
}

/// Says the behaviour an environment is loaded by, or none
/// (`{ "blueprint": null }`): for whoever may change the environment. A
/// name is taken only where there is a behaviour of that name for the
/// project, so that a name misspelt is said now and not at Run.
async fn say_deploy(
    State(app): State<App>,
    Auth(who): Auth,
    Route((id, name)): Route<(String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    environments::asked::may_change(&who)?;
    app.studio.projects.get(&id).await?;
    let environment = crate::environs::seen(&app, &who, &id, &name).await?;
    let behaviour = match body.get("blueprint") {
        None => return Err(Error::invalid("`blueprint` is needed: its name, or null for none").into()),
        Some(Value::Null) => None,
        Some(Value::String(said)) if said.trim().is_empty() => None,
        Some(Value::String(said)) => Some(said.trim().to_string()),
        Some(_) => return Err(Error::invalid("`blueprint` is a blueprint's name, or null for none").into()),
    };
    if let Some(behaviour) = &behaviour {
        if let Some(why) = runner::environs::deploy_refused(behaviour) {
            return Err(Error::invalid(why).into());
        }
        // A version is asked for whoever names it, but for the one the environment says already.
        let hidden = environment.deploy.as_ref() != Some(behaviour) && app.engine.hides(behaviour, &who);
        if hidden || app.engine.behaviour_params_in(behaviour, Some(&id)).is_none() {
            return Err(Error::not_found(format!(
                "there is no blueprint `{behaviour}` for `{id}`: load one of your own (`{} blueprint load`), \
                 or name one that ships",
                brand::CLI
            ))
            .into());
        }
    }
    let change = |environment: &mut Environment| environment.say_deploy(behaviour.as_deref());
    let source = Source::actor(who.actor());
    let (environment, changed) = app.engine.change_environment(&id, &name, change, &who, source).await?;
    let under = under(&app, &who, &id).await;
    let shown = crate::environs::shown(&app, &id, &environment, &who);
    let shown = with_ran(&app, &who, &id, under.as_ref(), shown).await;
    Ok(Json(json!({ "environment": shown, "changed": changed })))
}

/// Loads an environment from a branch: its deploy behaviour applied for
/// the project under it, as whoever pressed Run, handed the branch.
async fn run(
    State(app): State<App>,
    Auth(who): Auth,
    Route((id, name)): Route<(String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    // What applying takes, before anything is read: of the builder, by its name once it is read (decision 0033);
    // the apply asks the rest.
    who.require_applying()?;
    who.require("projects:read")?;
    app.studio.projects.get(&id).await?;
    let environment = crate::environs::seen(&app, &who, &id, &name).await?;
    let Some(behaviour) = environment.deploy.clone() else {
        return Err(Error::invalid(format!(
            "`{name}` has no builder chosen, so there is nothing to run: `{} project environment {id} {name} \
             builder <name>` chooses one, and `builder new` makes one",
            brand::CLI
        ))
        .into());
    };
    who.require_apply(&behaviour)?;
    let branch = required(&body, "branch")?.to_string();
    let dir = repository(&app, &id)?;
    let branches = places::fetched::listed(&dir).await?;
    let chosen = branches.iter().find(|one| one.name == branch).ok_or_else(|| {
        Error::not_found(format!(
            "`{id}` has no branch `{branch}`. `{} project branches {id}` lists those it has, and `--fetch` asks \
             its remotes what they have now",
            brand::CLI
        ))
    })?;
    // The branch is handed as `branch`, which the behaviour has to say it
    // takes: one that does not would be refused by the apply in words that
    // say nothing of why it was handed one.
    let declared: Vec<String> = app
        .engine
        .behaviour_params_in(&behaviour, Some(&id))
        .ok_or_else(|| {
            Error::not_found(format!(
                "there is no blueprint `{behaviour}` for `{id}` any more, which `{name}` says it is loaded by: \
                 load it again, or choose another (`{} project environment {id} {name} builder <name>`)",
                brand::CLI
            ))
        })?
        .into_iter()
        .map(|param| param.name)
        .collect();
    if !declared.iter().any(|param| param == "branch") {
        return Err(Error::invalid(format!(
            "`{behaviour}` does not take a setting `branch`, which running an environment hands it: say \
             `{{ name: \"branch\", kind: \"text\" }}` among what its meta `takes`"
        ))
        .into());
    }
    let mut params = Fields::new();
    params.insert("branch".to_string(), json!(chosen.name));
    if declared.iter().any(|param| param == "commit") {
        params.insert("commit".to_string(), json!(chosen.commit));
    }
    let key = key_of(&name);
    let request = Apply {
        params,
        key: Some(key.clone()),
        project: Some(id.clone()),
        force: true,
        environment: Some(name.clone()),
        // What the environment says goes on, whoever presses Run.
        source: app.engine.source_written(&behaviour, Some(&id)).await,
        ..Apply::new(behaviour.clone(), who.clone())
    };
    let applied = app.engine.apply(request).await?;
    let ran = Ran {
        branch: chosen.name.clone(),
        commit: chosen.commit.clone(),
        behaviour,
        at: app.journal.now_ms(),
        by: who.actor(),
        by_name: who.name.clone(),
        instance: applied.instance.clone(),
        run: applied.run.clone(),
        ended: None,
        down: None,
    };
    let environment = app.engine.environment_ran(&id, &name, ran, Source::actor(who.actor())).await?;
    let under = under(&app, &who, &id).await;
    let shown = crate::environs::shown(&app, &id, &environment, &who);
    let shown = with_ran(&app, &who, &id, under.as_ref(), shown).await;
    // Which instance that is, as everything that names one says it.
    let mut applied = json!(applied);
    (applied["blueprint"], applied["key"]) = (json!(environment.deploy), json!(key));
    Ok(Json(json!({ "applied": applied, "environment": shown })))
}

/// An environment as it is shown to `who`, with how what it was last
/// loaded with went, read from the run as it is handed to them
/// (`handed::run`): `status`, when it ended, and why it failed where they
/// may be told. A run that is no longer there says nothing of it. Beside
/// it `last`, what it last ran in words (`environments::last`), and `runs`,
/// the runs that acted under it, from what was read of the project for
/// them ([`under`]).
///
/// What the environment keeps of its last run is written once the apply
/// has answered, and a daemon stopped between the two leaves it naming the
/// run before. So the run of its deploy that is there (the newest of its
/// key's instance) stands over what is kept where it is newer
/// (`Engine::deploy_newer`): what is shown is never older than what ran.
pub async fn with_ran(
    app: &App,
    who: &kernel::Principal,
    project: &str,
    under: Option<&last::Read>,
    mut shown: Value,
) -> Value {
    if let Some(newer) = app.engine.deploy_newer(project, &shown).await {
        shown["ran"] = newer;
    }
    if let Some(run) = shown["ran"]["run"].as_str().map(str::to_string)
        && let Ok(read) = app.engine.run(&run).await.map(|read| crate::handed::run(app, who, read))
    {
        let read = read.await;
        shown["ran"]["status"] = read["status"].clone();
        shown["ran"]["finished"] = read["finished"].clone();
        shown["ran"]["error"] = read["error"].clone();
    }
    let ran: Option<Ran> = serde_json::from_value(shown["ran"].clone()).ok();
    let loaded = ran.as_ref().map(|ran| (ran, shown["ran"]["status"].as_str()));
    let name = shown["name"].as_str().unwrap_or_default().to_string();
    let name = name.as_str();
    let said = last::last(project, name, shown["deploy"].as_str(), loaded, under);
    shown["last"] = json!(said);
    // The runs that acted under it, the newest first, each with its own
    // page: only to whoever may be told what runs, as `under` is read.
    if let Some(read) = under {
        shown["runs"] = json!(last::runs(name, read));
    }
    shown
}

/// What is read of `project` once to say what each of its environments
/// last ran (`Engine::environments_read`): only for whoever may be told
/// what runs (`blueprints:read`, as listing it takes); nothing for anybody else.
pub async fn under(app: &App, who: &kernel::Principal, project: &str) -> Option<last::Read> {
    if !who.can("blueprints:read") {
        return None;
    }
    app.engine.environments_read(project).await
}
