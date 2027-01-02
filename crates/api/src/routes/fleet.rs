//! The fleet (this device, its services and routers), search, measurements
//! and the administration of accounts.

use std::time::Instant;

use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use journal::MetricQuery;
use kernel::{Error, Source};
use runner::ProcessFilter;
use serde::Deserialize;
use serde_json::{Value, json};
use studio::CredentialKind;

use super::{required, text};
use crate::http::{ApiError, ApiResult};
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/fleet", get(fleet))
        .route("/services/{name}/log", get(service_log))
        .route("/search", get(search))
        .route("/search/status", get(search_status))
        .route("/search/settings", get(search_settings).put(search_tune))
        .route("/search/reindex", post(search_reindex))
        .route("/metrics", get(metrics))
        .route("/metrics/labels", get(metric_labels))
        .route("/accounts", get(accounts))
        .route("/accounts/{id}/given/{scope}", axum::routing::put(give).delete(take))
        .route("/invites", post(invite))
        .route("/credentials", get(credentials).post(credential_issue))
        .route("/credentials/{id}", axum::routing::delete(credential_revoke))
        .route("/credentials/{id}/withdrawing", get(credential_withdrawing))
        .route("/credentials/{id}/roll", axum::routing::post(credential_roll))
        .route("/system/stop", post(stop))
        .route("/system/drain", get(drain))
        .route("/system/names", get(names).post(name_add))
        .route("/system/names/{name}", axum::routing::delete(name_remove))
        .route("/system/speaker", get(speaker).post(speaker_call))
}

/// Stops the daemon, and with it whatever is keeping it running. What it
/// runs is left running, as when it stops for any other reason.
///
/// Told a step (`at`, and `of` for the behaviour it is a step of), it
/// stops when such a step next begins instead of now: the journal keeps
/// that step's beginning and nothing said after it, so that what the
/// daemon is started on again is what one that went at that instant would
/// have left. That is for seeing what a behaviour does about being cut
/// off there, in a factory to one side.
///
/// It is the owner's to ask. Where nobody owns the installation yet there
/// is nobody to sign in as, and whoever is at the machine it runs on could
/// make themselves its owner by registering: they may stop it as they are,
/// so that a daemon started to be looked at can be put away again.
async fn stop(
    State(app): State<App>,
    came: served::came::Came,
    who: Result<Auth, ApiError>,
    body: Option<Json<Value>>,
) -> ApiResult<Json<Value>> {
    let source = match who {
        Ok(Auth(who)) => {
            who.require("admin")?;
            Source::actor(who.actor())
        }
        Err(_) if came.here && app.studio.identity.needs_setup().await? => Source::default(),
        Err(refused) => return Err(refused),
    };
    let body = body.map(|Json(body)| body).unwrap_or_default();
    // Once what is in hand is done (`crate::drain`).
    if body["drain"] == true {
        if text(&body, "at").is_some_and(|step| !step.is_empty()) {
            return Err(Error::invalid(
                "a drain stops once what is in hand is done, and not at a step: say one",
            )
            .into());
        }
        let within = crate::drain::within(text(&body, "within"))?;
        let mut begun = crate::drain::begin(&app, within, source).await?;
        begun["data"] = json!(app.place.data);
        return Ok(Json(begun));
    }
    if let Some(step) = text(&body, "at").filter(|step| !step.is_empty()) {
        let of = text(&body, "of").filter(|of| !of.is_empty());
        let said = json!({ "at": step, "of": of });
        let _ = app.journal.emit("system.stopping", source, said.clone()).await;
        stop_at(&app, step.to_string(), of.map(str::to_string)).await?;
        return Ok(Json(json!({ "stopping": false, "at": said["at"], "of": said["of"] })));
    }
    let _ = app.journal.emit("system.stopping", source, json!({})).await;
    // Where its data is, which whoever asked from this machine waits on:
    // the daemon has stopped when nothing has that folder any more.
    let answer = json!({ "stopping": true, "data": app.place.data });
    tokio::spawn(async move {
        // After the answer has gone out, so that whoever asked hears "yes"
        // and not a connection closing.
        app.journal.clock().sleep(std::time::Duration::from_millis(100)).await;
        app.stop.notify_one();
    });
    Ok(Json(answer))
}

