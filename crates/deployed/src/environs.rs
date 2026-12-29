//! A project's environments and their variables, read and changed.
//!
//! What an environment is, is `environments::project`, and the runner
//! keeps it with what is said of each change (`runner::environs`).
//! What is here is who may: reading one takes reading the project, and an
//! agent is shown the variables marked for agents and nothing else of the
//! rest; changing one takes writing the project and, since a variable
//! reaches a command and the name of a secret that whoever applied runs
//! with, `shell` and `secrets:use` too (as a cell of `segments` that
//! hands on what its writer says does).
//!
//! An environment's secrets are set, replaced, taken away and marked for
//! agents by whoever holds `environments:secrets`, which the factory's
//! owner holds without being given it, and nobody is ever shown one. Their
//! names are shown beside the variables to whoever may use secrets
//! (`secrets:use`), each saying whether a value is kept for it (a copy of
//! the factory carries none). A value is written before it is listed and
//! taken away after it is not, so that a stop between the two leaves a
//! file nothing reads.
//!
//! The factory's own list of profiles (copies of the factory) is
//! `/api/profiles`, which `/api/environments` still answers as it did
//! before 0.1.0.

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use environments::asked::{
    SECRETS, built_as, flags_own, handed_as, marked, may_change, missing, removing, rules_said,
};
use environments::members::Looking;
use kernel::body::required;
use kernel::{Error, Fields, Principal, PrincipalKind, Source};
use runner::environs::Environment;
use serde_json::{Value, json};

use crate::ApiResult;
use crate::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/projects/{id}/environments", get(listed).post(make))
        .route("/projects/{id}/environments/{environment}", get(one).delete(remove))
        .route("/projects/{id}/environments/{environment}/remove", get(would_remove))
        .route("/projects/{id}/environments/{environment}/vars/{var}", axum::routing::put(set).delete(unset))
        .route("/projects/{id}/environments/{environment}/secrets", get(secrets_named))
        .route(
            "/projects/{id}/environments/{environment}/secrets/{name}",
            axum::routing::put(set_secret).delete(remove_secret),
        )
        .route(
            "/projects/{id}/environments/{environment}/secrets/{name}/agents",
            axum::routing::put(mark_secret),
        )
        .route(
            "/projects/{id}/environments/{environment}/secrets/{name}/builder",
            axum::routing::put(mark_builder),
        )
        .route("/projects/{id}/environments/{environment}/rules", axum::routing::put(say_rules))
        .route("/projects/{id}/environments/members", axum::routing::put(say_page))
        .route("/projects/{id}/environments/{environment}/members", axum::routing::put(say_members))
}

/// Whether what is shown is for an agent, which sees its marked variables alone.
fn for_an_agent(who: &Principal) -> bool {
    who.kind == PrincipalKind::Agent
}

/// The project, refused as one that is not there where it is not.
async fn project(app: &App, id: &str) -> kernel::Result<()> {
    app.studio.projects.get(id).await.map(|_| ())
}

/// `project`'s environment `name` as `who` may see it: refused with a
/// sentence where the project's environments are kept from them, and as
/// one that is not there where it is (`environments::members`).
pub(crate) async fn seen(
    app: &App,
    who: &Principal,
    project: &str,
    name: &str,
) -> kernel::Result<Environment> {
    let page = page_seen(app, who, project).await?;
    let environment =
        app.engine.environment_of(project, name).await?.ok_or_else(|| missing(project, name))?;
    match Looking::of(who, project).sees(&page, &environment) {
        true => Ok(environment),
        false => Err(missing(project, name)),
    }
}

/// Who `project`'s environments are kept to, refused where `who` is not let in.
pub(crate) async fn page_seen(app: &App, who: &Principal, project: &str) -> kernel::Result<Vec<String>> {
    let page = app.engine.environments_page(project).await?;
    match Looking::of(who, project).sees_page(&page) {
        true => Ok(page),
        false => Err(environments::members::page_kept_from(project)),
    }
}

