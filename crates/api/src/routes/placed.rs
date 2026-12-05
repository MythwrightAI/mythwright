//! A page's blocks (card 905): the door that clears a sub-page's mark that its block was taken out of the body above
//! it (B1), and the doors between a part's row and its part, both ways, for a table block (B2). Each answers "nothing
//! there" to whoever may not read what it would name.

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{Value, json};
use topics::Topics;

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/pages/{id}/unplaced", axum::routing::delete(cleared))
        .route("/pages/{id}/part", get(part))
        .route("/collections/{project}/{name}/page", get(page))
}

fn keeper(app: &App) -> Topics {
    Topics::new(app.journal.clone(), app.studio.clone(), Some(app.engine.clone()))
}

/// Clears the page's mark that its block was taken out of the body of the page it is under: the note's ×. Takes
/// arranging the pages (`records:arrange`, which `records:write` stands in for). `{ "page" }`, as it is now.
async fn cleared(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "page": keeper(&app).clear_unplaced(&id, &who).await? })))
}

/// Which part a part's row is the row of: `{ "page", "kind", "project", "word", "name", "table"? }`, the table by its
/// name for a table's; to whoever may read that table.
async fn part(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(keeper(&app).part_of(&id, &who).await?))
}

/// The row of a table, for a page's table block: `{ "page", "project", "table" }`, to whoever may read the table.
async fn page(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    Ok(Json(keeper(&app).page_of_table(&project, &name, &who).await?))
}
