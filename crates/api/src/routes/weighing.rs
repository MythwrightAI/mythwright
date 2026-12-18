//! Storage (card 1629, `weighed`, decision 0053): what each project takes on disk in the owner's words, each part
//! of it, and when it was counted; counted again when somebody asks; and the factory's settings of its counts.
//!
//! Who reads what: a project's figures go to whoever opens it and reads projects (decision 0012), what of it is
//! kept from some readers (a private table's, a folder a table keeps private, a channel kept to its members) said
//! once as "kept from you" to anybody who does not manage the factory. The factory's own part and the machine's
//! disks are said only to whoever manages the factory, until the owner says otherwise. Nothing here frees anything.

use std::collections::BTreeMap;
use std::path::PathBuf;

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::storage::{Count, Line, Part, Tally};
use kernel::{Error, Principal};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/storage", get(said))
        .route("/storage/count", post(count))
        .route("/storage/settings", get(settings).put(set))
}

#[derive(Deserialize, Default)]
struct Of {
    project: Option<String>,
}

/// What the last count found, as `who` may read it; of one project where one is named.
async fn said(State(app): State<App>, Auth(who): Auth, Query(of): Query<Of>) -> ApiResult<Json<Value>> {
    Ok(Json(answer(&app, &who, of.project.as_deref()).await?))
}

#[derive(Deserialize, Default)]
struct Asked {
    /// `false`: answered at once, the count told by `storage.counted` when it ends.
    wait: Option<bool>,
    project: Option<String>,
}

/// Counts again, whole, and answers as `GET /api/storage` does; within the floor of the last, the last.
async fn count(State(app): State<App>, Auth(who): Auth, body: Option<Json<Asked>>) -> ApiResult<Response> {
    who.require("projects:read")?;
    let asked = body.map(|Json(asked)| asked).unwrap_or_default();
    if let Some(project) = asked.project.as_deref() {
        opened(&app, &who, project).await?;
    }
    // A walk goes on to its end whoever stays for it: not waiting only says so, where one walks.
    let begun = app.weighed.begin(&who).await?;
    if asked.wait == Some(false) && matches!(begun, weighed::Begun::Walking(_)) {
        return Ok((StatusCode::ACCEPTED, Json(json!({ "counting": true }))).into_response());
    }
    let counted = begun.counted(&who).await?;
    // The answer is the count this ask was answered by, never one another ask kept since.
    let mut answered = answer_with(&app, &who, asked.project.as_deref(), Some(counted.count)).await?;
    answered["walked"] = json!(counted.walked);
    Ok(Json(answered).into_response())
}

/// The settings of the counts, each with its default.
async fn settings(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    Ok(Json(settings_said(&app.weighed.settings().await)))
}

#[derive(Deserialize)]
struct Setting {
    built: Option<Vec<String>>,
    fresh_minutes: Option<u64>,
    floor_seconds: Option<u64>,
}

async fn set(
    State(app): State<App>,
    Auth(who): Auth,
    Json(setting): Json<Setting>,
) -> ApiResult<Json<Value>> {
    let now = app.weighed.set(&who, setting.built, setting.fresh_minutes, setting.floor_seconds).await?;
    Ok(Json(settings_said(&now)))
}

fn settings_said(settings: &kernel::storage::Settings) -> Value {
    let usual = kernel::storage::Settings::default();
    json!({
        "built": settings.built, "fresh_minutes": settings.fresh_minutes, "floor_seconds": settings.floor_seconds,
        "usual": { "built": usual.built, "fresh_minutes": usual.fresh_minutes, "floor_seconds": usual.floor_seconds },
    })
}

/// A project `who` opens, or one that is not there for them.
async fn opened(app: &App, who: &Principal, project: &str) -> kernel::Result<projects::Project> {
    let found = app.studio.projects.list().await?.into_iter().find(|one| one.id == project);
    match found.filter(|one| who.opens(&one.id)) {
        Some(found) => Ok(found),
        None => Err(Error::not_found(format!("there is no project `{project}`"))),
    }
}

async fn answer(app: &App, who: &Principal, project: Option<&str>) -> kernel::Result<Value> {
    answer_with(app, who, project, None).await
}

