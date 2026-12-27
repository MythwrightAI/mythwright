//! Agents and packages: every agent as whoever asks may see it, one added, changed, stopped, taken away, tried and
//! its turns; the models a provider's program offers; and the packages installed, added, updated and taken away.
//! Out of `collab`, which keeps the board and records.

use agents::SlotSpec;
use axum::extract::{Path, Query, State};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use kernel::Error;
use serde::Deserialize;
use serde_json::{Value, json};

use super::collab::strings;
use super::{required, text};
use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/agents", get(agents).post(agent_add))
        .route("/agents/{name}", delete(agent_stop).patch(agent_give))
        .route("/agents/{name}/remove", get(agent_removal).post(agent_remove))
        .route("/agents/{name}/turns", get(agent_turns))
        .route("/agents/{name}/try", post(agent_try))
        .route("/providers/{name}/models", get(provider_models).post(provider_models_again))
        .route(
            "/packages",
            get(extensions)
                .post(extension_add)
                .layer(axum::extract::DefaultBodyLimit::max(super::packaged::MOST_BODY)),
        )
        .route("/packages/{name}", delete(extension_remove))
        .route("/packages/{name}/settings", post(super::packaged::change))
        .route("/packages/{name}/update", post(extension_update))
        .route("/packages/update", post(extensions_update))
}

/// An agent as a request to add or change one says it: what it leaves unsaid is as it was, or as a new one's is.
pub(super) fn slot_asked(body: &Value) -> Result<SlotSpec, kernel::Error> {
    Ok(SlotSpec {
        name: required(body, "name")?.to_string(),
        adapter: text(body, "adapter").map(str::to_string),
        model: text(body, "model").map(str::to_string),
        project: text(body, "project").map(str::to_string),
        channel: text(body, "channel").map(str::to_string),
        instructions: text(body, "instructions").map(str::to_string),
        scopes: strings(body, "scopes"),
        permission_mode: text(body, "permission_mode").map(str::to_string),
        signins: strings(body, "signins"),
        role: body.get("role").and_then(Value::as_str).map(str::to_string),
        rank: body.get("rank").and_then(Value::as_i64),
        wall: agents::walled::said(body.get("wall"))?,
        reads: strings(body, "reads"),
        changes: strings(body, "changes"),
        git: text(body, "git").map(str::to_string),
        secrets: strings(body, "secrets"),
        outlives: agents::running::said(body.get("outlives"))?,
        web: agents::running::said_of_the_web(body.get("web"))?,
        steps: agents::running::said_of_steps(body.get("steps"))?,
        commands: strings(body, "commands"),
        on_stop: text(body, "on_stop").map(str::to_string),
        order: text(body, "order").map(str::to_string),
        environment: text(body, "environment").map(str::to_string),
        works: text(body, "works").map(str::to_string),
    })
}

