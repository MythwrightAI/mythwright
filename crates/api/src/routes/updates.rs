//! What an update left for the factory's owner to look at, a list a route,
//! as `mw` reads them (`mw blueprint list --stopped`): read as it is now,
//! by the owner alone. Whoever else asks is refused before anything is
//! looked at (`conducting::owners`), in words that say nothing of whether
//! there is anything on it.
//!
//! None is under what it is about (`/api/blueprints/…`), where a blueprint
//! somebody loads by that word would be in its place.

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new().route("/updates/blueprints", get(blueprints))
}

/// What names another project's version of a blueprint, and stops for it.
async fn blueprints(
    State(app): State<App>,
    Auth(who): Auth,
) -> ApiResult<Json<conducting::stopped::Stopped>> {
    app.conducting.owners(&who).await?;
    Ok(Json(crate::stopped::stopped(&app).await?))
}