/// How a drain stands (`crate::drain`): nothing where none was asked
/// for. Told `wait`, answered once it is over, with how it came out.
async fn drain(
    State(app): State<App>,
    Auth(who): Auth,
    Query(asked): Query<std::collections::HashMap<String, String>>,
) -> ApiResult<Json<Value>> {
    who.require("fleet:read")?;
    if asked.get("wait").is_some_and(|wait| wait == "true") && app.drain.asked().is_some() {
        return Ok(Json(crate::drain::over(&app).await));
    }
    Ok(Json(crate::drain::standing(&app).await?))
}

/// Has the journal shut as a step called `step` begins, of `of` if a
/// behaviour is named and of anything if none is, and the daemon stop
/// once it has.
async fn stop_at(app: &App, step: String, of: Option<String>) -> ApiResult<()> {
    // Which behaviour each instance runs: what is alive now, and whatever
    // starts between now and the step.
    let mut runs = std::collections::HashMap::new();
    if of.is_some() {
        let filter = ProcessFilter { live_only: true, limit: 100_000, ..Default::default() };
        for process in app.engine.processes(filter).await? {
            runs.insert(process.id, process.behaviour);
        }
    }
    let runs = std::sync::Mutex::new(runs);
    app.journal.shut_after(move |event| {
        let Some(process) = &event.source.instance else { return false };
        let mut runs = runs.lock().expect("stop lock");
        if event.topic == "instance.started" {
            let behaviour = event.data["blueprint"].as_str().unwrap_or_default();
            runs.insert(process.clone(), behaviour.to_string());
        }
        event.topic == "step.started"
            && event.source.step.as_deref() == Some(step.as_str())
            && of.as_ref().is_none_or(|of| runs.get(process).is_some_and(|runs| same_name(runs, of)))
    });
    let app = app.clone();
    tokio::spawn(async move {
        app.journal.shut().await;
        app.stop.notify_one();
    });
    Ok(())
}

/// Whether what an instance runs is what `of` names: a text by its name,
/// or a behaviour by its name, whichever version it is.
fn same_name(runs: &str, of: &str) -> bool {
    runs == of || behaviour::split(runs).is_some_and(|(named, _)| named == of)
}

/// Which git the daemon asks, and what that means for the work here where it
/// is older than is needed or did not say (`kernel::git::too_old`). Asked of
/// it the first time and kept, as for the places it is asked in.
async fn git_here(app: &App) -> Value {
    let version = app.agents.worked_in().git_version().await;
    json!({
        "version": version.as_ref().map(|version| version.said.as_str()),
        "says": kernel::git::too_old(version.as_ref()),
    })
}