async fn agents(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("agents:read")?;
    // Each with what its model is called, as far as is known without asking.
    let mut slots: Vec<Value> = Vec::new();
    // Every instance alive, read once for both of what is read from it (card 1319: it was read twice).
    let live = agents::removed::alive(&app.engine).await?;
    // What is running that brings each up and counts it, where something
    // does: its project is that one's, and it is not moved from here.
    let brought = agents::Agents::bringing_of(&live);
    // What each activates beyond the hard rules, as its slot says and as runs now (decision 0026, card 1204).
    let activating = agents::Agents::activating_of(&live);
    // Of the projects whoever asks opens: one of no project is the factory's (decision 0012, D8).
    let shown: Vec<agents::Slot> =
        app.agents.slots().await?.into_iter().filter(|slot| slot.shown_to(&who)).collect();
    // What each is at and what waits for it, for a page that opened after it began: each file that keeps turns asked
    // once for all of them, not once for each (card 1319).
    let mut hands = app.agents.at_hand_of_each(&shown.iter().collect::<Vec<_>>(), &who).await?;
    for slot in shown {
        let mut described = json!(slot);
        described["needs_model"] =
            json!(slot.model.as_deref().is_none_or(|id| matches!(id.trim(), "" | "default")));
        described["model_name"] = json!(app.agents.model_name(&slot));
        // The id its program last said it used, so that a message that names it is said by the name above.
        described["model_reported"] = json!(app.agents.model_reported(&slot.name));
        // What its program sees of this device, as walls are held while the daemon runs.
        described["sees"] = json!(app.agents.sees(&slot));
        match brought.get(&slot.name) {
            Some(agents::Brought::By(by)) => described["held_by"] = json!(by.key),
            // One added by hand, with the text of its own it was applied as.
            Some(agents::Brought::Own(own)) => {
                described["instance"] = json!(own.id);
                // The template it was made from, for reading only (`Made from`).
                described["template"] = own.params.get("template").cloned().unwrap_or(Value::Null);
            }
            _ => {}
        }
        if let Some(activates) = activating.get(&slot.name) {
            described["activates"] = activates.clone();
        }
        // Of one this factory does not start: whether it has joined, and
        // whether an invitation waits for it.
        if slot.external() {
            described["external"] = json!(app.agents.standing(&slot).await?);
        }
        let hand = hands.remove(&slot.name).unwrap_or_default();
        if let Some(at) = hand.working {
            described["working"] = json!(at);
        }
        if !hand.waiting.is_empty() {
            described["waiting"] = json!(hand.waiting);
        }
        slots.push(described);
    }
    Ok(Json(json!({
        "agents": slots,
        "adapters": app.agents.adapters(),
        "default_adapter": app.agents.default_adapter(),
        // The same, with what a person choosing between them needs to know.
        "providers": app.agents.providers(),
        "permissions": agents::PERMISSIONS.iter().map(|(name, means)| json!({ "name": name, "means": means })).collect::<Vec<_>>(),
        // What `usual` in an agent's `activates` is, each with what it is for.
        "activates_usual": usual_activated(&app),
    })))
}

#[derive(Deserialize)]
struct ModelsQuery {
    /// Ask the program again instead of answering from memory.
    #[serde(default)]
    fresh: bool,
}

/// The models one provider offers. For a package that asks its program this
/// can take a few seconds the first time, which is why it is its own read
/// and not part of the list of agents.
async fn provider_models(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
    Query(query): Query<ModelsQuery>,
) -> ApiResult<Json<Value>> {
    who.require("agents:read")?;
    // Reading never runs a program a second time: a page that is only
    // looked at must not be able to set one going with its reader's session.
    if query.fresh {
        return Err(Error::invalid("to have the program asked again, send this as `POST`").into());
    }
    // Asked for the first time, its program is run: that is done for
    // whoever may change agents, and read afterwards by whoever may see them.
    if !app.agents.knows_models(&name) {
        who.require("agents:write")?;
    }
    Ok(Json(json!({ "models": app.agents.models(&name, false).await? })))
}

/// Asks a provider's program again which models it offers.
async fn provider_models_again(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
) -> ApiResult<Json<Value>> {
    who.require("agents:write")?;
    Ok(Json(json!({ "models": app.agents.models(&name, true).await? })))
}

async fn extensions(
    State(app): State<App>,
    Auth(who): Auth,
    Query(query): Query<super::packaged::Inspect>,
) -> ApiResult<Json<Value>> {
    who.require("agents:read")?;
    if query.whole {
        return super::packaged::inspect(&app, &who, query).await;
    }
    // Which of them are not the ones of their names that came with this
    // installation: installed as a copy, each says what it said then.
    // Where each differs is said with it; which of the two is the earlier
    // is not known, and is not said.
    let behind = app.agents.behind_by();
    let installed: Vec<Value> = app
        .agents
        .extensions()
        .iter()
        .map(|extension| {
            let mut info = super::packaged::listed(&app, extension);
            let differs = behind.get(&extension.name);
            info["behind"] = json!(differs.is_some());
            if let Some(differs) = differs {
                info["differs"] = differs.to_json();
            }
            info
        })
        .collect();
    // What came with the product and could be installed with one request.
    let offered: Vec<Value> = app.agents.offered().iter().map(|extension| extension.listed()).collect();
    Ok(Json(json!({ "packages": installed, "offered": offered })))
}

