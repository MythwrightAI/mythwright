//! The routes of `resources` (card 865, G1), under `/api/resources`: built of the node's own handles, behind one layer
//! that says who is asking (`resources::Caller`), as `Auth` and `Said` say it for every route here, or answers as every
//! route here answers one who did not sign in.

use axum::extract::{Request, State};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::Router;

use crate::http::ApiError;
use crate::state::{App, who};

/// The router of resources, its state the node's handles.
pub fn routes(app: &App) -> Router {
    resources::routes().with_state(handles(app)).layer(middleware::from_fn_with_state(app.clone(), caller))
}

/// The routes of a workspace's tree (G3), at their whole paths, behind the same layer.
pub fn trees(app: &App) -> Router {
    resources::trees().with_state(handles(app)).layer(middleware::from_fn_with_state(app.clone(), caller))
}

/// The routes of the resource types (G4), under `/api/types`, behind the same layer.
pub fn types(app: &App) -> Router {
    resources::type_routes()
        .with_state(handles(app))
        .layer(middleware::from_fn_with_state(app.clone(), caller))
}

/// The routes of the agent templates (card 870), under `/api/agent/templates`, behind the same layer.
pub fn templates(app: &App) -> Router {
    resources::template_routes()
        .with_state(handles(app))
        .layer(middleware::from_fn_with_state(app.clone(), caller))
}

/// The types' files followed in the application project, until the daemon stops.
pub async fn follow_types(app: App) {
    handles(&app).follow_types(app.hosting.watch().clone()).await
}

/// The node's handles, as the routes of resources ask them.
fn handles(app: &App) -> resources::Handles {
    resources::Handles {
        journal: app.journal.clone(),
        studio: app.studio.clone(),
        engine: app.engine.clone(),
        agents: app.agents.clone(),
        shaped: app.shaped.clone(),
        secrets: app.hosting.secrets().ok(),
    }
}

/// Puts who is asking on the request, or answers that nobody is signed in.
pub(crate) async fn caller(State(app): State<App>, request: Request, next: Next) -> Response {
    let (mut parts, body) = request.into_parts();
    match who(&parts, &app).await {
        Ok(principal) => {
            parts.extensions.insert(resources::Caller::of(principal));
            next.run(Request::from_parts(parts, body)).await
        }
        Err(err) => ApiError(err).into_response(),
    }
}