/// Everything the fleet is (this device and the others, what runs, who
/// works here), in one read. Whatever draws it from this follows the event
/// stream after it, and reads this again only when an event says the shape
/// of the fleet changed; the client reads what this device says of itself
/// from it (Help's report). The page that drew it is taken out of the
/// application, to come back as a package.
async fn fleet(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("fleet:read")?;
    // Read before the rest, so that what happens while the rest is read is
    // heard again on the stream and not missed: whoever draws it takes an
    // event it has already drawn, and cannot take one it was never sent.
    let (now, last_seq) = (app.journal.now(), app.journal.highest());
    let data_dir = std::env::current_dir().unwrap_or_default();
    let resources =
        tokio::task::spawn_blocking(move || hosting::resources(&data_dir)).await.ok().and_then(Result::ok);
    // What is running here and who works here are each their own to read:
    // what its reader may see is handed, and the rest is not there.
    let processes = match who.can("blueprints:read") {
        true => {
            let live = ProcessFilter {
                live_only: true,
                opened: match &who.opens {
                    kernel::Opens::Only { projects, .. } => Some(projects.clone()),
                    _ => None,
                },
                limit: 1000,
                ..ProcessFilter::default()
            };
            // As written, waiting for no journal still being taken up:
            // this is what says how far that has come.
            app.engine.processes_written(live).await?
        }
        false => Vec::new(),
    };
    let slots = if who.can("agents:read") {
        app.agents.slots().await?.into_iter().filter(|slot| slot.shown_to(&who)).collect()
    } else {
        Vec::new()
    };
    // Whether a wall can be held around what is started here: asked of
    // the system the first time, which takes a moment, and kept.
    let walls = app.hosting.walls();
    let held = tokio::task::spawn_blocking(move || {
        let said = |can: Result<(), String>| match can {
            Ok(()) => json!({ "held": true }),
            Err(why) => json!({ "held": false, "why": why }),
        };
        let mut held = match walls {
            hosting::Walls::Open => json!({ "held": false, "open": true }),
            _ => said(walls.can()),
        };
        // The daemon's own git has one of another kind, which a system may
        // refuse where it holds an agent's.
        held["git"] = said(hosting::written::can(&walls));
        held
    });
    Ok(Json(json!({
        "device": {
            "name": app.journal.device(),
            "id": app.gateway.id(),
            "resources": resources,
            "data": who.can("admin").then_some(&app.place.data),
            "address": app.addr.to_string(),
            "walls": held.await.unwrap_or_default(),
            "git": git_here(&app).await,
            // Whether it starts programs on its own machine at all (`hosting::elsewhere`).
            "runs": app.hosting.runs().word(),
            "packages_behind": if who.can("agents:read") { app.agents.behind_what_came() } else { Vec::new() },
        },
        "instances": app.engine.shown(processes),
        "services": app.hosting.services().into_iter().filter(|one|one.project.as_deref().is_none_or(|p|who.opens(p))).collect::<Vec<_>>(),
        "routers": app.hosting.routers().into_iter().filter(|one|one.project.as_deref().is_none_or(|p|who.opens(p))).collect::<Vec<_>>(),
        "agents": slots,
        "devices": app.gateway.devices().await?,
        "hub": app.gateway.uplink(),
        "taking_up": who.opens.every().then(||app.resuming.said(&app.engine)),
        "last_seq": last_seq,
        "cursor": journal::cursor::for_reader(&app.journal, &now, &who),
    })))
}

#[derive(Deserialize)]
struct LogQuery {
    after: Option<u64>,
    tail: Option<usize>,
}

async fn service_log(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
    Query(query): Query<LogQuery>,
) -> ApiResult<Json<Value>> {
    who.require("fleet:read")?;
    // A log can outlive its service. Without a known owner only a reader of every project can read it.
    if !who.opens.every()
        && !app
            .hosting
            .services()
            .iter()
            .any(|one| one.name == name && one.project.as_deref().is_none_or(|p| who.opens(p)))
    {
        return Ok(Json(json!({"lines":[]})));
    }
    let logs = app.engine.logs();
    let mut lines = match query.after {
        Some(after) => logs.read("services", &name, after, 2000),
        None => logs.tail("services", &name, query.tail.unwrap_or(200).min(5000)),
    };
    lines.retain(|line| line.service_shown_to(&who));
    Ok(Json(json!({ "lines": lines })))
}

#[derive(Deserialize)]
struct SearchQuery {
    q: String,
    kind: Option<String>,
    project: Option<String>,
    limit: Option<usize>,
    /// The project being looked at, whose things count for more.
    here: Option<String>,
}

/// What is found only by what it is called, never in the index.
const NAMED: &[&str] = &["project", "channel", "person", "agent", "run"];

