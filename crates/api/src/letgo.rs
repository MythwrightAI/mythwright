//! How long the detail of runs' steps is kept, and where their output is
//! written: two settings of the factory, said by its owner here and kept
//! by the journal (`journal::letgo`); and what is older than that let go
//! of, by the runner (`runner::letgo`), as the daemon starts, once an
//! hour, and when the owner says how long. What comparisons count from
//! is asked of them and handed in, since the runner knows none.

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use kernel::{Error, Result};
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

/// How often what is older than the factory keeps is looked for.
const EVERY: std::time::Duration = std::time::Duration::from_secs(3600);

pub fn routes() -> Router<App> {
    Router::new()
        .route("/system/logs", get(said).post(say))
        .route("/projects/{project}/runs-whole", get(project_said).post(project_say))
        .route("/projects/{project}/runs-deleted", get(project_said).post(project_deleted))
}

/// Lets go of what is older than the factory keeps, as it starts and
/// then once an hour, by its clock. One that cannot is said once.
pub(crate) async fn keep(app: App) {
    let mut told = false;
    loop {
        if let Err(err) = pass(&app).await
            && !told
        {
            told = true;
            let effect = "what runs' steps printed is kept however old it is";
            let data = json!({ "what": "letting old logs go", "reason": err.message, "effect": effect });
            let _ = app.journal.emit("system.degraded", kernel::Source::actor("system"), data).await;
        }
        app.journal.clock().sleep(EVERY).await;
    }
}

async fn pass(app: &App) -> Result<Option<runner::letgo::LetGo>> {
    let counted = app.comparisons.counted_from(runner::letgo::TOPICS).await;
    app.engine.let_logs_go(&counted).await
}

/// The settings as they are said to the owner.
async fn shown(app: &App) -> Value {
    let (kept, written) = (app.engine.logs_kept().await, app.engine.logs_written().await);
    let usual = app.place.data.join("logs").to_string_lossy().into_owned();
    let (received, stuck_after, runs_whole) = (kept.received(), kept.stuck_after(), kept.runs_whole());
    let deleting_from = runs::archive::deleted::deleting_from(&app.journal).await.ok().flatten();
    let runs_deleted = kept.runs_deleted();
    // Who said last, of either.
    let (by, at) = match written.at > kept.at {
        true => (written.by, written.at),
        false => (kept.by, kept.at),
    };
    json!({
        "days": kept.days, "went": kept.went, "folder": written.folder, "before": written.before,
        "received_kept": received, "received_usual": journal::letgo::RECEIVED_KEPT,
        "stuck_after": stuck_after, "stuck_after_usual": journal::letgo::STUCK_AFTER,
        "runs_whole": runs_whole, "runs_whole_usual": journal::letgo::RUNS_WHOLE,
        "runs_deleted": runs_deleted, "runs_deleted_usual": journal::letgo::RUNS_DELETED,
        "deleting_from": deleting_from,
        "usual": usual, "by": by, "at": at,
    })
}

async fn said(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("admin")?;
    Ok(Json(shown(&app).await))
}

