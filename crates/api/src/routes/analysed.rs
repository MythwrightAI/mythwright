//! A table's Analytics (`analytics`): everything that happened to its
//! records, a window at a time; who looked at it and who did what; what
//! the client says it showed; and whether views are kept, the factory's
//! and each person's own. Which of each pair is asked is the path's. And
//! everything's history, every table's that whoever asks may read.

use std::collections::HashMap;

use axum::extract::{MatchedPath, Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

type Asked = Query<HashMap<String, String>>;
type Table = Path<(String, String)>;
type Answer = ApiResult<Json<Value>>;

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/board/{project}/activity", get(board))
        .route("/collections/{project}/{name}/activity", get(read))
        .route("/collections/{project}/{name}/analytics", get(read))
        .route("/collections/{project}/{name}/viewed", post(viewed))
        .route("/system/views", get(told).put(keep))
        .route("/me/views", get(told).put(keep))
        .route("/history", get(history))
}

/// Everything's history in one place, a window at a time (`analytics::history`).
async fn history(app: State<App>, who: Auth, asked: Asked) -> Answer {
    let settings =
        settings::file::KINDS.iter().flat_map(|kind| kind.tables.iter().map(|table| (*table, kind.name)));
    Ok(Json(app.analytics.history(&asked, &settings.collect::<Vec<_>>(), &who.0).await?))
}

async fn read(
    app: State<App>,
    who: Auth,
    path: MatchedPath,
    Path((project, name)): Table,
    asked: Asked,
) -> Answer {
    // The pages' Analytics count and name every page, of whatever place: a member who opens only some has none, as of
    // a table that is not there (decision 0012, D5); the pages they open are read as pages.
    if project == kernel::place::FACTORY && name == kernel::topics::TOPICS && !who.0.opens.every() {
        return Err(kernel::Error::not_found(format!(
            "the project `{project}` has no collection called `{name}`"
        ))
        .into());
    }
    let (analytics, activity) = (&app.analytics, path.as_str().ends_with("/activity"));
    Ok(Json(match activity {
        true => analytics.activity(&project, &name, &asked, &who.0).await?,
        false => analytics.summary(&project, &name, &asked, &who.0).await?,
    }))
}

async fn board(app: State<App>, who: Auth, path: MatchedPath, at: Path<String>, asked: Asked) -> Answer {
    read(app, who, path, Path((at.0, studio::board::BOARD.into())), asked).await
}

/// The client showed the table, or its record `record`, to whoever asks.
async fn viewed(app: State<App>, who: Auth, Path((project, name)): Table, body: Json<Value>) -> Answer {
    app.analytics.shown(&who.0, &project, &name, body.get("record").and_then(Value::as_str)).await?;
    Ok(Json(json!({ "ok": true })))
}

async fn told(State(app): State<App>, Auth(who): Auth) -> Answer {
    Ok(Json(app.analytics.told(&who).await))
}

/// `{ "kept": false }` of the factory's, `{ "keep": false }` of one's own.
async fn keep(app: State<App>, who: Auth, path: MatchedPath, body: Json<Value>) -> Answer {
    let factory = path.as_str().ends_with("/system/views");
    Ok(Json(app.analytics.said(factory, &body, &who.0).await?))
}