/// Installs a package: one that came with the product, by `{ "name": ... }`,
/// or any other from its manifest, `{ "source": "<the file's text>" }`, or
/// its archive, `{ "archive": "<base64>", "sha256": "<hex>" }`
/// (`packaged::given`), keeping where it came from.
async fn extension_add(
    State(app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    if let Some(several) = body.get("packages") {
        return Ok(Json(extensions_add(&app, &who, several).await?));
    }
    let extension = match text(&body, "name") {
        Some(name) => {
            shaped::packaged::kept(&app.brought, app.agents.add_offered(name, &who).await?, &who).await?
        }
        None => {
            // Who may not install hears so before anything of what was sent is read.
            who.require("admin")?;
            let (source, beside, given) = super::packaged::given(&body)?;
            shaped::packaged::install(&app.agents, &app.brought, &source, &beside, &given, &who).await?
        }
    };
    Ok(Json(super::packaged::listed(&app, &extension)))
}

/// Takes the package that came with this installation in place of the
/// installed copy of that name: `updated` says whether anything was
/// replaced, and `differs` where the one that came differed from the copy.
/// It is asked, and never done unasked.
async fn extension_update(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
) -> ApiResult<Json<Value>> {
    let taken = app.agents.take_what_came(&name, &who).await?;
    shaped::packaged::kept(&app.brought, taken.extension.clone(), &who).await?;
    let mut info = super::packaged::listed(&app, &taken.extension);
    info["updated"] = json!(taken.differs.is_some());
    if let Some(differs) = &taken.differs {
        info["differs"] = differs.to_json();
    }
    Ok(Json(info))
}

/// Installs several packages as one step, all or none: `{ "packages": [...] }`, each as one is asked alone
/// (one that came with the product by `name`, or its `source` or `archive`), their `requires` asked of each other
/// as if all were in place.
async fn extensions_add(app: &App, who: &kernel::Principal, several: &Value) -> Result<Value, Error> {
    who.require("admin")?;
    let Some(several) = several.as_array().filter(|several| !several.is_empty()) else {
        return Err(Error::invalid(
            "`packages` is a list of the packages to install together, each as one is given alone",
        ));
    };
    let mut asked = Vec::new();
    for one in several {
        asked.push(match text(one, "name") {
            Some(name) => app.agents.asked_of_what_came(name)?,
            None => {
                let (source, beside, given) = super::packaged::given(one)?;
                agents::Asked { source, beside, given }
            }
        });
    }
    let added = shaped::packaged::install_all(&app.agents, &app.brought, &asked, who).await?;
    let listed: Vec<Value> = added.iter().map(|extension| super::packaged::listed(app, extension)).collect();
    Ok(json!({ "packages": listed }))
}

/// Takes the packages that came with this installation in place of the installed copies of `names` as one step,
/// or of every one that is not the one that came where none is named: all or none, so two that each need the
/// other's new version are taken together. Each is answered as one taken alone is, and `together` names those
/// replaced.
async fn extensions_update(
    State(app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let names: Vec<String> = match body.get("names") {
        None | Some(Value::Null) => Vec::new(),
        Some(names) => serde_json::from_value(names.clone())
            .map_err(|_| Error::invalid("`names` is a list of the installed packages' names to update"))?,
    };
    let taken = app.agents.take_all_that_came(&names, &who, None).await?;
    let mut answered = Vec::new();
    let mut together = Vec::new();
    for one in &taken {
        if one.differs.is_some() {
            shaped::packaged::kept(&app.brought, one.extension.clone(), &who).await?;
            together.push(one.extension.name.clone());
        }
        let mut info = super::packaged::listed(&app, &one.extension);
        info["updated"] = json!(one.differs.is_some());
        if let Some(differs) = &one.differs {
            info["differs"] = differs.to_json();
        }
        answered.push(info);
    }
    Ok(Json(json!({ "packages": answered, "together": together })))
}

async fn extension_remove(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
) -> ApiResult<Json<Value>> {
    app.agents.remove_extension(&name, &who).await?;
    Ok(Json(json!({ "ok": true })))
}

/// The agent `name`, for `who` to change, stop or try. One from outside in a project they do not open is answered as a
/// name that is nobody's, by the same line, so that nobody learns by asking that it is there. Asked once the right to
/// change agents is (`agents:write`), and before anything is said of the agent. One the factory starts is found as it
/// always was.
async fn visible_slot(app: &App, who: &kernel::Principal, name: &str) -> kernel::Result<agents::Slot> {
    let found = app.agents.find(&kernel::text::slug(name)).await?;
    found
        .filter(|slot| agents::external::may_change(slot, who).is_ok())
        .ok_or_else(|| Error::not_found(format!("there is no agent called `{name}`")))
}

/// The agent of the name `name`, for `who` to add by it, where there is one: a name nobody has is one to be made.
/// The right to change agents is asked first, and one from outside in a project they do not open is refused here,
/// before its project or its groups are counted in anything else that is asked, and could be named in a refusal.
pub(super) async fn visible_if_there(
    app: &App,
    who: &kernel::Principal,
    name: &str,
) -> kernel::Result<Option<agents::Slot>> {
    who.require("agents:write")?;
    let found = app.agents.find(&kernel::text::slug(name)).await?;
    if let Some(slot) = &found {
        agents::external::may_change(slot, who)?;
    }
    Ok(found)
}

async fn agent_add(
    State(app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let (spec, more) = (slot_asked(&body)?, crate::byhand::more_of(&body));
    let (spec, more) = app.shaped.from_template(text(&body, "template"), spec, more).await?;
    let before = visible_if_there(&app, &who, &spec.name).await?;
    super::fleetheld::may_place(&app, Some(&spec), &spec.name, spec.project.as_deref(), &who).await?;
    let project = spec.project.clone().or_else(|| before.as_ref().and_then(|slot| slot.project.clone()));
    let groups = super::grouped::at_the_door(&app, &body, &spec.name, project.as_deref(), &who).await?;
    let slot = crate::byhand::add(&app.engine, &app.agents, spec, more, &who).await?;
    super::grouped::joined_at_the_door(&app, &groups, &slot.name, &who).await?;
    let mut answer = seen(&app, crate::byhand::answered(before.as_ref(), &slot), &slot);
    if let Some(activates) = app.agents.activating(&app.engine).await?.remove(&slot.name) {
        answer["activates"] = activates;
    }
    Ok(Json(answer))
}

/// The blueprints `usual` stands for in what an agent activates, each its name and what it is for.
fn usual_activated(app: &App) -> Value {
    let each = agents::reacting::BASE.iter().map(|name| {
        let about = app.engine.behaviour_meta(name).map(|meta| meta.description).unwrap_or_default();
        json!({ "name": name, "description": about })
    });
    Value::Array(each.collect())
}

/// Changes what an agent holds, whole, the project it works in, or both,
/// and nothing else of it: one that is stopped stays stopped. Whoever
/// asks gives nothing they do not hold. Of an external agent, also which
/// kinds of line of its inbox it is delivered (`hears`, `agents::hears`).
/// The answer says what the change comes to for the work it has in hand
/// (`said`).
async fn agent_give(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    who.require("agents:write")?;
    // What it holds, the project it works in, or both, the first first.
    let before = Some(visible_slot(&app, &who, &name).await?);
    let project = match body.get("project") {
        None => None,
        Some(Value::Null) => Some(None),
        Some(Value::String(project)) => Some(Some(project.clone())),
        Some(_) => {
            return Err(
                Error::invalid("`project` is the project it is to work in, or `null` for none").into()
            );
        }
    };
    let scopes = strings(&body, "scopes");
    let hears = match body.get("hears") {
        None => None,
        Some(Value::Array(kinds)) if kinds.iter().all(Value::is_string) => strings(&body, "hears"),
        Some(_) => {
            return Err(Error::invalid(format!(
                "`hears` is a list of the kinds of line an external agent is delivered, of {}; an empty \
                 list is every kind",
                agents::hears::listed()
            ))
            .into());
        }
    };
    // The role an external agent sits in (card 1336).
    let role = match body.get("role") {
        None => None,
        Some(Value::String(role)) => Some(role.clone()),
        Some(_) => return Err(Error::invalid("`role` is the word a seat of that role is given it by").into()),
    };
    // The program an external agent works with (card 1346).
    let program = match body.get("program") {
        None => None,
        Some(Value::String(program)) => Some(program.clone()),
        Some(_) => {
            return Err(
                Error::invalid("`program` is a word for the program it works with, empty for none").into()
            );
        }
    };
    // How long an external agent stays connected after its last stream closes (card 1373): a duration, or `null`
    // for the usual.
    let grace = match body.get("grace") {
        None => None,
        Some(Value::Null) => Some("usual".to_string()),
        Some(Value::String(grace)) => Some(grace.clone()),
        Some(_) => {
            return Err(Error::invalid(
                "`grace` is how long an external agent stays connected after its last stream closes, as `30s` \
                 (`0s` for away at once), or `null` for the usual",
            )
            .into());
        }
    };
    // `role` and `program` are said of an external agent alone; of one the factory starts, its row of `agents`
    // says them.
    let outside = before.as_ref().is_some_and(|slot| slot.external());
    let beside = body.as_object().is_some_and(|said| {
        said.keys().any(|key| match key.as_str() {
            "scopes" | "project" | "hears" | "grace" => false,
            "role" | "program" => !outside,
            _ => true,
        })
    });
    let none = [scopes.is_none(), project.is_none(), hears.is_none(), role.is_none(), program.is_none()];
    if (none.iter().all(|none| *none) && grace.is_none()) || beside {
        return Err(Error::invalid(
            "an agent is changed here by `scopes`, what it is to hold, all of it, as a list; by `project`, the \
             project it is to work in, or `null` for none; or by both; and an external agent by `hears` too, the \
             kinds of line of its inbox it is delivered, by `role`, the role a seat of a review or a council \
             is given it by, by `program`, the program it works with, and by `grace`, how long it stays \
             connected after its last stream closes; nothing else of it is changed",
        )
        .into());
    }
    // Its grace, asked before anything is changed, as `hears` is.
    if let Some(grace) = &grace {
        who.require("agents:write")?;
        if before.as_ref().is_some_and(|slot| !slot.shown_to(&who)) {
            return Err(Error::not_found(format!("there is no agent called `{name}`")).into());
        }
        agents::external::grace_said(grace)?;
    }
    // Which kinds it hears, asked before anything is changed: a kind that is none, or an agent the factory
    // starts, is refused with nothing given or moved.
    if let Some(hears) = &hears {
        who.require("agents:write")?;
        if before.as_ref().is_some_and(|slot| !slot.shown_to(&who)) {
            return Err(Error::not_found(format!("there is no agent called `{name}`")).into());
        }
        agents::hears::said(hears)?;
        if before.as_ref().is_some_and(|slot| !slot.external()) {
            return Err(Error::conflict(agents::hears::not_external(&kernel::text::slug(&name))).into());
        }
    }
    // Both said, everything either asks is asked before what it holds is
    // given: a move refused then gives nothing.
    if let (Some(scopes), Some(project)) = (&scopes, &project) {
        let both = (scopes.as_slice(), project.as_ref());
        crate::byhand::may_give_and_move(&app.engine, &app.agents, &name, both, &who).await?;
    }
    if let Some(project) = &project {
        // Made or moved into a project by whoever opens it, an agent that is listed to them (decision 0012, §3).
        if before.as_ref().is_some_and(|slot| !slot.shown_to(&who)) {
            return Err(Error::not_found(format!("there is no agent called `{name}`")).into());
        }
        super::fleetheld::may_place(&app, None, &name, project.as_deref(), &who).await?;
    }
    let mut slot = None;
    if let Some(scopes) = scopes {
        slot = Some(crate::byhand::give(&app.engine, &app.agents, &name, scopes, &who).await?);
    }
    if let Some(project) = project {
        slot = Some(crate::byhand::move_to(&app.engine, &app.agents, &name, project, &who).await?);
    }
    if let Some(hears) = hears {
        slot = Some(app.agents.hear(&name, &hears, &who).await?);
    }
    if let Some(role) = role {
        if before.as_ref().is_some_and(|slot| !slot.shown_to(&who)) {
            return Err(Error::not_found(format!("there is no agent called `{name}`")).into());
        }
        slot = Some(app.agents.sits_as(&name, &role, &who).await?);
    }
    if let Some(program) = program {
        if before.as_ref().is_some_and(|slot| !slot.shown_to(&who)) {
            return Err(Error::not_found(format!("there is no agent called `{name}`")).into());
        }
        slot = Some(app.agents.works_with(&name, &program, &who).await?);
    }
    if let Some(grace) = grace {
        slot = Some(app.agents.grace(&name, &grace, &who).await?);
    }
    let slot = slot.expect("one of the six was said");
    Ok(Json(seen(&app, crate::byhand::answered(before.as_ref(), &slot), &slot)))
}

#[derive(Deserialize)]
struct StopQuery {
    /// Let it finish what it has in hand first.
    #[serde(default)]
    idle: bool,
    /// Only if it is this project's: asked by the factory's bot, of what
    /// it is told in that project's channel.
    within: Option<String>,
    /// Stopped at once, what becomes of what waits for it, over its slot's.
    queue: Option<String>,
}

/// Stops an agent: at once, with what it was doing, or with `?idle=true`
/// when it has finished what it has in hand.
async fn agent_stop(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
    Query(how): Query<StopQuery>,
) -> ApiResult<Json<Value>> {
    who.require("agents:write")?;
    visible_slot(&app, &who, &name).await?;
    if let Some(project) = &how.within
        && app.agents.slot(&name).await?.project.as_deref() != Some(project.as_str())
    {
        return Err(Error::invalid(format!(
            "`{name}` is not one of `{project}`'s agents, and only that project's were asked for"
        ))
        .into());
    }
    if how.idle {
        return Ok(Json(json!({ "ok": true, "leaving": !app.agents.leave(&name, &who).await? })));
    }
    let queue = how.queue.as_deref().map(kernel::queues::OnStop::of).transpose().map_err(Error::invalid)?;
    let agents::stopping::Stopped { queue, failed, kept, handed } =
        app.agents.stop_as(&name, queue, &who).await?;
    let handed: Vec<Value> = handed.into_iter().map(|(turn, to)| json!({ "turn": turn, "to": to })).collect();
    Ok(Json(
        json!({ "ok": true, "leaving": false, "queue": queue, "failed": failed, "kept": kept, "handed": handed }),
    ))
}

/// What taking an agent away would come to, asked before it is done:
/// what goes with it, and why it cannot be as things stand. The same
/// people may ask as may do it.
async fn agent_removal(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
) -> ApiResult<Json<Value>> {
    Ok(Json(json!(app.agents.remove(&name, &who, &app.engine, true).await?)))
}

/// Takes an agent away for good (`agents::removed`): a person's to do,
/// refused for one that something running counts and for one with work
/// in hand. `DELETE` of an agent stops it and keeps it, as it always did.
async fn agent_remove(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
) -> ApiResult<Json<Value>> {
    Ok(Json(json!(app.agents.remove(&name, &who, &app.engine, false).await?)))
}

/// Starts an agent's program as a turn of its would, and asks it what it
/// offers: whether it works where it will work, without giving it any.
/// With a `channel` kept to its members, as a turn asked there would
/// start it: in the home it has for that channel.
async fn agent_try(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
    body: Option<Json<Value>>,
) -> ApiResult<Json<Value>> {
    who.require("agents:write")?;
    visible_slot(&app, &who, &name).await?;
    let body = body.map(|Json(body)| body).unwrap_or_default();
    Ok(Json(json!(app.agents.try_program_in(&name, text(&body, "channel"), &who).await?)))
}

async fn agent_turns(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
) -> ApiResult<Json<Value>> {
    who.require("agents:read")?;
    // What an agent was asked holds what was said where it listens, and
    // what it answered was said there: both are the channels' to show.
    who.require("channels:read")?;
    // Of an agent listed to whoever asks, and of no other, which is not there for them (decision 0012, D8): it has no
    // turns, as a name that is nobody's has none.
    let there = app.agents.find(&kernel::text::slug(&name)).await?;
    let asked = match there.is_none_or(|slot| slot.shown_to(&who)) {
        true => app.agents.turns_for(&name, 50, &who).await?,
        false => Vec::new(),
    };
    // One asked in a channel kept to its members is shown whole to whoever
    // reads that channel, and to anybody else without its words.
    let after = app.agents.working_after().await?;
    let mut turns = Vec::new();
    for turn in asked {
        let plan = app.agents.turn_plan(&turn, after);
        let mut row = json!(turn);
        if !plan.is_null() {
            row["plan"] = plan;
        }
        turns.push(row);
    }
    Ok(Json(json!({"turns":turns})))
}

/// An agent as it is answered, with what its program sees of this device as walls are held now.
fn seen(app: &App, mut answer: Value, slot: &agents::Slot) -> Value {
    answer["sees"] = json!(app.agents.sees(slot));
    answer
}