/// `{ "days": N | "always", "folder": "<folder>" | "usual",
/// "received_kept": N | "usual" }`, each only where it is to change. Said
/// how long, what is older is let go of at once, and the answer says what
/// went. Said how many bytes of what each step was handed are kept, the
/// steps that end from now keep so many. `"stuck_after": N | "usual"`:
/// how many times its usual time a step may take before it is stuck.
async fn say(State(app): State<App>, Auth(who): Auth, Json(asked): Json<Value>) -> ApiResult<Json<Value>> {
    // Before anything is read of what was asked: whose this is to change.
    who.require("admin")?;
    let days = match asked.get("days") {
        None => None,
        Some(Value::String(always)) if always == "always" => Some(None),
        Some(Value::Number(days)) => {
            Some(Some(days.as_u64().map_or(0, |days| days.min(u32::MAX.into()) as u32)))
        }
        Some(_) => return Err(Error::invalid("`days` is a number of days, or `always`").into()),
    };
    let folder = match asked.get("folder") {
        None => None,
        Some(Value::String(usual)) if usual == "usual" => Some(None),
        Some(Value::String(folder)) => Some(Some(folder.as_str())),
        Some(_) => return Err(Error::invalid("`folder` is a folder, said whole, or `usual`").into()),
    };
    let received = match asked.get("received_kept") {
        None => None,
        Some(Value::String(usual)) if usual == "usual" => Some(None),
        Some(Value::Number(bytes)) if bytes.as_u64().is_some() => {
            Some(Some(bytes.as_u64().map_or(0, |bytes| usize::try_from(bytes).unwrap_or(usize::MAX))))
        }
        Some(_) => {
            return Err(Error::invalid("`received_kept` is a number of bytes, 0 for none, or `usual`").into());
        }
    };
    let stuck = match asked.get("stuck_after") {
        None => None,
        Some(Value::String(usual)) if usual == "usual" => Some(None),
        Some(Value::Number(times)) if times.as_u64().is_some() => {
            Some(Some(times.as_u64().map_or(0, |times| u32::try_from(times).unwrap_or(u32::MAX))))
        }
        Some(_) => return Err(Error::invalid("`stuck_after` is a whole number of times, or `usual`").into()),
    };
    let whole = match asked.get("runs_whole") {
        None => None,
        Some(Value::String(said)) if said == "usual" => Some(None),
        Some(Value::String(said)) if said == "always" => Some(Some(0)),
        Some(Value::Number(days)) if days.as_u64().is_some_and(|days| days > 0) => {
            Some(Some(days.as_u64().map_or(0, |days| u32::try_from(days).unwrap_or(u32::MAX))))
        }
        Some(_) => {
            return Err(
                Error::invalid("`runs_whole` is a number of days, 1 at least, `always` or `usual`").into()
            );
        }
    };
    let deleted = match asked.get("runs_deleted") {
        None => None,
        Some(Value::String(said)) if said == "usual" => Some(None),
        Some(Value::String(said)) if said == "never" => Some(Some(0)),
        Some(Value::Number(days)) if days.as_u64().is_some_and(|days| days > 0) => {
            Some(Some(days.as_u64().map_or(0, |days| u32::try_from(days).unwrap_or(u32::MAX))))
        }
        Some(_) => {
            return Err(
                Error::invalid("`runs_deleted` is a number of days, 1 at least, `never` or `usual`").into()
            );
        }
    };
    // The longer first, so that each is said beside a span it is checked against.
    if let (Some(days), Some(deleted)) = (whole, deleted) {
        let later = deleted.is_none_or(|deleted| deleted == 0 || days.is_some_and(|days| days >= deleted));
        if later {
            app.journal.keep_runs_deleted(deleted, &who.name).await?;
        }
        app.journal.keep_runs_whole(days, &who.name).await?;
        if !later {
            app.journal.keep_runs_deleted(deleted, &who.name).await?;
        }
    } else if let Some(days) = whole {
        app.journal.keep_runs_whole(days, &who.name).await?;
    } else if let Some(days) = deleted {
        app.journal.keep_runs_deleted(days, &who.name).await?;
    }
    if let Some(folder) = folder {
        app.engine.write_logs_in(folder, &who).await?;
    }
    if let Some(times) = stuck {
        app.engine.keep_stuck_after(times, &who).await?;
    }
    if let Some(bytes) = received {
        app.engine.keep_received(bytes, &who).await?;
    }
    let mut let_go = None;
    if let Some(days) = days {
        app.engine.keep_logs_for(days, &who).await?;
        let_go = pass(&app).await?;
    }
    let mut answer = shown(&app).await;
    answer["let_go"] = json!(let_go);
    Ok(Json(answer))
}

