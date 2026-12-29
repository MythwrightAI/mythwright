//! A process's steps laid out, a flow at a time, with what each came to in
//! its last runs (card 904): what its page's Steps tab and the row of
//! steps over a run are drawn from (`runs::laid`).

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

/// How many of a process's latest runs its steps are counted over, and
/// learned from where its blueprint lays out none.
pub const MOST_RUNS: usize = 100;
/// How many of them that are packed into their project's archive are read
/// back: the others are counted as more that are archived.
pub const MOST_ARCHIVED: usize = 10;

pub fn routes() -> Router<App> {
    Router::new().route("/processes/{id}/steps", get(steps))
}

/// Its steps by flow: each step's key, what it says it does, and in how
/// many of its latest runs it ended, failed and was never decided. Keys
/// and how they stood are all that is read of a run, as a run is handed
/// to whoever it is kept from: nothing of what a step was handed or gave.
async fn steps(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let info = app.engine.process_for(&id, &who).await?;
    who.require("blueprints:read")?;
    // By its source where its row keeps one, else by the blueprint it runs at its version: a row whose text is
    // kept with its versions keeps no source of its own.
    let named = match info.source.starts_with(behaviour::SOURCE) {
        true => Some(info.source.as_str()),
        false => behaviour::split(&info.behaviour).is_some().then_some(info.behaviour.as_str()),
    };
    let meta = named.and_then(|named| app.engine.behaviour_meta(named));
    let (mut runs, mut archived) = (Vec::new(), 0);
    for one in app.engine.runs(&id, MOST_RUNS).await? {
        // A packed run's steps are a member of its archive to inflate: so many at most.
        if one.archived.is_some() {
            archived += 1;
            if archived > MOST_ARCHIVED {
                continue;
            }
        }
        if let Ok(whole) = app.engine.run(&one.id).await {
            runs.push(whole);
        }
    }
    let laid = meta.map(|meta| meta.steps).unwrap_or_default();
    let more = archived.saturating_sub(MOST_ARCHIVED);
    Ok(Json(json!({ "flows": runs::laid::flows(&laid, &runs), "runs": runs.len(), "archived_more": more })))
}
