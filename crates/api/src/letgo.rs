//! How long the detail of runs' steps is kept, and where their output is
//! written: two settings of the factory, said by its owner here and kept
//! by the journal (`journal::letgo`); and what is older than that let go
//! of, by the runner (`runner::letgo`), as the daemon starts, once an
//! hour, and when the owner says how long. What comparisons count from
//! is asked of them and handed in, since the runner knows none.

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use kernel::{Error, Result};
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

/// How often what is older than the factory keeps is looked for.
const EVERY: std::time::Duration = std::time::Duration::from_secs(3600);

pub fn routes() -> Router<App> {
    Router::new().route("/system/logs", get(said).post(say))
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
    let (received, stuck_after) = (kept.received(), kept.stuck_after());
    // Who said last, of either.
    let (by, at) = match written.at > kept.at {
        true => (written.by, written.at),
        false => (kept.by, kept.at),
    };
    json!({
        "days": kept.days, "went": kept.went, "folder": written.folder, "before": written.before,
        "received_kept": received, "received_usual": journal::letgo::RECEIVED_KEPT,
        "stuck_after": stuck_after, "stuck_after_usual": journal::letgo::STUCK_AFTER,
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
