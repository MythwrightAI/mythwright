//! A page's blocks (card 905): the door that clears a sub-page's mark that its block was taken out of the body above
//! it (B1), the doors between a part's row and its part, both ways, for a table block (B2), and the rows a link of a
//! page is (card 1048). Each answers "nothing there" to whoever may not read what it would name.

use axum::extract::{Path, Query, State};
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
        .route("/pages/{id}/rowed", get(rowed))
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

/// The rows a link of the page is (card 1048): `?url=`, an address the page says; `{ "project", "url", "rows", "more"
/// }`, each row with its `table` and the text `field` that holds the address, of the tables whoever asks may read.
async fn rowed(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(asked): Query<std::collections::HashMap<String, String>>,
) -> ApiResult<Json<Value>> {
    let url = asked.get("url").map(String::as_str).unwrap_or_default();
    Ok(Json(topics::rowlinked::rows(&keeper(&app), &id, url, &who).await?))
}

/// The row of a table, for a page's table block: `{ "page", "project", "table" }`, to whoever may read the table.
async fn page(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    Ok(Json(keeper(&app).page_of_table(&project, &name, &who).await?))
}
