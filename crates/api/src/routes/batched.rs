//! Several rows of one table done to at once (`studio::batch`, card 1091): `ids` and `remove: true`, into the Trash
//! and given back together, or `fields`, given to every row; nothing is done unless every row passes its checks.

use axum::extract::{Path, Query, State};
use axum::routing::post;
use axum::{Json, Router};
use kernel::Error;
use serde_json::{Value, json};
use studio::kept::Over;

use crate::http::ApiResult;
use crate::state::{App, Auth};

/// What a batch says it does, where it says neither or both.
const ASKED: &str =
    "say what is done to the rows: `remove: true`, or `fields` with what every one of them is given";

pub fn routes() -> Router<App> {
    Router::new().route("/collections/{project}/{name}/records/batch", post(batch))
}

async fn batch(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name)): Path<(String, String)>,
    Query(over): Query<Over>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let ids: Vec<String> = match body.get("ids") {
        Some(Value::Array(ids)) => ids.iter().filter_map(Value::as_str).map(str::to_string).collect(),
        _ => return Err(Error::invalid("`ids` is needed: the rows to be done to, each by its id").into()),
    };
    let records = app.studio.records.mending(over.on);
    let before = crate::taken::mark(&app, &project);
    let mut answer = match (body.get("remove"), body.get("fields").and_then(Value::as_object)) {
        (Some(Value::Bool(true)), None) => {
            let gone = records.removing_many((&project, &name), &ids, &who).await?;
            let mut answer = crate::trash::moved(&app, gone.trash).await;
            answer["removed"] = json!(gone.removed);
            answer
        }
        (None, Some(fields)) => {
            let changed = records.setting_many((&project, &name), &ids, fields.clone(), &who).await?;
            json!({ "changed": changed.iter().map(|record| &record.id).collect::<Vec<_>>() })
        }
        _ => return Err(Error::invalid(ASKED).into()),
    };
    crate::taken::said(&app, (&project, &name), before, &mut answer).await;
    Ok(Json(answer))
}
