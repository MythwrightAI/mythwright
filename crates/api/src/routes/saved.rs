//! A project's saved requests of this API (`requests`), each as whoever
//! asks. One is sent by the keeper to this daemon's own routes as somebody
//! already let in (`commands::Within`); one sent so that asks to send a
//! saved request is refused, so none sends itself for ever.

use std::sync::Arc;

use axum::extract::{Extension, Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use requests::Requests;
use serde_json::{Value, json};
use tower::ServiceExt;

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/projects/{id}/requests", get(list).post(save))
        .route("/projects/{id}/requests/{request}", get(one).patch(change))
        .route("/projects/{id}/requests/{request}/run", post(run))
}

/// The keeper of saved requests, sending through this daemon's routes.
pub(crate) fn keeper(app: &App) -> Requests {
    let at = app.clone();
    let routes: requests::Routes = Arc::new(move |who, mut request| {
        request.extensions_mut().insert(crate::commands::Within(who));
        let app = at.clone();
        Box::pin(
            async move { super::router(app).oneshot(request).await.unwrap_or_else(|never| match never {}) },
        )
    });
    Requests::new(app.studio.clone(), app.engine.clone(), app.hosting.secrets().ok(), routes)
}

type Asked = (State<App>, Auth, Path<(String, String)>);

async fn list(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "project": id, "requests": keeper(&app).list(&id, &who).await? })))
}

async fn save(
    app: State<App>,
    Auth(who): Auth,
    id: Path<String>,
    body: Json<Value>,
) -> ApiResult<Json<Value>> {
    Ok(Json(json!(keeper(&app).save(&id, requests::fields(body.0), &who).await?)))
}

async fn one((app, Auth(who), Path((id, named))): Asked) -> ApiResult<Json<Value>> {
    Ok(Json(keeper(&app).read(&id, &named, &who).await?))
}

async fn change((app, Auth(who), Path((id, at))): Asked, body: Json<Value>) -> ApiResult<Json<Value>> {
    Ok(Json(json!(keeper(&app).change(&id, &at, requests::fields(body.0), &who).await?)))
}

async fn run(
    (app, Auth(who), Path((id, named))): Asked,
    sent: Option<Extension<requests::Sent>>,
    body: Option<Json<Value>>,
) -> ApiResult<Json<Value>> {
    let asked = requests::sent::Asked::read(sent.is_some(), &body.map(|body| body.0).unwrap_or_default())?;
    Ok(Json(keeper(&app).send(&id, &named, asked, &who).await?))
}
