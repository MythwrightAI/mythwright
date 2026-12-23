//! A package as `POST /api/packages` is given it, beside one that came with
//! the program (taken by its name): its manifest's text and the files of
//! its folder (`source`, `files`), or an archive of its folder (`archive`,
//! its bytes in base64), each with where it was (`path`) and the SHA-256
//! it is to have (`sha256`). An archive is refused without one; a folder's
//! is checked where it is given. And an installed package as it is listed,
//! with where it came from.

use std::collections::BTreeMap;

use agents::origin::{self, Given};
use axum::{
    Json,
    extract::{Path, State},
};
use base64::Engine;
use kernel::{Error, Principal};
use serde_json::{Value, json};

use super::{required, text};
use crate::http::ApiResult;
use crate::state::{App, Auth};

/// What an archive sent may come to in a body, in base64, with room for the rest.
pub const MOST_BODY: usize = agents::archived::MOST_SENT / 3 * 4 + 64 * 1024;

/// The manifest, the files beside it and where they came from, of a package
/// given by its text or as an archive; one whose SHA-256 is not the one it
/// was given with is refused, and so is an archive given none.
pub fn given(body: &Value) -> Result<(String, BTreeMap<String, String>, Given), Error> {
    let path = text(body, "path").map(str::to_string);
    let sha256 = text(body, "sha256");
    if let Some(archive) = text(body, "archive") {
        let bytes = base64::engine::general_purpose::STANDARD.decode(archive.trim()).map_err(|_| {
            Error::invalid("`archive` is the archive's bytes in base64, and this is not base64")
        })?;
        let Some(sha256) = sha256 else {
            return Err(Error::invalid(format!(
                "an archive is installed with its SHA-256 (`{} package add <archive> --sha256 <hex>`), as \
                 whoever made it published it, so that one changed on the way is refused; nothing was installed",
                brand::CLI
            )));
        };
        let actual = origin::sha256(&bytes);
        origin::matches("archive", Some(sha256), &actual).map_err(Error::invalid)?;
        let unpacked = agents::archived::unpack(&bytes)
            .map_err(|why| Error::invalid(format!("{why}; nothing was installed")))?;
        let given = Given { from: "archive".into(), path, archive: Some(actual) };
        return Ok((unpacked.manifest, unpacked.beside, given));
    }
    let source = required(body, "source")?.to_string();
    // The files of the package's folder beside its manifest, by where
    // each is in it: what its manifest names is kept.
    let beside: BTreeMap<String, String> =
        serde_json::from_value(body.get("files").cloned().unwrap_or_else(|| json!({})))
            .map_err(|_| Error::invalid("`files` is each file's place in the package and its text"))?;
    origin::matches("package", sha256, &origin::files(&source, &beside)).map_err(Error::invalid)?;
    let from = match text(body, "from") {
        Some(from @ ("folder" | "file")) => from.to_string(),
        Some(other) => {
            return Err(Error::invalid(format!(
                "`from` says where a package's text came from, `folder` or `file`, not `{other}`"
            )));
        }
        None if path.is_some() => "folder".into(),
        None => "text".into(),
    };
    Ok((source, beside, Given { from, path, archive: None }))
}