/// An environment as `who` is shown it: each of its secrets they may see
/// said with whether a value is kept for it.
pub(crate) fn shown(app: &App, project: &str, environment: &Environment, who: &Principal) -> Value {
    // Whoever may name secrets is shown what an environment lists, and an
    // agent the ones it is to be handed, since it is told those by name.
    let agent = for_an_agent(who);
    let mut shown = environment.shown(agent, agent || who.can("secrets:use"));
    let kept = app.hosting.secrets().ok();
    if let Some(secrets) = shown.get_mut("secrets").and_then(Value::as_object_mut) {
        for (name, secret) in secrets.iter_mut() {
            let has = kept.as_ref().is_some_and(|kept| kept.has_of(project, &environment.name, name));
            secret["kept"] = json!(has);
        }
    }
    shown
}

async fn listed(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    project(&app, &id).await?;
    let page = page_seen(&app, &who, &id).await?;
    let looking = Looking::of(&who, &id);
    let environments = app.engine.environments_of(&id).await?;
    let under = crate::deploys::under(&app, &who, &id).await;
    let mut shown = Vec::new();
    for environment in environments.iter().filter(|one| looking.sees(&page, one)) {
        let one = self::shown(&app, &id, environment, &who);
        shown.push(crate::deploys::with_ran(&app, &who, &id, under.as_ref(), one).await);
    }
    let manages = looking.manages;
    Ok(Json(json!({ "project": id, "environments": shown, "members": page, "manages": manages })))
}

async fn one(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, name)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    project(&app, &id).await?;
    let environment = seen(&app, &who, &id, &name).await?;
    let under = crate::deploys::under(&app, &who, &id).await;
    let shown = shown(&app, &id, &environment, &who);
    Ok(Json(crate::deploys::with_ran(&app, &who, &id, under.as_ref(), shown).await))
}

async fn make(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    may_change(&who)?;
    project(&app, &id).await?;
    page_seen(&app, &who, &id).await?;
    let name = body.get("name").and_then(Value::as_str).ok_or_else(|| {
        Error::invalid("`name` is needed: what the environment is called, such as `staging`")
    })?;
    let made = app.engine.make_environment(&id, name, &who, Source::actor(who.actor())).await?;
    Ok(Json(shown(&app, &id, &made, &who)))
}

/// Sets a variable: `value`, and `agents` where it says whether an agent
/// is handed it. With no `value` the variable is only marked, and has to
/// be set already.
async fn set(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, name, var)): Path<(String, String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    may_change(&who)?;
    project(&app, &id).await?;
    seen(&app, &who, &id, &name).await?;
    flags_own(&var)?;
    let agents = marked(&body)?;
    let value = body.get("value").cloned();
    let change = |environment: &mut Environment| match (value, agents) {
        (Some(value), agents) => {
            let mut vars = Fields::new();
            vars.insert(var.clone(), value);
            environment.set(&vars, agents)
        }
        (None, Some(agents)) => environment.mark(std::slice::from_ref(&var), agents),
        (None, None) => Err(Error::invalid("`value` is needed, or `agents` to only mark the variable")),
    };
    let source = Source::actor(who.actor());
    let (environment, changed) = app.engine.change_environment(&id, &name, change, &who, source).await?;
    Ok(Json(json!({ "environment": shown(&app, &id, &environment, &who), "changed": changed })))
}

async fn unset(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, name, var)): Path<(String, String, String)>,
) -> ApiResult<Json<Value>> {
    may_change(&who)?;
    project(&app, &id).await?;
    seen(&app, &who, &id, &name).await?;
    flags_own(&var)?;
    let change = |environment: &mut Environment| environment.unset(std::slice::from_ref(&var));
    let source = Source::actor(who.actor());
    let (environment, changed) = app.engine.change_environment(&id, &name, change, &who, source).await?;
    Ok(Json(json!({ "environment": shown(&app, &id, &environment, &who), "changed": changed })))
}