async fn search(
    State(app): State<App>,
    Auth(who): Auth,
    Query(asked): Query<SearchQuery>,
) -> ApiResult<Json<Value>> {
    who.require("search")?;
    let began = Instant::now();
    let journal = &app.journal;
    // Where a keystroke's time goes, part by part (card 1344): what is
    // called so, what is written in things, the index's status, and the
    // whole answer, measured as `search.answered` by `step` (a name the
    // system's measurements say of themselves, which no label may take).
    let took = |part: &str, since: Instant| {
        journal.measure("search.answered", &[("step", part)], since.elapsed().as_secs_f64() * 1000.0, true);
    };
    let limit = asked.limit.unwrap_or(30).clamp(1, 200);
    let query = studio::search::query::read(&asked.q);
    let mut kinds = query.kinds.clone();
    kinds.extend(asked.kind.as_deref().map(studio::search::query::kind));
    let mut projects = query.projects.clone();
    projects.extend(asked.project.clone());
    // How far the index has come is asked beside the rest, which it
    // needs nothing of.
    let status = async {
        let began = Instant::now();
        let index = app.studio.search.status_to(&who).await;
        took("status", began);
        index
    };
    let answer = async {
        // What is found by what it is called first, listed as its asker may
        // read it, and no more of it than leaves room for what is written:
        // none where the search is held to what a name says nothing of.
        let names = query.words.join(" ");
        let reading =
            served::named::Reading { studio: &app.studio, engine: &app.engine, agents: &app.agents };
        let began = Instant::now();
        let named = match query.narrowed() || names.is_empty() {
            true => Vec::new(),
            false => served::named::named(reading, &who, &kinds, &projects, &names).await?,
        };
        let mut found =
            studio::search::found(&names, named, if kinds.is_empty() { limit.div_ceil(3) } else { limit });
        took("named", began);
        // Then what is written in things, as its asker may read it.
        let only_named = !kinds.is_empty() && kinds.iter().all(|kind| NAMED.contains(&kind.as_str()));
        let mut instead = None;
        if !only_named && found.len() < limit {
            let seeking = studio::search::Seeking {
                text: asked.q.clone(),
                kinds: asked.kind.clone().into_iter().collect(),
                projects: asked.project.clone().into_iter().collect(),
                here: asked.here.clone(),
                limit: limit - found.len(),
                correct: found.is_empty(),
            };
            let began = Instant::now();
            let finding = app.studio.search.find(seeking, Some(&who)).await?;
            took("written", began);
            found.extend(finding.hits);
            instead = finding.instead;
        }
        kernel::Result::Ok((found, instead))
    };
    let (answered, index) = tokio::join!(answer, status);
    let (found, instead) = answered?;
    took("whole", began);
    Ok(Json(json!({
        "hits": found,
        "index": index,
        "instead": instead,
        "unread": query.unread,
    })))
}

/// The search's settings, each with what it is where nobody says and
/// what it is for, and the indexes that may be chosen.
async fn search_settings(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("search")?;
    let search = &app.studio.search;
    Ok(Json(json!({ "settings": search.tuning().shown(), "index": search.index().name() })))
}

/// Changes the search's settings: each by its name, nothing for its default.
async fn search_tune(
    State(app): State<App>,
    Auth(who): Auth,
    Json(changes): Json<serde_json::Map<String, Value>>,
) -> ApiResult<Json<Value>> {
    who.require("admin")?;
    let tuning = app.studio.search.tune(changes, &who).await?;
    Ok(Json(json!({ "settings": tuning.shown(), "index": app.studio.search.index().name() })))
}

async fn search_status(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("search")?;
    Ok(Json(app.studio.search.status_to(&who).await))
}

/// Starts a full indexing pass and returns at once; progress arrives on the
/// event stream as `search.progress`.
async fn search_reindex(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("search")?;
    let search = app.studio.search.clone();
    tokio::spawn(async move {
        let _ = search.reindex().await;
    });
    Ok(Json(json!({ "started": true })))
}

#[derive(Deserialize)]
struct MetricsQuery {
    /// A measurement's name, or a prefix ending in `*`.
    name: String,
    /// How far back to look, e.g. `1h` (the default) or `7d`.
    since: Option<String>,
    /// Label keys to split by, comma-separated.
    by: Option<String>,
    /// Width of each point, e.g. `5m`. Without it only totals are returned.
    step: Option<String>,
    /// Only series with these labels: `key:value,key:value`.
    labels: Option<String>,
}

/// Reads measurements: how often something happened, how often it failed,
/// and how long it took, over a window.
async fn metrics(
    State(app): State<App>,
    Auth(who): Auth,
    Query(query): Query<MetricsQuery>,
) -> ApiResult<Json<Value>> {
    who.require("fleet:read")?;
    let now = app.journal.now_ms();
    let (since, by, step, labels) =
        (query.since.as_deref(), query.by.as_deref(), query.step.as_deref(), query.labels.as_deref());
    let asked = MetricQuery::written(query.name, since, by, step, labels, now)?;
    let since = asked.since_ms;
    let series = app.journal.query_metrics(asked).await?;
    Ok(Json(json!({ "series": served::measured::with_units(series), "since": since, "until": now })))
}

#[derive(Deserialize)]
struct LabelsQuery {
    /// Of which measurement, or a prefix ending in `*`. All of them unless said.
    name: Option<String>,
    /// How far back to look, e.g. `1h` (the default) or `7d`.
    since: Option<String>,
    /// Only among what carries these: `key:value,key:value`.
    labels: Option<String>,
}

