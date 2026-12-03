//! Behaviours the factory keeps: loaded from a text, listed, shown with
//! their versions, one made current, one taken away, and one asked once
//! with a view, with nothing done of its answer; and the behaviours a
//! project runs, each with what it says of itself, what it is written in,
//! its instances there and its latest runs.
//!
//! A behaviour may be loaded for one project (`project`), under a name of
//! its own or of one that ships: it is then what begins there under that
//! name, and other projects go on with what they had. What stands there
//! goes on with what it runs until it is applied again by hand (`take`),
//! and what runs a version goes on with it; taken away, the name finds
//! what ships again for what begins from then.
//!
//! What a behaviour is and how it is read is `behaviour`'s; loading one and
//! running it held to its fuel, memory and time is `modules`', which keeps
//! each version (`modules::Kept`). These routes are the door to it, as the
//! command line's `behaviour` is.

use std::collections::BTreeMap;

use axum::extract::{Path, Query, State};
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
        .route("/blueprints", get(list).post(load))
        .route("/blueprints/{name}", get(show).delete(removed))
        .route("/blueprints/{name}/current", put(current))
        .route("/blueprints/{name}/try", post(tried))
        .route("/blueprints/{name}/source", get(source))
        .route("/projects/{id}/blueprints", get(ran))
        .route("/projects/{id}/blueprints/{name}/take", post(take))
}

/// Which project a request is for, where it is for one.
#[derive(Deserialize, Default)]
struct For {
    #[serde(default)]
    project: Option<String>,
}

impl For {
    fn of(&self) -> Option<&str> {
        self.project.as_deref().filter(|project| !project.is_empty())
    }
}

async fn list(State(app): State<App>, Auth(who): Auth, Query(asked): Query<For>) -> ApiResult<Json<Value>> {
    who.require("blueprints:read")?;
    let mut listed = json!({ "blueprints": app.behaviours.list() });
    if let Some(project) = asked.of() {
        app.studio.projects.get(project).await?;
        listed["project"] = json!(project);
        listed["own"] = json!(app.behaviours.list_own(project));
    }
    Ok(Json(listed))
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
    /// The project it is loaded for, as that project's own.
    #[serde(default)]
    project: Option<String>,
    /// What it is to be called, where that is said beside it: the text
    /// must call itself so.
    #[serde(default)]
    name: Option<String>,
    /// The words files it reads (its meta's `words`), each by its name
    /// with its text: kept with its version.
    #[serde(default)]
    words: BTreeMap<String, String>,
}

/// What a behaviour loaded by `who` is held to before it is kept: that
/// they hold what it may use. A whole area a behaviour may use (`secrets`)
/// is held by whoever holds what there is to hold of it (`secrets:use`):
/// what it lists is what anything it calls may use at the most, not what
/// it uses.
pub(crate) fn vouch_as(
    engine: &conductor::Engine,
    who: &kernel::Principal,
) -> impl Fn(&behaviour::Meta) -> kernel::Result<()> + Sync + use<> {
    let (engine, vouching) = (engine.clone(), who.clone());
    move |meta: &behaviour::Meta| -> kernel::Result<()> {
        let needs =
            engine.needs_of(meta).map_err(|why| Error::invalid(format!("it cannot run here: {why}")))?;
        let part = |need: &str| vouching.scopes.iter().any(|held| held.starts_with(&format!("{need}:")));
        match needs.iter().find(|need| !vouching.can(need) && !part(need)) {
            Some(need) => Err(Error::denied(format!(
                "{} may not load it: it may use `{need}`, which {} does not hold, and it runs as whoever starts \
                 what it is used in",
                vouching.name, vouching.name
            ))),
            None => Ok(()),
        }
    }
}

/// Loads a text as a behaviour and keeps it as a version, made current:
/// for the factory, or for one project as its own. Whoever loads it holds
/// what running it takes, since what starts it later runs it as whoever
/// started that, as a project's own text ran only as somebody vouched
/// for it.
async fn load(State(app): State<App>, Auth(who): Auth, Json(asked): Json<Load>) -> ApiResult<Json<Value>> {
    who.require("blueprints:run")?;
    let kind = match (&asked.kind, &asked.file) {
        (Some(word), _) => modules::kind_of(word).map_err(Error::invalid)?,
        (None, Some(file)) => modules::kind_of_file(file).ok_or_else(|| {
            Error::invalid(format!(
                "`{file}` does not say what it is written as: a blueprint is a `.js` or a `.wat` file, or say its \
                 kind"
            ))
        })?,
        (None, None) => Kind::Script,
    };
    let project = asked.project.as_deref().filter(|project| !project.is_empty());
    if let Some(project) = project {
        app.studio.projects.get(project).await?;
    }
    let vouch = vouch_as(&app.engine, &who);
    let loading = modules::Loading {
        kind,
        source: &asked.source,
        by: &who,
        project,
        name: asked.name.as_deref().filter(|name| !name.is_empty()),
        vouch: &vouch,
        words: &asked.words,
    };
    let loaded = app.behaviours.load_in(loading).await?;
    Ok(Json(json!({
        "name": loaded.name, "version": loaded.version, "kind": modules::kind_word(loaded.kind), "new": loaded.new,
        "project": loaded.project, "replaces": loaded.replaces,
    })))
}