/// What taking an environment away would do, before it is done.
async fn would_remove(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, name)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    may_change(&who)?;
    project(&app, &id).await?;
    let environment = seen(&app, &who, &id, &name).await?;
    let vars: Vec<&String> = environment.vars.keys().collect();
    let secrets: Vec<&String> = environment.secrets.keys().collect();
    let mut running: Vec<String> =
        alive_under(&app, &id, &name).await?.iter().map(|key| format!("`{key}`")).collect();
    running.extend(agents_under(&app, &id, &name).await?.iter().map(|agent| format!("the agent `{agent}`")));
    let said = match runner::environs::in_use(&id, &name, &running) {
        Some(refused) => refused.message,
        None => removing(&name, vars.len(), secrets.len()),
    };
    Ok(Json(
        json!({ "environment": name, "vars": vars, "secrets": secrets, "running": running, "said": said }),
    ))
}

async fn remove(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, name)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    may_change(&who)?;
    project(&app, &id).await?;
    // Its secrets go with it, so whoever takes away one that lists any
    // holds what taking a secret away takes.
    let listed = seen(&app, &who, &id, &name).await?;
    if !listed.secrets.is_empty() {
        who.require(SECRETS)?;
    }
    let agents = agents_under(&app, &id, &name);
    let was = app.engine.remove_environment((&id, &name), agents, &who, Source::actor(who.actor())).await?;
    if let Ok(kept) = app.hosting.secrets() {
        kept.forget_environment(&id, &name)?;
    }
    Ok(Json(json!({ "removed": name, "said": removing(&name, was.vars.len(), was.secrets.len()) })))
}

/// Each of an environment's secrets with where it is named: by what is
/// running under the environment whose text names it, and by a service
/// started with it, so that what would fail is seen before one is taken
/// away. Its owner's to ask, as where the factory's are named is
/// (`environments:secrets`), and never with a value; and by an agent that
/// works under it, which is handed one marked for agents and one its own
/// slot names.
async fn secrets_named(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, name)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    who.require(SECRETS)?;
    project(&app, &id).await?;
    let environment = seen(&app, &who, &id, &name).await?;
    let live = runner::ProcessFilter {
        live_only: true,
        project: Some(id.clone()),
        limit: 100_000,
        ..runner::ProcessFilter::default()
    };
    let under: Vec<runner::ProcessInfo> =
        app.engine.processes(live).await?.into_iter().filter(|process| process.environment == name).collect();
    let kept = app.hosting.secrets().ok();
    // The agents that work under it: each is handed what is marked for
    // agents, and what its own slot names that the environment lists.
    let slots: Vec<agents::Slot> = app
        .agents
        .slots()
        .await?
        .into_iter()
        .filter(|slot| slot.project.as_deref() == Some(id.as_str()) && slot.environment == name)
        .collect();
    let listed: Vec<Value> = environment
        .secrets
        .iter()
        .map(|(secret, listed)| {
            let processes: Vec<Value> = under
                .iter()
                .filter(|process| {
                    let said = crate::secrets::said_by(&app, &process.source);
                    hosting::secrets::names_in(&said, &process.params).contains(secret)
                })
                .map(|process| json!({ "id": process.id, "blueprint": process.behaviour, "key": process.key }))
                .collect();
            let sought = runner::environs::sought(&id, &name, secret);
            let services: Vec<Value> = app
                .hosting
                .services_handed(&sought)
                .into_iter()
                .map(|(service, variable)| json!({ "name": service.name, "instance": service.instance, "variable": variable }))
                .collect();
            let handed: Vec<Value> = slots
                .iter()
                .filter_map(|slot| {
                    let own = slot.secrets.iter().find(|(_, named)| *named == secret).map(|(variable, _)| variable);
                    own.or(listed.agents.as_ref()).map(|variable| json!({ "name": slot.name, "variable": variable }))
                })
                .collect();
            json!({
                "name": secret,
                "set": listed.set,
                "by_name": listed.by_name,
                "agents": listed.agents,
                "builder": listed.builder,
                "kept": kept.as_ref().is_some_and(|kept| kept.has_of(&id, &name, secret)),
                "named": { "instances": processes, "services": services, "agents": handed },
            })
        })
        .collect();
    Ok(Json(json!({ "project": id, "environment": name, "secrets": listed })))
}

/// The agents of `project` that work under its environment `name`, by name.
async fn agents_under(app: &App, project: &str, name: &str) -> kernel::Result<Vec<String>> {
    let slots = app.agents.slots().await?.into_iter();
    let under = slots.filter(|slot| slot.project.as_deref() == Some(project) && slot.environment == name);
    Ok(under.map(|slot| slot.name).collect())
}

