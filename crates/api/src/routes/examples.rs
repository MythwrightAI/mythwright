//! The examples that came with the program: which there are, and one
//! loaded into the factory ([`crate::examples`]).

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use behaviour::Kind;
use serde_json::{Value, json};

use crate::examples::{OFFERED, offered};
use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new().route("/examples", get(listed)).route("/examples/{name}", post(add))
}

/// Which there are, for anybody signed in: they came with the program,
/// and say nothing of this factory.
async fn listed(Auth(_): Auth) -> Json<Value> {
    Json(json!(OFFERED.iter().map(|one| one.listed()).collect::<Vec<_>>()))
}

/// Loads each behaviour of an example as the factory's own, as `behaviour
/// load` loads one: kept as a version, and made current. Loaded again as
/// it came, each is the version that is there, made current again.
async fn add(State(app): State<App>, Auth(who): Auth, Path(name): Path<String>) -> ApiResult<Json<Value>> {
    // Before anything is said of what the factory keeps: this is loading.
    who.require("blueprints:run")?;
    let example = offered(&name)?;
    let mut loaded = Vec::new();
    for (file, source) in example.files {
        let one = app.behaviours.load(Kind::Script, source, &who).await?;
        loaded.push(json!({ "file": file, "name": one.name, "version": one.version, "new": one.new }));
    }
    Ok(Json(json!({ "example": example.name, "behaviours": loaded })))
}