/// A behaviour's versions, with what each says of itself: those the
/// factory keeps (of its own, or each project's), and for a name that
/// ships the one it ships, which is the only one there is of that; and,
/// for a project, what begins there under the name now (`finds`).
async fn show(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
    Query(asked): Query<For>,
) -> ApiResult<Json<Value>> {
    who.require("blueprints:read")?;
    let mut versions = app.behaviours.versions(&name).unwrap_or_default();
    let shipped = shipped_meta(&app, &name);
    if versions.is_empty() && shipped.is_none() {
        return Err(app
            .behaviours
            .versions(&name)
            .err()
            .unwrap_or_else(|| Error::not_found(name.clone()))
            .into());
    }
    let factory = app.behaviours.list().into_iter().any(|one| one["name"] == name);
    if let Some(meta) = &shipped {
        versions.push(json!({
            "name": meta.name, "version": meta.version, "kind": "shipped", "meta": shown(meta), "by": "the program",
            "current": !factory, "shipped": true,
        }));
    }
    // Of what each uses only where it is, which are here now.
    let here = |name: &Value| name.as_str().is_some_and(|name| app.engine.registry().get(name).is_some());
    for meta in versions.iter_mut().map(|one| &mut one["meta"]) {
        if let Some(optional) = meta["optional"].as_array().cloned() {
            meta["here"] = json!(optional.into_iter().filter(here).collect::<Vec<_>>());
        }
    }
    let mut answer = json!({ "name": name, "shipped": shipped.is_some(), "versions": versions });
    // One that ships in Rust is made somebody's own by writing one in
    // JavaScript from its interface and cases; what ships as JavaScript is
    // a model to read.
    if shipped.is_some() {
        let rust = behaviour::Behaviours::find(&behaviours::shipped(), &name, None).is_ok();
        answer["written"] = json!(if rust { "rust" } else { "javascript" });
        if rust {
            answer["models"] = json!(MODELS);
        }
    }
    if let Some(project) = asked.of() {
        app.studio.projects.get(project).await?;
        answer["project"] = json!(project);
        answer["finds"] = finds(&app, project, &name);
    }
    Ok(Json(answer))
}

/// Behaviours that ship as JavaScript to read as a model for one of your
/// own written in place of one in Rust: one that stands and hears, as a
/// stage does, and one started for a piece of work that asks an agent, as
/// a round or a review does.
const MODELS: [&str; 2] = ["std/told", "std/proposal-round"];

/// What ships under `name`, where something does: its latest version.
fn shipped_meta(app: &App, name: &str) -> Option<behaviour::Meta> {
    Some(app.behaviours.shipped_of(name)?.meta().clone())
}

/// What begins in `project` under `name` now: its version, and whose it is.
fn finds(app: &App, project: &str, name: &str) -> Value {
    let Ok(found) = app.engine.behaviour_found(Some(project), name, None) else { return Value::Null };
    let version = found.meta().version.clone();
    let from = from_of(app, project, name, &version);
    json!({ "version": version, "from": from })
}

/// Whose `version` of `name` is, seen from `project`: the project's own
/// (what it runs under the name now, or loaded for it first), the
/// factory's, or what ships.
fn from_of(app: &App, project: &str, name: &str, version: &str) -> &'static str {
    if !app.behaviours.keeps(name, version) {
        return "program";
    }
    let current = app.behaviours.own_of(project, name).as_deref() == Some(version);
    let first = app.behaviours.versions(name).ok().into_iter().flatten().any(|one| {
        one["version"] == version
            && (one["project"] == project
                || one["projects"].as_array().is_some_and(|all| all.contains(&json!(project))))
    });
    if current || first { "project" } else { "factory" }
}

/// What a person begins from to make a behaviour their own: the text of
/// one that ships as JavaScript, or that the factory keeps; and for one
/// that ships in Rust, which has no JavaScript, what it says of itself as
/// the start of a file whose `next` is theirs to write.
async fn source(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
    Query(asked): Query<For>,
) -> ApiResult<Json<Value>> {
    who.require("blueprints:read")?;
    let mut answer = source_of(&app, &name, asked.of()).await?;
    // What it is held to as it is loaded, where it says: a script's cases.
    let found = app.engine.behaviour_found(asked.of(), &name, answer["version"].as_str());
    answer["cases"] = found.map_or(json!([]), |found| json!(found.meta().cases));
    Ok(Json(answer))
}