/// An installed package as it is listed, with where it came from (none for one installed before that was kept).
pub fn listed(app: &App, extension: &agents::Extension) -> Value {
    let mut info = extension.listed();
    info["origin"] =
        app.agents.origin(&extension.name).map_or(Value::Null, |kept| kept.listed(&extension.source));
    info
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub struct Inspect {
    pub whole: bool,
    check: bool,
    name: Option<String>,
    project: Option<String>,
}

pub async fn change(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let key = required(&body, "setting")?;
    let scope = |key: &str| body.get(key).filter(|v| !v.is_null()).map(|_| required(&body, key)).transpose();
    Ok(Json(
        app.agents
            .switch_extension(
                &name,
                key,
                required(&body, "value")?,
                scope("project")?,
                scope("workspace")?,
                &who,
            )
            .await?,
    ))
}

fn needs(app: &App, ext: &agents::Extension, who: &Principal, project: Option<&str>) -> Vec<Value> {
    let mut checks = Vec::new();
    let mut add = |ok: Option<bool>, sentence: String| checks.push(json!({"ok":ok,"sentence":sentence}));
    if !ext.program.is_empty() {
        let here = ext.available();
        let status = if here { "is here" } else { "was not found" };
        add(Some(here), format!("Program `{}` {status}.", ext.program));
    }
    if let Some(wanted) = &ext.versioned.program {
        let version = brand::VERSION;
        let met = kernel::versions::wanted(wanted)
            .is_ok_and(|rule| kernel::versions::version(version).is_ok_and(|v| rule.meets(&v)));
        add(Some(met), format!("Needs {} {wanted}, running {version}.", brand::DISPLAY));
    }
    for (name, wanted) in &ext.versioned.packages {
        let installed = app.agents.extension(name);
        let have = installed.as_ref().and_then(|e| e.versioned.version.as_deref());
        let met = installed.is_some()
            && kernel::versions::wanted(wanted).is_ok_and(|rule| {
                rule.all.is_empty()
                    || have.and_then(|v| kernel::versions::version(v).ok()).is_some_and(|v| rule.meets(&v))
            });
        let on = app.agents.check_extension(name, "enabled", project).is_ok();
        let status = if installed.is_none() {
            "missing"
        } else if !on {
            "off"
        } else {
            have.unwrap_or("installed")
        };
        add(Some(met && on), format!("Needs extension `{name}` {wanted}, found {status}."));
    }
    if let Some(runs) = &ext.runs {
        for runner in &runs.runners {
            match ran::ready(runner, &runs.gpu) {
                Ok(()) => add(Some(true), format!("Runner `{}` is here.", runner.name)),
                Err(why) => add(Some(false), why),
            }
        }
    }
    if ext.agent {
        let held = who.can("admin")
            && app.agents.signins(who).is_ok_and(|all| all.iter().any(|one| one.package == ext.name));
        let files = app.agents.signin_files(ext);
        if held {
            add(Some(true), "The factory holds a sign-in. Its validity is unverified.".into());
        }
        if files.is_empty() && !held {
            add(None, "Sign-in status is unknown without asking the program.".into());
        }
        for (path, here) in files {
            let state = if here { "is present, validity unverified" } else { "is missing" };
            add(if held && !here { None } else { Some(here) }, format!("Sign-in `{path}` {state}."));
        }
    }
    if checks.is_empty() {
        checks.push(json!({"ok":true,"sentence":"No external requirements are declared."}));
    }
    checks
}

/// Read the sandboxed metadata without applying a blueprint or putting
/// the candidate into the registry of installed versions.
fn reach(ext: &agents::Extension) -> Value {
    use behaviour::Loads;
    let mut reach = ext.reach();
    let loader = modules::Loader::new();
    let mut blueprints = BTreeMap::new();
    for (name, source) in &ext.behaviours {
        let access = match loader.load(behaviour::Kind::Script, source) {
            Ok(script) => {
                let meta = script.meta();
                json!({"holds":meta.holds,"requires":meta.requires,"actions":meta.does})
            }
            Err(why) => json!({"error":why}),
        };
        blueprints.insert(name, access);
    }
    reach["blueprints"] = json!(blueprints);
    reach
}

fn changes(ext: &agents::Extension, came: &agents::Extension, was: &Value) -> Value {
    let now = reach(came);
    let mut changes = Vec::new();
    for key in [
        "permissions",
        "variables",
        "wall",
        "signin",
        "commands",
        "modes",
        "program",
        "actions",
        "views",
        "runners",
        "blueprints",
    ] {
        if was[key] != now[key] {
            changes.push(json!({"field":key,"before":was[key],"after":now[key]}));
        }
    }
    let files = ext
        .files
        .keys()
        .chain(came.files.keys())
        .filter(|key| ext.files.get(*key) != came.files.get(*key))
        .collect::<std::collections::BTreeSet<_>>();
    json!({"reach":changes,"version":came.versioned.version,"files":files})
}

pub async fn inspect(app: &App, who: &Principal, query: Inspect) -> ApiResult<Json<Value>> {
    let project = query.project.as_deref();
    if let Some(p) = project {
        who.require("projects:read")?;
        if !who.opens(p) {
            return Err(Error::not_found("No such project.").into());
        }
        app.studio.projects.get(p).await?;
    }
    // A local readiness check never loads a candidate or reads a project's tables.
    if query.check
        && let Some(name) = query.name.as_deref()
    {
        let ext = app
            .agents
            .extension(name)
            .ok_or_else(|| Error::not_found(format!("No extension called `{name}` is installed.")))?;
        return Ok(Json(json!({"needs":needs(app,&ext,who,project)})));
    }
    let came = app.agents.came_all();
    let behind = app.agents.behind_among(&came);
    let mut packages = Vec::new();
    for ext in app.agents.extensions() {
        if query.name.as_ref().is_some_and(|n| n != &ext.name) {
            continue;
        }
        let mut row = listed(app, &ext);
        row["settings"] = app.agents.extension_settings(&ext, project);
        row["enabled"] = row["settings"]["enabled"].clone();
        row["project"] = json!(project);
        row["reach"] = reach(&ext);
        row["views"] = json!(ext.shows.as_ref().map(|s| &s.parts).into_iter().flatten().collect::<Vec<_>>());
        let checks = needs(app, &ext, who, project);
        let mut attention = Vec::new();
        row["behind"] = json!(behind.contains_key(&ext.name));
        if let Some(diff) = behind.get(&ext.name)
            && let Some(new) = came.get(&ext.name)
        {
            row["differs"] = diff.to_json();
            row["changes"] = changes(&ext, new, &row["reach"]);
            let version = |e: &agents::Extension| {
                e.versioned.version.as_deref().and_then(|v| kernel::versions::version(v).ok())
            };
            attention.push(if matches!((version(&ext),version(new)),(Some(old),Some(now)) if now>old) {
                "newer version bundled"
            } else {
                "bundled copy differs"
            });
        }
        if checks.iter().any(|c| c["ok"] == false) {
            attention.push(if !ext.available() {
                "program missing"
            } else if checks
                .iter()
                .any(|c| c["ok"] == false && c["sentence"].as_str().is_some_and(|s| s.starts_with("Sign-in")))
            {
                "sign-in missing"
            } else {
                "requirements unmet"
            });
        }
        row["attention"] = json!(attention);
        row["needs"] = json!(checks);
        if query.name.is_some() {
            row["uses"] = uses(app, who, &ext, project).await?;
        }
        packages.push(row);
    }
    packages.sort_by_key(|row| row["attention"].as_array().is_none_or(Vec::is_empty));
    if let Some(name) = query.name {
        return packages
            .pop()
            .map(Json)
            .ok_or_else(|| Error::not_found(format!("No extension called `{name}` is installed.")).into());
    }
    let offered: Vec<_> =
        came.values().filter(|e| app.agents.extension(&e.name).is_none()).map(|e| e.listed()).collect();
    Ok(Json(json!({"packages":packages,"offered":offered})))
}

async fn uses(
    app: &App,
    who: &Principal,
    ext: &agents::Extension,
    scope: Option<&str>,
) -> kernel::Result<Value> {
    let mut projects = std::collections::BTreeSet::new();
    let mut slots = Vec::new();
    let mut triggers = Vec::new();
    for slot in app.agents.slots().await? {
        if slot.adapter == ext.name
            && slot.shown_to(who)
            && (scope.is_none() || slot.project.as_deref() == scope)
        {
            projects.extend(slot.project.clone());
            slots.push(json!({"name":slot.name,"project":slot.project,"active":slot.active,"permission":slot.permission_mode,"scopes":slot.scopes,"enabled":app.agents.check_extension(&slot.adapter,"agent",slot.project.as_deref()).is_ok()}));
        }
    }
    let visible = |id: &str| who.opens(id) && scope.is_none_or(|p| p == id);
    if !ext.behaviours.is_empty() && who.can("blueprints:read") {
        for (project, name) in app.engine.in_use().await? {
            if visible(&project) && ext.behaviours.contains_key(&name) {
                projects.insert(project);
            }
        }
        for project in app.studio.projects.list().await?.into_iter().filter(|p| visible(&p.id)) {
            let Ok(table) = app.studio.records.readable_table(&project.id, "triggers", who).await else {
                continue;
            };
            let mut rows = app.studio.collections.records(&table).await?;
            rows.retain(|row| table.may_read_row(&row.id, &row.data, who).is_ok());
            app.studio.collections.withheld(&table, &mut rows, who).await?;
            for row in rows {
                let data = Value::Object(row.data);
                if let Some(name) = settings::printed::pipeline_of(&data)
                    && ext.behaviours.contains_key(name)
                {
                    projects.insert(project.id.clone());
                    triggers.push(json!({"project":project.id,"id":row.id,"blueprint":name}));
                }
            }
        }
    }
    Ok(json!({"agents":slots,"projects":projects,"triggers":triggers}))
}