/// The answer, of `given` where a count was just answered, else of the last kept.
async fn answer_with(
    app: &App,
    who: &Principal,
    project: Option<&str>,
    given: Option<Count>,
) -> kernel::Result<Value> {
    who.require("projects:read")?;
    let listed: Vec<projects::Project> = match project {
        Some(project) => vec![opened(app, who, project).await?],
        None => app.studio.projects.list().await?.into_iter().filter(|one| who.opens(&one.id)).collect(),
    };
    let settings = app.weighed.settings().await;
    // Which projects work ran in since, said now, as the figures are read: nothing is asked as a run ends.
    app.weighed.settle().await;
    // A count by other names of build output than the factory's now is no count of what it says.
    let counted = match given {
        Some(given) => Some(given),
        None => app.weighed.last().await,
    };
    let other_names = counted.as_ref().is_some_and(|count| count.built != settings.built);
    let last = counted.filter(|_| !other_names);
    // What is kept from some readers now, where the reader does not read everything anyway.
    // Where that cannot be said now, every project's detail is held: nothing of it is shown as it was.
    let now = match who.can("admin") {
        true => None,
        false => Some(app.weighed.restrictions_now().await.ok()),
    };
    let projects: Vec<Value> =
        listed.iter().map(|one| project_said(app, who, one, last.as_ref(), now.as_ref())).collect();
    let mut answered = json!({
        "counted": last.as_ref().map(|count| json!({ "began": count.began, "ended": count.ended, "took_ms": count.took_ms })),
        "projects": projects,
        "settings": settings_said(&settings),
    });
    let cli = brand::CLI;
    // The last try, where it came to no count after the last one: that it was tried, when and why, never that
    // nothing was; what it could not read only to whoever manages the factory, whose machine's folders those are.
    let failed = app.weighed.tried().await.filter(|tried| tried["whole"] == false);
    if let Some(tried) = &failed {
        let at = kernel::storage::ago(app.journal.now_ms(), tried["ended"].as_i64().unwrap_or(0));
        let whose = match who.can("admin") {
            true => "`tried` says what, and the figures wait on it".to_string(),
            false => "the figures wait on something only whoever manages the factory can mend".to_string(),
        };
        let figures = match &last {
            Some(last) => format!(
                "these are from the count before it, {}",
                kernel::storage::ago(app.journal.now_ms(), last.ended)
            ),
            None => "no project has figures until a count reads everything".to_string(),
        };
        answered["said"] = json!(format!("a count was tried {at} and {}: {whose}; {figures}", reason(tried)));
    } else if other_names {
        answered["said"] = json!(format!(
            "the last count took other names as build output than the factory does now: `{cli} storage count` counts again"
        ));
    } else if last.is_none() {
        answered["said"] = json!(format!("nothing has been counted yet: `{cli} storage count` counts it"));
    }
    if let Some(mut tried) = failed {
        if !who.can("admin")
            && let Some(tried) = tried.as_object_mut()
        {
            tried.remove("unread");
            tried.remove("detail");
        }
        answered["tried"] = tried;
    }
    if who.can("admin") && project.is_none() {
        if let Some(count) = &last {
            answered["factory"] =
                lines_said(&count.factory.lines.iter().map(|(l, t)| (*l, *t)).collect::<Vec<_>>());
        }
        answered["disks"] = disks(app, &listed, last.as_ref());
    }
    Ok(answered)
}

/// Why a try came to no count, in words that name no folder.
fn reason(tried: &Value) -> String {
    if tried["detail"].is_string() {
        return "failed inside the factory, not for the disk".to_string();
    }
    match tried["unread"].as_array().map(Vec::len) {
        Some(0) | None => "came to no count".to_string(),
        Some(1) => "could not read everything (1 folder could not be read)".to_string(),
        Some(many) => format!("could not read everything ({many} folders could not be read)"),
    }
}