async fn source_of(app: &App, name: &str, project: Option<&str>) -> Result<Value, Error> {
    if let Some(project) = project {
        app.studio.projects.get(project).await?;
        if let Some(version) = app.behaviours.own_of(project, name) {
            let text = app.behaviours.source(name, Some(&version))?;
            return Ok(json!({ "name": name, "version": version, "written": "javascript", "source": text }));
        }
    }
    if let Some((_, text)) = behaviours::SCRIPTS.iter().find(|(called, _)| *called == name) {
        let version = shipped_meta(app, name).map(|meta| meta.version);
        return Ok(json!({ "name": name, "version": version, "written": "javascript", "source": text }));
    }
    if let Ok(found) = behaviour::Behaviours::find(&behaviours::shipped(), name, None) {
        let meta = found.meta();
        return Ok(json!({
            "name": name, "version": meta.version, "written": "rust", "source": modules::forked::start(meta, brand::CLI),
            "says": format!(
                "`{name}` ships written in Rust, so there is no JavaScript of it to copy: this is what it says of \
                 itself, exactly, as the start of one of your own, whose `next` is yours to write from its \
                 interface and its cases; `{}` and `{}` ship as JavaScript, to read as a model",
                MODELS[0], MODELS[1]
            ),
            "models": MODELS,
        }));
    }
    let text = app.behaviours.source(name, None)?;
    let version = app.engine.behaviour_meta(name).map(|meta| meta.version);
    Ok(json!({ "name": name, "version": version, "written": "javascript", "source": text }))
}

/// Takes away what a project (or, with none said, the factory) runs of its
/// own under a name: what begins there from now on finds what ships.
async fn removed(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
    Query(asked): Query<For>,
) -> ApiResult<Json<Value>> {
    who.require("blueprints:run")?;
    if let Some(project) = asked.of() {
        app.studio.projects.get(project).await?;
    }
    let was = app.behaviours.remove(asked.of(), &name, &who).await?;
    let now = match asked.of() {
        Some(project) => finds(&app, project, &name),
        None => {
            app.engine.behaviour_meta(&name).map_or(Value::Null, |meta| json!({ "version": meta.version }))
        }
    };
    Ok(Json(json!({ "name": name, "project": asked.of(), "was": was, "finds": now })))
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
    #[serde(default)]
    project: Option<String>,
}

async fn current(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
    Json(asked): Json<Current>,
) -> ApiResult<Json<Value>> {
    who.require("blueprints:run")?;
    let project = asked.project.as_deref().filter(|project| !project.is_empty());
    if let Some(project) = project {
        app.studio.projects.get(project).await?;
    }
    app.behaviours.make_current_in(project, &name, &asked.version, &who).await?;
    Ok(Json(json!({ "name": name, "current": asked.version, "project": project })))
}

#[derive(Deserialize)]
struct Tried {
    #[serde(default)]
    view: Value,
    #[serde(default)]
    version: Option<String>,
    /// The project whose behaviour of the name is asked.
    #[serde(default)]
    project: Option<String>,
}

/// Asks a behaviour once with a view: its answer and whether it is read,
/// or why its asking failed. Nothing is done of it. Any behaviour may be
/// asked, one that ships among them, so that one of somebody's own can be
/// set beside it on the same view.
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
    let project = asked.project.as_deref().filter(|project| !project.is_empty());
    let found =
        app.engine.behaviour_found(project, &name, asked.version.as_deref()).map_err(Error::not_found)?;
    Ok(Json(modules::kept::asked(found, &view).await?))
}

/// Applies again, by hand, every instance of `name` that stands in a
/// project and runs another version than what its name finds there now:
/// each takes what begins there under the name (the project's own loaded
/// since, or what ships once that is taken away), as `apply --instance
/// <id> --take` does one. What is started for one piece of work, and so
/// ends with it, is left with what it began with.
async fn take(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    who.require("blueprints:run")?;
    app.studio.projects.get(&project).await?;
    let found = app.engine.behaviour_found(Some(&project), &name, None).map_err(Error::not_found)?;
    let now = behaviour::named(&name, &found.meta().version);
    let filter = InstanceFilter {
        project: Some(project.clone()),
        live_only: true,
        limit: READ,
        ..InstanceFilter::default()
    };
    let mut took = Vec::new();
    for one in app.engine.instances(filter).await? {
        let Some((of, version)) = behaviour::of_source(&one.source) else { continue };
        if of != name || behaviour::named(of, version) == now {
            continue;
        }
        let stands = app.engine.behaviour_meta(&one.source).is_some_and(|meta| !meta.hears.is_empty());
        if !stands {
            continue;
        }
        let applied = app.engine.apply_again(&one.id, who.clone(), false, true).await?;
        took.push(json!({ "id": one.id, "key": one.key, "was": version, "took": applied.took, "changed": applied.changed }));
    }
    Ok(Json(json!({ "project": project, "name": name, "version": found.meta().version, "instances": took })))
}