/// The instances of `project` alive under its environment `name`, by key.
async fn alive_under(app: &App, project: &str, name: &str) -> kernel::Result<Vec<String>> {
    let live = runner::ProcessFilter {
        live_only: true,
        project: Some(project.to_string()),
        limit: 100_000,
        ..runner::ProcessFilter::default()
    };
    let processes = app.engine.processes(live).await?;
    Ok(processes
        .into_iter()
        .filter(|process| process.environment == name)
        .map(|process| process.key)
        .collect())
}

/// Sets an environment's secret to `value`, in place of whatever it was,
/// and hands it to agents as `agents` where that is said.
async fn set_secret(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, environment, name)): Path<(String, String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    // Before anything is read of what was sent: who may send it.
    who.require(SECRETS)?;
    project(&app, &id).await?;
    seen(&app, &who, &id, &environment).await?;
    if let Some(why) = runner::environs::secret_refused(&name) {
        return Err(Error::invalid(why).into());
    }
    let value = required(&body, "value")?;
    let agents = handed_as(&body)?;
    let builder = built_as(&body)?;
    // The value first: a stop before it is listed leaves a file nothing reads.
    app.hosting.secrets()?.set_of(&id, &environment, &name, value)?;
    let at = app.journal.now_ms();
    let change = |listed: &mut Environment| {
        let mut changed = listed.keep_secret(&name, &who, at)?;
        if let Some(agents) = &agents {
            changed.secrets_marked = listed.mark_secret(&name, agents.as_deref())?.secrets_marked;
        }
        if let Some(builder) = &builder {
            changed.secrets_marked.extend(listed.mark_builder(&name, builder.as_deref())?.secrets_marked);
            changed.secrets_marked.dedup();
        }
        Ok(changed)
    };
    let source = Source::actor(who.actor());
    let (listed, changed) = app.engine.change_environment(&id, &environment, change, &who, source).await?;
    Ok(Json(json!({ "environment": shown(&app, &id, &listed, &who), "changed": changed })))
}

/// Takes an environment's secret away: off its list first, then its value.
async fn remove_secret(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, environment, name)): Path<(String, String, String)>,
) -> ApiResult<Json<Value>> {
    who.require(SECRETS)?;
    project(&app, &id).await?;
    let change = |listed: &mut Environment| listed.drop_secret(&name);
    let source = Source::actor(who.actor());
    let (listed, changed) = app.engine.change_environment(&id, &environment, change, &who, source).await?;
    app.hosting.secrets()?.remove_of(&id, &environment, &name)?;
    Ok(Json(json!({ "environment": shown(&app, &id, &listed, &who), "changed": changed })))
}

/// Says what an agent is handed an environment's secret as: `agents`, a
/// variable, or nothing for not at all.
async fn mark_secret(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, environment, name)): Path<(String, String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    who.require(SECRETS)?;
    project(&app, &id).await?;
    let agents = handed_as(&body)?.unwrap_or(None);
    let change = |listed: &mut Environment| listed.mark_secret(&name, agents.as_deref());
    let source = Source::actor(who.actor());
    let (listed, changed) = app.engine.change_environment(&id, &environment, change, &who, source).await?;
    Ok(Json(json!({ "environment": shown(&app, &id, &listed, &who), "changed": changed })))
}

/// Says what the environment's builder hands its secret to what it runs as
/// (card 1183): `builder`, a variable, or nothing for not at all.
async fn mark_builder(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, environment, name)): Path<(String, String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    who.require(SECRETS)?;
    project(&app, &id).await?;
    let builder = built_as(&body)?.unwrap_or(None);
    let change = |listed: &mut Environment| listed.mark_builder(&name, builder.as_deref());
    let source = Source::actor(who.actor());
    let (listed, changed) = app.engine.change_environment(&id, &environment, change, &who, source).await?;
    Ok(Json(json!({ "environment": shown(&app, &id, &listed, &who), "changed": changed })))
}