/// For how many days a project keeps its runs whole: its own, where its
/// row of `runs-kept` says one (`settings::runs_kept`), and the factory's.
async fn project_shown(app: &App, project: &str) -> Result<Value> {
    use typed::runs_kept::{Deleted, Whole};
    let said = settings::runs_kept::setting(&app.studio, project).await?;
    let factory = app.journal.logs_kept().await.runs_whole();
    let (own, days) = match said.whole {
        Whole::Factory => (Value::Null, factory),
        Whole::Days(days) => (json!(days), Some(days)),
        Whole::Always => (json!("always"), None),
    };
    let kept = app.journal.logs_kept().await.runs_deleted();
    let owner = app.studio.identity.owner().await?;
    let deleted = said.deleted.days(kept, owner.as_deref());
    let deleted_own = match &said.deleted {
        Deleted::Factory => Value::Null,
        Deleted::Days(days, _) => json!(days),
        Deleted::Never => json!("never"),
    };
    Ok(json!({
        "project": project, "own": own, "days": days, "factory": factory, "at": said.at,
        "deleted": { "own": deleted_own, "days": deleted, "factory": kept },
    }))
}

/// Whoever may change the project, and finds it.
async fn may_change(app: &App, who: &kernel::Principal, project: &str) -> Result<()> {
    who.require("projects:write")?;
    if !who.opens(project) {
        return Err(Error::not_found(format!("there is no project `{project}`")));
    }
    app.studio.projects.get(project).await.map(|_| ())
}

async fn project_said(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    if !who.opens(&project) {
        return Err(Error::not_found(format!("there is no project `{project}`")).into());
    }
    app.studio.projects.get(&project).await?;
    Ok(Json(project_shown(&app, &project).await?))
}

/// `{ "days": N | "always" | "usual" }`: for how many days the project's
/// runs stay whole before they are packed into its archive, or the
/// factory's span again.
async fn project_say(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
    Json(asked): Json<Value>,
) -> ApiResult<Json<Value>> {
    use typed::runs_kept::Whole;
    may_change(&app, &who, &project).await?;
    let whole = match asked.get("days") {
        Some(Value::String(said)) if said == "usual" => Whole::Factory,
        Some(Value::String(said)) if said == "always" => Whole::Always,
        Some(Value::Number(days)) if days.as_u64().is_some_and(|days| days > 0) => {
            Whole::Days(days.as_u64().map_or(0, |days| u32::try_from(days).unwrap_or(u32::MAX)))
        }
        _ => return Err(Error::invalid("`days` is a number of days, 1 at least, `always` or `usual`").into()),
    };
    settings::runs_kept::keep_whole(&app.studio, &project, whole, &who).await?;
    Ok(Json(project_shown(&app, &project).await?))
}

/// `{ "days": N | "never" | "usual" }`: after how many days the project's
/// packed runs are deleted, through the Trash, or the factory's span
/// again. A span shorter than the factory's counts only where its owner
/// says it, and the answer says the span that counts.
async fn project_deleted(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
    Json(asked): Json<Value>,
) -> ApiResult<Json<Value>> {
    use typed::runs_kept::Deleted;
    may_change(&app, &who, &project).await?;
    let deleted = match asked.get("days") {
        Some(Value::String(said)) if said == "usual" => Deleted::Factory,
        Some(Value::String(said)) if said == "never" => Deleted::Never,
        Some(Value::Number(days)) if days.as_u64().is_some_and(|days| days > 0) => {
            Deleted::Days(days.as_u64().map_or(0, |days| u32::try_from(days).unwrap_or(u32::MAX)), None)
        }
        _ => return Err(Error::invalid("`days` is a number of days, 1 at least, `never` or `usual`").into()),
    };
    settings::runs_kept::keep_deleted(&app.studio, &project, &deleted, &who).await?;
    Ok(Json(project_shown(&app, &project).await?))
}
