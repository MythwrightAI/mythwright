//! The run a press of Run on a project's Pipelines page began, where the
//! project's triggers are kept (`settings::ran::begun`), and what each
//! pipeline that runs came to today, for the page's table (`settings::ran`).

use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

type Said = Query<Vec<(String, String)>>;

pub fn routes() -> Router<App> {
    Router::new().route("/pipelines/begun", get(begun)).route("/pipelines/ran", get(ran))
}

/// `?project=shop&since=<ms>&name=a&name=b`: what each pipeline that runs came to since then.
async fn ran(State(app): State<App>, Auth(who): Auth, Query(said): Said) -> ApiResult<Json<Value>> {
    opened(&said, &who)?;
    who.require("blueprints:read")?;
    Ok(Json(json!({ "pipelines": settings::ran::asked(&app.engine, &said).await? })))
}

/// `?project=shop&asked=<name>`: `{ "run": <id> }` once the run the asking
/// began is there and may be read by whoever asks; `{ "run": null }` until then.
async fn begun(State(app): State<App>, Auth(who): Auth, Query(said): Said) -> ApiResult<Json<Value>> {
    opened(&said, &who)?;
    who.require("blueprints:read")?;
    let word =
        |key: &str| said.iter().find(|(one, _)| one == key).map(|(_, value)| value.as_str()).unwrap_or("");
    let runs = settings::ran::begun(&app.engine, word("project"), word("asked")).await?;
    for run in runs {
        if app.tells_of(&who, &run).await {
            return Ok(Json(json!({ "run": run.id })));
        }
    }
    Ok(Json(json!({ "run": null })))
}

fn opened(said: &[(String, String)], who: &kernel::Principal) -> kernel::Result<()> {
    if let Some((_, project)) = said.iter().find(|(key, _)| key == "project")
        && !who.opens(project)
    {
        return Err(kernel::Error::not_found(format!("there is no project `{project}`")));
    }
    Ok(())
}