/// How many of a project's instances are read for its behaviours, and how
/// many of its runs: as many as a list of one project's hands out at most.
const READ: usize = 500;

/// How many runs are handed with each behaviour: the latest, each opened
/// on its own page.
const RUNS: usize = 5;

/// What a behaviour of `name` is written in, and where it is from: what
/// ships in Rust or in JavaScript, what a package brought (JavaScript),
/// what the factory keeps, or what a project keeps of its own, as it was
/// loaded. `version`, where said, is the version asked of: one somebody
/// loaded under the name of one that ships is theirs, and not the program's.
fn written(
    app: &App,
    shipped: &behaviour::Shipped,
    project: &str,
    name: &str,
    version: Option<&str>,
) -> (&'static str, &'static str) {
    let loaded = version.is_some_and(|version| app.behaviours.keeps(name, version));
    if !loaded {
        if behaviours::SCRIPTS.iter().any(|(called, _)| *called == name) {
            return ("javascript", "program");
        }
        if behaviour::Behaviours::find(shipped, name, None).is_ok() {
            return ("rust", "program");
        }
        if name.contains('/') {
            return ("javascript", "package");
        }
    }
    let row = version.and_then(|version| {
        app.behaviours.versions(name).ok()?.into_iter().find(|one| one["version"] == version)
    });
    let row = row.or_else(|| app.behaviours.list().into_iter().find(|one| one["name"] == name));
    let kind = row.as_ref().and_then(|one| one["kind"].as_str()).unwrap_or("script");
    let written = match kind {
        "typescript" => "typescript",
        "module" => "webassembly",
        _ => "javascript",
    };
    let own = version.is_some_and(|version| from_of(app, project, name, version) == "project");
    (written, if own { "project" } else { "factory" })
}

/// The behaviours a project runs: each whose instances are the project's,
/// by its name, with the version its newest instance runs, what it is
/// written in and where it is from, what it says of itself (its settings
/// among it), each of its instances there with its version, live ones
/// first, and its latest runs; and what begins there under the name now
/// (`finds`), which is the project's own where it has one loaded since.
/// One the project has its own of and nothing runs yet is listed too. A
/// text's instance is no behaviour's, and is not listed: how many are
/// running is said (`texts`).
async fn ran(State(app): State<App>, Auth(who): Auth, Path(project): Path<String>) -> ApiResult<Json<Value>> {
    who.require("blueprints:read")?;
    app.studio.projects.get(&project).await?;
    let filter = InstanceFilter { project: Some(project.clone()), limit: READ, ..InstanceFilter::default() };
    let instances = app.engine.instances(filter).await?;
    let mut by_name: BTreeMap<String, Vec<runs::InstanceInfo>> = BTreeMap::new();
    for own in app.behaviours.list_own(&project) {
        if let Some(name) = own["name"].as_str() {
            by_name.entry(name.to_string()).or_default();
        }
    }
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
        let finds = finds(&app, &project, &name);
        let version = match instances.first() {
            Some(newest) => behaviour::of_source(&newest.source).map(|(_, version)| version.to_string()),
            None => finds["version"].as_str().map(str::to_string),
        };
        let meta = match instances.first() {
            Some(newest) => app.engine.behaviour_meta(&newest.source),
            None => {
                app.engine.behaviour_found(Some(&project), &name, None).ok().map(|found| found.meta().clone())
            }
        };
        let ids: Vec<&str> = instances.iter().map(|one| one.id.as_str()).collect();
        let mine =
            recent.iter().filter(|run| ids.contains(&run.instance.as_str())).take(RUNS).cloned().collect();
        let runs = crate::handed::runs(&app, &who, mine).await;
        let (written_in, from) = written(&app, &shipped, &project, &name, version.as_deref());
        let live = instances.iter().filter(|one| one.status.is_live()).count();
        let each: Vec<Value> = instances
            .iter()
            .map(|one| {
                let version = behaviour::of_source(&one.source).map(|(_, version)| version.to_string());
                let from = version
                    .as_deref()
                    .map(|version| written(&app, &shipped, &project, &name, Some(version)).1);
                json!({
                    "id": one.id, "key": one.key, "status": one.status, "params": one.params,
                    "updated": one.updated, "version": version, "from": from,
                })
            })
            .collect();
        listed.push(json!({
            "name": name,
            "version": version,
            "written": written_in,
            "from": from,
            "finds": finds,
            "meta": meta.as_ref().map(shown),
            "live": live,
            "instances": each,
            "runs": runs,
        }));
    }
    Ok(Json(json!({ "project": project, "blueprints": listed, "texts": texts })))
}