/// The labels behaviours gave to what was measured, each with the values it
/// has: what there is to split measurements by and to narrow them to,
/// besides what every measurement says of itself.
async fn metric_labels(
    State(app): State<App>,
    Auth(who): Auth,
    Query(query): Query<LabelsQuery>,
) -> ApiResult<Json<Value>> {
    who.require("fleet:read")?;
    let name = query.name.unwrap_or_else(|| "*".to_string());
    let (since, labels) = (query.since.as_deref(), query.labels.as_deref());
    let asked = MetricQuery::written(name, since, None, None, labels, app.journal.now_ms())?;
    let found = app.journal.metric_labels(asked, behaviour::labels::TAKEN).await?;
    Ok(Json(json!({ "labels": found })))
}

async fn accounts(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("admin")?;
    // Each with what it holds as things stand, its role's and what it was
    // given, so that what is offered to give it is worked out from that.
    let identity = &app.studio.identity;
    let accounts: Vec<Value> =
        identity.accounts().await?.into_iter().map(|account| listed(identity, &account)).collect();
    Ok(Json(json!({ "accounts": accounts })))
}

/// An account as it is listed: with what it holds as things stand, its
/// groups' among it, and which groups those are.
fn listed(identity: &studio::Identity, account: &studio::Account) -> Value {
    let mut said = json!(account);
    said["holds"] = json!(identity.principal_of(account).scopes);
    // What it holds of its own, its role's and what it was given, so that what each group gives is told apart.
    said["own"] = json!(account.principal().scopes);
    let groups: Vec<String> =
        identity.grouped().of(&format!("user:{}", account.id)).into_iter().map(|group| group.id).collect();
    said["groups"] = json!(groups);
    said
}

/// Gives a person a scope beyond what their role holds, as somebody who
/// holds it and `admin` (`people::given`).
async fn give(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, scope)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    let given = app.studio.identity.give(&id, &scope, &who).await?;
    Ok(Json(json!({ "account": listed(&app.studio.identity, &given.account), "changed": given.changed })))
}

/// Takes a scope a person was given away from them, and from their keys.
async fn take(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, scope)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    let taken = app.studio.identity.take(&id, &scope, &who).await?;
    Ok(Json(
        json!({ "account": listed(&app.studio.identity, &taken.account), "changed": taken.changed, "keys": taken.keys }),
    ))
}

/// The names this daemon answers to besides the addresses it listens on.
async fn names(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("fleet:read")?;
    Ok(Json(json!({ "names": app.names.told(), "address": app.addr.to_string() })))
}