/// One project as `who` may read it; `now`, what is kept from some readers now, where `who` does not read all.
fn project_said(
    app: &App,
    who: &Principal,
    project: &projects::Project,
    last: Option<&Count>,
    now: Option<&Option<std::collections::HashMap<String, u64>>>,
) -> Value {
    // The figures of this very project: made when it was, with its folder where it is.
    let figures = last.and_then(|count| Some((count, count.projects.get(&project.id)?)));
    let Some((count, weighed)) = figures.filter(|(_, weighed)| weighed.is_of(project.created, &project.path))
    else {
        return json!({
            "id": project.id, "name": project.name, "counted": false,
            "said": "not counted yet: it was made, or its folder moved, after the last count",
        });
    };
    // Kept from some readers otherwise since the count: its detail waits for the next, its whole is as it was.
    let otherwise = |now: &Option<std::collections::HashMap<String, u64>>| match now {
        Some(now) => now.get(&project.id).copied().unwrap_or_default() != weighed.restricted,
        None => true,
    };
    if now.is_some_and(otherwise) {
        let whole = weighed.whole();
        return json!({
            "id": project.id, "name": project.name, "counted": true,
            "bytes": whole.bytes, "files": whole.files,
            "changed": app.weighed.changed(&project.id, count),
            "parts": Part::ALL.iter().map(|part| json!({ "part": part, "says": part.says(), "lines": [] })).collect::<Vec<_>>(),
            "held": "what some readers may read changed since the count: its detail waits for the next count",
        });
    }
    let (lines, kept) = weighed::as_read(weighed, who);
    let mut parts: BTreeMap<Part, Vec<(Line, Tally)>> = BTreeMap::new();
    for (line, tally) in lines {
        if let Some(part) = line.part() {
            parts.entry(part).or_default().push((line, tally));
        }
    }
    let mut whole = Tally::default();
    let parts: Vec<Value> = Part::ALL
        .iter()
        .map(|part| {
            let lines = parts.remove(part).unwrap_or_default();
            let said = lines_said(&lines);
            whole.and(Tally { bytes: said["bytes"].as_u64().unwrap_or(0), files: said["files"].as_u64().unwrap_or(0) });
            json!({ "part": part, "says": part.says(), "bytes": said["bytes"], "files": said["files"], "lines": said["lines"] })
        })
        .collect();
    if let Some(kept) = kept.as_object() {
        whole.and(Tally {
            bytes: kept["bytes"].as_u64().unwrap_or(0),
            files: kept["files"].as_u64().unwrap_or(0),
        });
    }
    let mut said = json!({
        "id": project.id, "name": project.name, "counted": true,
        "bytes": whole.bytes, "files": whole.files,
        "changed": app.weighed.changed(&project.id, count),
        "parts": parts, "kept": kept,
    });
    if weighed.records_with_the_factory {
        said["records"] = json!(RECORDS_WITH_THE_FACTORY);
    }
    said
}

/// What is said of a project whose records are in the factory's own journal: its share of it cannot be told apart.
const RECORDS_WITH_THE_FACTORY: &str = "its records, pages and what happened are kept in the factory's own \
                                        journal, and counted with the factory's own part";

/// Lines, each with what it holds, and their sum.
fn lines_said(lines: &[(Line, Tally)]) -> Value {
    let mut whole = Tally::default();
    let said: Vec<Value> = lines
        .iter()
        .map(|(line, tally)| {
            whole.and(*tally);
            json!({ "line": line, "says": line.says(), "bytes": tally.bytes, "files": tally.files })
        })
        .collect();
    json!({ "bytes": whole.bytes, "files": whole.files, "lines": said })
}

/// Each disk the factory is on, as the system says it now, with what the last count found of the factory on it.
fn disks(app: &App, listed: &[projects::Project], last: Option<&Count>) -> Value {
    let mut folders: Vec<PathBuf> = vec![app.place.data.clone()];
    folders.extend(listed.iter().map(|one| PathBuf::from(&one.path)));
    let mut seen = Vec::new();
    let mut said = Vec::new();
    for (_, room) in hosting::rooms(&folders) {
        if seen.contains(&room.mount) {
            continue;
        }
        seen.push(room.mount.clone());
        let ours = last.and_then(|count| count.disks.get(&room.mount)).copied();
        said.push(json!({ "mount": room.mount, "total": room.total, "free": room.free, "factory": ours }));
    }
    json!(said)
}
