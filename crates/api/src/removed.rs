//! A project removed whole (card 1463): what it runs stopped, its agents taken away, its channels archived and the
//! project put in the Trash, restorable as one. Forgetting it (`DELETE /api/projects/{id}`) leaves all of that
//! running; removing it takes it all away, after saying what goes (`GET /api/projects/{id}/remove`). Its folder
//! stays on the disk either way.
//!
//! Held to a scope of its own, `projects:remove`, which the owner holds and may give: whoever holds it does each
//! part as the factory would for them (stopping what runs, taking agents away, archiving channels, putting the
//! project in the Trash), holding for that and no more what each takes ([`HOLDS`]), and credited for all of it.
//!
//! What was stopped and archived is kept with the project's entry in the Trash (`removed`), so that giving it back
//! gives the channels back and applies again what had been applied for it, as whoever gives it back
//! ([`given_back`]): its fleet starts again and brings its agents up as its team says.

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use kernel::{Error, Principal, Result};
use runner::{Apply, ProcessFilter, ProcessInfo};
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

/// What removing a project takes.
pub const SCOPE: &str = kernel::principal::PROJECTS_REMOVE;

/// What whoever removes a project holds while they do, beside what they hold: what each part takes.
const HOLDS: &[&str] =
    &["projects:write", "blueprints:run", "agents:write", "channels:write", "channels:read"];

pub fn routes() -> Router<App> {
    Router::new().route("/projects/{id}/remove", get(going).post(remove))
}

/// What removing `id` would take away, said before anything goes.
async fn going(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let held = holding(&who, &id).await?;
    Ok(Json(goes(&app, &id, &held).await?))
}

/// Removes `id`: stops what runs for it, takes its agents away, archives its channels and puts it in the Trash.
async fn remove(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let held = holding(&who, &id).await?;
    app.studio.projects.get(&id).await?;
    let going = goes(&app, &id, &held).await?;
    // What was applied for it, as it was applied, to be applied again as it is given back: but what the factory
    // runs for every project (its conductor, what keeps its runs), which come back as it is made again.
    let again: Vec<Value> = roots(&app, &id).await?.iter().filter(|one| !theirs(one)).map(applied).collect();
    // What runs for it first, and its agents, so that nothing it runs posts in a channel being archived.
    let gone = app.agents.forget_project(&id, &app.engine, &held).await?;
    let mut archived = Vec::new();
    let mut left: Vec<Value> =
        gone.left.iter().map(|(name, why)| json!({ "agent": name, "why": why })).collect();
    for channel in going["channels"].as_array().into_iter().flatten() {
        let Some(channel) = channel["id"].as_str() else { continue };
        match app.agents.archive_channel(channel, &held).await {
            Ok(done) => archived.push(json!(done.id)),
            Err(why) => left.push(json!({ "channel": channel, "why": why.message })),
        }
    }
    let kept = json!({ "applied": again, "channels": archived, "agents": gone.removed });
    let trash = app.studio.projects.forget_keeping(&id, &held, Some(kept)).await?;
    // What the factory runs for it goes as it is forgotten, as it does when it is forgotten (card 1378).
    conducting::actions::let_go(&app.engine, &app.conducting, &id).await?;
    if trash.is_none() {
        crate::trash::of(&app).project_gone(&id).await?;
    }
    let mut answer = crate::trash::moved(&app, trash).await;
    answer["removed"] = json!({
        "stopped": gone.stopped, "agents": gone.removed, "channels": archived, "left": left,
        "tables": going["tables"], "cards": going["cards"],
    });
    Ok(Json(answer))
}

/// `who`, refused unless they hold [`SCOPE`] and open `project`, holding beside what they hold what each part of
/// removing it takes.
async fn holding(who: &Principal, project: &str) -> Result<Principal> {
    who.require(SCOPE)?;
    if !who.opens(project) {
        return Err(Error::denied(format!("{} does not open `{project}`", who.name)));
    }
    let mut held = who.clone();
    held.scopes.extend(HOLDS.iter().map(|scope| scope.to_string()));
    held.scopes.sort();
    held.scopes.dedup();
    Ok(held)
}