async fn name_add(
    State(app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let name = app.names.tell(required(&body, "name")?, &who).await?;
    Ok(Json(json!({ "name": name, "names": app.names.told() })))
}

async fn name_remove(
    State(app): State<App>,
    Auth(who): Auth,
    axum::extract::Path(name): axum::extract::Path<String>,
) -> ApiResult<Json<Value>> {
    let name = app.names.forget(&name, &who).await?;
    Ok(Json(json!({ "name": name, "names": app.names.told() })))
}

/// What the factory's behaviours speak as in a channel: the one bot's
/// name, and what it takes when it is spoken to, for whoever shows that
/// where it is written to.
async fn speaker(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("channels:read")?;
    let commands: Vec<Value> = crate::commands::takes()
        .iter()
        .map(|(written, does)| json!({ "written": written, "does": does }))
        .collect();
    // The forms of the command line's catalogue a channel may say, each with the most it reaches there.
    let forms: Vec<Value> = catalogue::sayable()
        .map(|form| {
            let reaches = form.channel.as_ref().map(|channel| channel.reaches).unwrap_or_default();
            json!({ "key": form.key, "written": form.written, "does": form.does, "reaches": reaches })
        })
        .collect();
    Ok(Json(json!({
        "name": app.studio.channels.speaker.name(),
        "usual": studio::speaker::DEFAULT,
        "commands": commands,
        // The most it may ask, where somebody narrowed it; what its commands reach, which it may otherwise.
        "holds": app.studio.channels.speaker.holds(),
        "reaches": crate::commands::reaches(),
        "forms": forms,
        // Which of them each workspace switched off in its channels, by workspace.
        "off": app.studio.channels.speaker.off(),
    })))
}

async fn speaker_call(
    State(app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    who.require("admin")?;
    let name = kernel::text::slug(required(&body, "name")?);
    // What is said to a name is said to one thing: an agent is spoken to
    // by its name, and the bot by its own.
    if app.agents.slots().await?.iter().any(|slot| slot.name == name) {
        return Err(Error::conflict(format!(
            "an agent is called `{name}`, and what names it is said to the agent; choose another name"
        ))
        .into());
    }
    Ok(Json(json!({ "name": app.studio.channels.call_speaker(&name, &who).await? })))
}

/// An invitation for somebody to register with: its code, and when it
/// stops working (`expires` in the request says how long from now, as 2d
/// or 12h; a week unless said).
async fn invite(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    let lasts = match text(&body, "expires").filter(|said| !said.trim().is_empty()) {
        Some(said) => {
            Some(std::time::Duration::from_millis(kernel::duration::parse(said).map_err(|why| {
                Error::invalid(format!(
                    "`{said}` is not how long an invitation works: {why}. Say it as 2d or 12h"
                ))
            })?))
        }
        None => None,
    };
    let grant = granted(&app, &body, &who).await?;
    // The groups it puts them in as they accept it (card 1065), each asked of whoever invites as joining one is.
    let groups = super::collab::strings(&body, "groups").unwrap_or_default();
    let found = app.studio.identity.may_invite_into(&groups, &who)?;
    let ids: Vec<String> = found.iter().map(|group| group.id.clone()).collect();
    if grant.is_some() || !ids.is_empty() {
        super::fleetheld::invited_held(&app, grant.as_ref(), &ids).await?;
    }
    // The channels whoever registers with it is added to or asked to join (card 278), each one whoever invites may
    // write in, asked before anything is made.
    let (mut channels, mut called) = (Vec::new(), Vec::new());
    for asked in super::collab::strings(&body, "channels").unwrap_or_default() {
        let reader = app.studio.channels.may_write(&asked, &who).await?;
        let channel = app.studio.channels.get(&reader, &asked).await?;
        if !channels.contains(&channel.id) {
            called.push(studio::door::called(&channel));
            channels.push(channel.id);
        }
    }
    let brings = talk::invited::brings(&who, &channels);
    let identity = &app.studio.identity;
    let email = text(&body, "email");
    let (code, expires) = identity.invite_bringing(&who, email, lasts, (grant, &ids), brings).await?;
    let groups: Vec<&str> = found.iter().map(|group| group.name.as_str()).collect();
    Ok(Json(json!({ "code": code, "expires": expires, "groups": groups, "channels": called })))
}

/// The credentials there are, without their tokens: all of them for
/// whoever manages the installation, and for anybody else the keys that
/// are their own. Asked of a workspace (`?workspace=`, card 1058), those of
/// it and the factory's, each of those saying so (`factory`).
async fn credentials(
    State(app): State<App>,
    Auth(who): Auth,
    axum::extract::Query(asked): axum::extract::Query<super::spaced::Spaced>,
) -> ApiResult<Json<Value>> {
    let space = super::spaced::asked(&app, &who, &asked).await?;
    let mut all = app.studio.identity.credentials().await?;
    if !who.can("admin") {
        if who.kind != kernel::PrincipalKind::User {
            who.require("admin")?;
        }
        all.retain(|one| one.kind == CredentialKind::Key && one.subject == who.id);
    }
    let Some(space) = space else { return Ok(Json(json!({ "credentials": all }))) };
    let slots = app.agents.slots().await?.into_iter().map(|slot| (slot.name, slot.project)).collect();
    let projects: Vec<String> = app.studio.projects.list().await?.into_iter().map(|one| one.id).collect();
    let listed: Vec<Value> = all
        .into_iter()
        .filter_map(|one| {
            let factory = super::spaced::listed(&super::spaced::of(&one, &slots, &projects), &space)?;
            let mut said = json!(one);
            said["factory"] = json!(factory);
            Some(said)
        })
        .collect();
    Ok(Json(json!({ "credentials": listed, "workspace": space.id })))
}

#[derive(serde::Deserialize)]
struct RevokeQuery {
    /// Leave what the key applied running, with what the key held.
    #[serde(default)]
    leave: bool,
}

/// An instance a key applied, as a withdrawing says it.
fn applied_said(one: &runner::ProcessInfo) -> Value {
    json!({ "id": one.id, "blueprint": one.behaviour, "key": one.key, "project": one.project })
}

/// The agents that go with a key, or that its invitations waited for, each once by name.
fn agents_named(of: &[(String, String)]) -> Vec<String> {
    let mut names: Vec<String> = of.iter().map(|(agent, _)| agent.clone()).collect();
    names.dedup();
    names
}

/// What withdrawing the key `id` would come to, asked first so that
/// whoever withdraws it is asked about it (as taking a secret away says
/// what names it): the keys made with it, which go with it, and what each
/// applied that is alive, which is stopped; and the agents let in by an
/// invitation made with one of them, and those such an invitation waits
/// for, which are let in no more (card 1517). Nothing is changed.
async fn credential_withdrawing(
    State(app): State<App>,
    Auth(who): Auth,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> ApiResult<Json<Value>> {
    let withdrawing = app.studio.identity.withdrawing(&id, &who).await?;
    let ids: Vec<String> = withdrawing.all().map(|one| one.id.clone()).collect();
    let running = app.engine.applied_with(&ids).await?;
    let keys: Vec<Value> =
        withdrawing.made_with.iter().map(|one| json!({ "id": one.id, "name": one.name })).collect();
    Ok(Json(json!({
        "key": withdrawing.key.id, "name": withdrawing.key.name, "keys": keys,
        "agents": agents_named(&withdrawing.agents), "invited": agents_named(&withdrawing.invited),
        "running": running.iter().map(applied_said).collect::<Vec<_>>(),
    })))
}

/// Withdraws a key, and every key made with it. The person whose it is
/// may, and whoever manages the installation; a key may not withdraw
/// another unless it holds `admin` (`people::keys`).
///
/// What was applied with them is stopped, as stopping it by hand does:
/// what it started with it, its services, an agent's turn it asked for.
/// What it did stays done. The answer says what was stopped (`stopped`),
/// each by the instance that was applied and not what it started in
/// turn, and one that could not be with why (`left`). Asked to leave it
/// (`leave`), it goes on with what the key held, and the answer says
/// which it is (`running`).
async fn credential_revoke(
    State(app): State<App>,
    Auth(who): Auth,
    axum::extract::Path(id): axum::extract::Path<String>,
    axum::extract::Query(asked): axum::extract::Query<RevokeQuery>,
) -> ApiResult<Json<Value>> {
    // Withdrawn first, so that nothing more is applied with it while what
    // it applied is stopped.
    let withdrawn = app.studio.identity.withdraw_key(&id, &who, asked.leave).await?;
    let (agents, invited) = (agents_named(&withdrawn.agents), agents_named(&withdrawn.invited));
    app.agents.went_with_key(&agents, &who.actor()).await;
    let ids: Vec<String> = withdrawn.all().map(|one| one.id.clone()).collect();
    let applied = app.engine.applied_with(&ids).await?;
    let (mut running, mut stopped, mut left) = (Vec::new(), Vec::new(), Vec::new());
    for one in &applied {
        if asked.leave {
            running.push(applied_said(one));
            continue;
        }
        match app.engine.stop_withdrawn(&one.id).await {
            Ok(()) => stopped.push(applied_said(one)),
            Err(err) => {
                let mut kept = applied_said(one);
                kept["why"] = json!(err.message);
                left.push(kept.clone());
                running.push(kept);
            }
        }
    }
    let keys: Vec<Value> =
        withdrawn.made_with.iter().map(|one| json!({ "id": one.id, "name": one.name })).collect();
    Ok(Json(json!({
        "revoked": withdrawn.key.id, "name": withdrawn.key.name, "keys": keys,
        "agents": agents, "invited": invited,
        "running": running, "stopped": stopped, "left": left,
    })))
}

/// Gives a key another secret: the token it had is refused from then,
/// and the key is the same by its id, holding what it held, so what it
/// applied goes on. Its maker may, whoever manages the installation, and
/// the key itself. The new token is in the answer and nowhere else.
async fn credential_roll(
    State(app): State<App>,
    Auth(who): Auth,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> ApiResult<Json<Value>> {
    let (key, token) = app.studio.identity.roll_key(&id, &who).await?;
    Ok(Json(json!({ "token": token, "id": key.id, "name": key.name, "scopes": key.scopes })))
}

/// Issues a long-lived key for scripts, acting as the account that asks.
/// The token is in the answer and nowhere else, ever.
///
/// A key holds no more than whoever makes it. Told nothing, it holds what
/// its maker does but running commands (`shell`, which a key holds only
/// asked for by name), which for a key made with a key is that key's scopes
/// and not a person's; anything asked for that the maker lacks is refused
/// by name. Making one needs no scope of its own: nothing can be made
/// this way that the maker could not already do.
async fn credential_issue(
    State(app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    if who.kind != kernel::PrincipalKind::User {
        return Err(Error::denied("only a signed-in person can make a key").into());
    }
    let asked: Option<Vec<String>> = body
        .get("scopes")
        .and_then(Value::as_array)
        .map(|scopes| scopes.iter().filter_map(|scope| scope.as_str().map(str::to_string)).collect());
    // One blueprint's is named whole: a pattern would be held as a name no blueprint has.
    let applies_one = |scope: &&String| scope.starts_with("run:") && !kernel::principal::named(scope);
    if let Some(wrong) = asked.iter().flatten().find(applies_one) {
        return Err(Error::invalid(format!(
            "`{wrong}` names no blueprint: `run:` is followed by one blueprint's name whole, such as \
             `run:std/agent`, with no pattern"
        ))
        .into());
    }
    if let Some(beyond) = asked.iter().flatten().find(|scope| !who.can(scope)) {
        return Err(Error::denied(format!(
            "a key holds no more than whoever makes it, and you do not hold `{beyond}`: leave it out, or have \
             the key made by someone who holds it"
        ))
        .into());
    }
    // Told nothing, what its maker holds at rest: a key never holds what
    // is held only while elevated, made by somebody elevated or not, nor
    // `shell` unless it is asked for by name (`Principal::unasked`).
    let scopes = asked.unwrap_or_else(|| who.unasked());
    let name = text(&body, "name").unwrap_or("key");
    // Made in a workspace, it is listed there (card 1058): one whoever makes it is not shown is as one not there.
    let workspace = match text(&body, "workspace") {
        Some(said) => Some(app.studio.workspaces.asked(said, &who).await?.id),
        None => None,
    };
    // Made with a key, it is withdrawn with that key (`people::keys`).
    let token = app
        .studio
        .identity
        .issue_in(CredentialKind::Key, &who.id, name, Some(scopes.clone()), who.key.clone(), workspace)
        .await?;
    // Its id is what an event said with it is said by (`key:<id>`).
    let (_, id) = app.studio.identity.known(&token).await?;
    Ok(Json(json!({ "token": token, "id": id, "name": name, "scopes": scopes })))
}

/// What an invitation gives whoever it lets in (decision 0012, M6): `workspace`, `reach` (`whole` unless it names
/// `projects`, when it is `named`) and `projects`, each one there that whoever invites opens; held to the fleets of the
/// projects it opens them (§3). Nothing where it says no workspace: they are `whole` in every one.
async fn granted(
    app: &App,
    body: &Value,
    who: &kernel::Principal,
) -> Result<Option<studio::membered::Grant>, Error> {
    let projects: Vec<String> = body
        .get("projects")
        .and_then(Value::as_array)
        .map(|all| all.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default();
    let Some(workspace) = text(body, "workspace") else {
        if projects.is_empty() && text(body, "reach").is_none() {
            return Ok(None);
        }
        return Err(Error::invalid(
            "an invitation that names projects or a reach says the workspace they are of: `workspace`",
        ));
    };
    let workspace = app.studio.workspaces.asked(workspace, who).await?;
    for project in &projects {
        if !who.opens(project) || !workspace.projects.contains(project) {
            return Err(Error::not_found(format!("`{}` has no project `{project}`", workspace.id)));
        }
    }
    let reach = match (text(body, "reach"), projects.is_empty()) {
        (Some(said), _) => studio::membered::Reach::parse(said)?,
        (None, true) => studio::membered::Reach::Whole,
        (None, false) => studio::membered::Reach::Named,
    };
    Ok(Some(studio::membered::Grant { workspace: workspace.id, reach, projects }))
}