/// Says what an environment holds to (`environments::rules`): who
/// approves what goes under it (`approve`, each a person by their id, name
/// or email, or `user:<id>`; an empty list for nobody), and which branches
/// may be run under it (`branches`, each a branch's name or a beginning of
/// names ended by `*`; an empty list for any). Either or both; what is not
/// said is left as it is. For whoever may change its secrets, since what
/// it holds to is what stands between a run and what it holds.
async fn say_rules(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, environment)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    who.require(SECRETS)?;
    project(&app, &id).await?;
    let (said, branches) = rules_said(&body)?;
    let accounts = app.studio.identity.accounts().await?;
    let mut approve = Vec::new();
    for word in said.iter().flatten() {
        let bare = word.trim_start_matches("user:").trim_start_matches('@');
        let found = accounts.iter().find(|account| {
            account.id == bare
                || account.name.eq_ignore_ascii_case(bare)
                || account.email.eq_ignore_ascii_case(bare)
        });
        match found {
            Some(account) => approve.push(format!("user:{}", account.id)),
            None => {
                return Err(Error::not_found(format!(
                    "nobody here is `{word}`: who approves is a person with an account, by their id, name or email"
                ))
                .into());
            }
        }
    }
    let change = |listed: &mut Environment| {
        let mut changed = match said.is_some() {
            true => listed.say_approve(&approve)?,
            false => Default::default(),
        };
        if let Some(branches) = &branches {
            changed.rules |= listed.say_branches(branches)?.rules;
        }
        Ok(changed)
    };
    let source = Source::actor(who.actor());
    let (listed, changed) = app.engine.change_environment(&id, &environment, change, &who, source).await?;
    let under = crate::deploys::under(&app, &who, &id).await;
    let shown =
        crate::deploys::with_ran(&app, &who, &id, under.as_ref(), shown(&app, &id, &listed, &who)).await;
    Ok(Json(json!({ "environment": shown, "changed": changed })))
}

/// The people here and the agents `who` is shown, as a member is named
/// among them ([`named`]).
async fn known(app: &App, who: &Principal) -> kernel::Result<(Vec<(String, String, String)>, Vec<String>)> {
    let accounts = app.studio.identity.accounts().await?;
    let people = accounts.into_iter().map(|one| (one.id, one.name, one.email)).collect();
    let agents = app.agents.slots_for(who).await?.into_iter().map(|slot| slot.name).collect();
    Ok((people, agents))
}

/// Who `word` names among those `known`. One of `now`, written whole as the
/// list shows it, is itself whoever it is: a list sent back as it was read,
/// or somebody taken off it, is never refused for an agent whoever sends it
/// is not shown.
fn named(
    word: &str,
    (people, agents): &(Vec<(String, String, String)>, Vec<String>),
    now: &[String],
) -> kernel::Result<String> {
    match now.iter().find(|one| *one == word) {
        Some(there) => Ok(there.clone()),
        None => environments::members::named(word, people, agents),
    }
}

/// Says who the project's environments as a whole are kept to: `members`
/// (everybody, an empty list for open to whoever may read the project), or
/// `add` and `remove`; each a person by their name, email or id, or an
/// agent by its name. For whoever manages them (`environments:secrets`).
async fn say_page(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    who.require(SECRETS)?;
    project(&app, &id).await?;
    let known = known(&app, &who).await?;
    let change = |now: &[String]| environments::members::said(&body, now, |word| named(word, &known, now));
    let members = app.engine.say_environments_page(&id, change, &who, Source::actor(who.actor())).await?;
    Ok(Json(json!({ "project": id, "members": members })))
}

/// Says who one environment is kept to, as [`say_page`] says the page's.
async fn say_members(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, name)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    who.require(SECRETS)?;
    project(&app, &id).await?;
    let known = known(&app, &who).await?;
    let change = |listed: &mut Environment| {
        let was = &listed.members;
        let now = environments::members::said(&body, was, |word| named(word, &known, was))?;
        listed.say_members(&now)
    };
    let (listed, changed) =
        app.engine.change_environment(&id, &name, change, &who, Source::actor(who.actor())).await?;
    Ok(Json(json!({ "environment": shown(&app, &id, &listed, &who), "changed": changed })))
}