/// What removing `project` takes away: what runs for it, its agents, its channels, its tables and its board.
async fn goes(app: &App, project: &str, held: &Principal) -> Result<Value> {
    let found = app.studio.projects.get(project).await?;
    // What the factory runs for every project (its conductor, what keeps its runs) is not said: it goes and comes
    // back with the project by itself.
    let running: Vec<Value> = roots(app, project)
        .await?
        .iter()
        .filter(|one| !theirs(one))
        .map(|one| json!({ "id": one.id, "blueprint": one.behaviour, "key": one.key }))
        .collect();
    let slots = app.agents.slots().await?;
    let agents: Vec<String> = slots
        .into_iter()
        .filter(|slot| slot.project.as_deref() == Some(project))
        .map(|slot| slot.name)
        .collect();
    let channels: Vec<Value> = app
        .studio
        .channels
        .readable(held)
        .await?
        .into_iter()
        .filter(|channel| channel.project.as_deref() == Some(project) && channel.archived.is_none())
        .map(|channel| json!({ "id": channel.id, "name": channel.name }))
        .collect();
    let tables: Vec<String> =
        app.studio.collections.list(Some(project)).await?.into_iter().map(|table| table.name).collect();
    let cards = match tables.iter().any(|table| table == studio::board::BOARD) {
        true => app.studio.board.list(project).await.map(|cards| cards.len()).unwrap_or(0),
        false => 0,
    };
    Ok(json!({
        "project": found.id, "name": found.name, "path": found.path,
        "running": running, "agents": agents, "channels": channels, "tables": tables, "cards": cards,
    }))
}

/// What runs for `project` at the top of its tree: stopping one stops what it started.
async fn roots(app: &App, project: &str) -> Result<Vec<ProcessInfo>> {
    let filter = ProcessFilter {
        live_only: true,
        roots_only: true,
        project: Some(project.to_string()),
        limit: 500,
        ..ProcessFilter::default()
    };
    app.engine.processes(filter).await
}

/// Whether the factory runs `one` for every project, so that it comes back by itself as the project does.
fn theirs(one: &ProcessInfo) -> bool {
    [behaviours::conducts::KEY, conducting::kept::KEY].contains(&one.key.as_str())
}

/// What applies `one` again, as it is kept with the project in the Trash.
fn applied(one: &ProcessInfo) -> Value {
    json!({ "blueprint": one.behaviour, "key": one.key, "params": one.params, "environment": one.environment })
}

/// Whether removing a project took more with it than its own row (`kept` is what it kept of that): channels of its
/// own, or blueprints applied for it. What a channel gives back is the project alone, so such a one is refused
/// there before anything is written (card 1636), and given back whole by `mw trash restore`.
pub(crate) fn took_more(kept: &Value) -> bool {
    let some = |key: &str| kept[key].as_array().is_some_and(|all| !all.is_empty());
    some("channels") || some("applied")
}

/// Gives back what removing a project took with it, once its row is back (`trash::restore`): its channels, given
/// back from their archive, and what had been applied for it, applied again as `who`. What cannot be is said, and
/// is no reason for the project not to be back.
pub(crate) async fn given_back(app: &App, project: &str, kept: &Value, who: &Principal) -> Vec<String> {
    let mut said = Vec::new();
    for channel in kept["channels"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        let back = async {
            let reader = app.studio.channels.may_write(channel, who).await?;
            app.studio.channels.unarchive(&reader, channel, who).await
        };
        if let Err(why) = back.await {
            if let Ok(Some(name)) = app.studio.projects.open_channel_in_trash(channel, who).await {
                said.push(format!("its channel {name} is in the Trash, and comes back from there."));
            } else {
                said.push(format!("its channel `{channel}` is still archived: {}", why.message));
            }
        }
    }
    for one in kept["applied"].as_array().into_iter().flatten() {
        let blueprint = one["blueprint"].as_str().unwrap_or_default().to_string();
        let apply = Apply {
            supervisor: None,
            behaviour: blueprint.clone(),
            // What ran there comes back at its version, whoever gives the project back.
            source: app.engine.source_written(&blueprint, Some(project)).await,
            params: one["params"].as_object().cloned().unwrap_or_default(),
            key: one["key"].as_str().map(str::to_string),
            parent: None,
            target: None,
            project: Some(project.to_string()),
            principal: who.clone(),
            force: true,
            labels: Default::default(),
            environment: Some(one["environment"].as_str().unwrap_or_default().to_string()),
        };
        if let Err(why) = app.engine.apply(apply).await {
            said.push(format!("`{blueprint}` was not applied again: {}", why.message));
        }
    }
    said
}
