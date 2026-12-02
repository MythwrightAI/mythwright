//! Whether people write a table's rows (`PUT
//! /api/collections/{project}/{name}/by-hand`, `{ "by_hand": false }`),
//! said by whoever may change its columns (`studio::byhand`).

use axum::extract::{Path, State};
use axum::routing::put;
use axum::{Json, Router};
use kernel::Error;
use serde_json::Value;

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new().route("/collections/{project}/{name}/by-hand", put(written_by))
}

/// Says whether people write the table's rows, and gives the table as it then is.
async fn written_by(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let by_hand = body.get("by_hand").and_then(Value::as_bool).ok_or_else(|| {
        Error::invalid(
            "`by_hand` is needed: `true` where people write the table's rows, `false` where only the commands and \
             blueprints that keep it do and the client offers nothing that writes one",
        )
    })?;
    let table = app.studio.collections.written_by(&project, &name, by_hand, &who).await?;
    Ok(Json(super::views::one(&app, table, &who).await?))
}
