//! Issuers (`people::issuers`, decision 0038): the services outside the
//! factory's owner named, by key, to say who somebody is; and the door a
//! statement of theirs is brought to.
//!
//! Naming one, saying it again and letting a subject back take `admin`
//! and elevation, since each lets people in; taking one away and cutting a
//! subject off take `admin`, so that access is taken back as quickly as it
//! can be. What a withdrawn key applied is stopped, as withdrawing it by
//! hand stops it.
//!
//! `POST /api/signin/issued` takes no session: the statement is the
//! credential, checked against the issuers' keys and this factory's id for
//! issuers (the installation's, `Gateway::id`), and good once. A browser
//! is sent here by the issuer's site to the client's own address with the
//! statement after `#issued=`, which a browser sends nowhere; the page takes
//! it off the address and brings it here (the classic client's `src/opened.ts`).

use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::response::Response;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use people::{Ended, Named};
use serde_json::{Value, json};

use super::required;
use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/issuers", get(list))
        .route("/issuers/{name}", put(set).delete(remove))
        .route("/issuers/{name}/cut/{account}", put(cut).delete(let_back))
        .route("/signin/issued", post(issued))
}

/// Every issuer named, and the id statements for this factory say they are
/// for, which its owner gives each issuer.
async fn list(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    let issuers = app.studio.identity.issuers(&who).await?;
    Ok(Json(json!({ "audience": app.gateway.id(), "issuers": issuers })))
}

/// The words of a list field: a list of text, or one text.
fn words(body: &Value, field: &str) -> Vec<String> {
    match body.get(field) {
        Some(Value::Array(all)) => all.iter().filter_map(Value::as_str).map(str::to_string).collect(),
        Some(Value::String(one)) => vec![one.clone()],
        _ => Vec::new(),
    }
}

/// Names an issuer, or says it again: `keys`, `vouches`, `session`.
async fn set(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let named = Named {
        keys: words(&body, "keys"),
        vouches: words(&body, "vouches"),
        session: body.get("session").and_then(Value::as_str).map(str::to_string),
    };
    let (issuer, made, ended) = app.studio.identity.put_issuer(&name, named, &who).await?;
    let mut answer = stopped(&app, &ended).await?;
    answer["issuer"] = json!(issuer);
    answer["made"] = json!(made);
    answer["audience"] = json!(app.gateway.id());
    Ok(Json(answer))
}

async fn remove(State(app): State<App>, Auth(who): Auth, Path(name): Path<String>) -> ApiResult<Json<Value>> {
    let ended = app.studio.identity.remove_issuer(&name, &who).await?;
    Ok(Json(stopped(&app, &ended).await?))
}

async fn cut(
    State(app): State<App>,
    Auth(who): Auth,
    Path((name, account)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    let ended = app.studio.identity.cut_issued(&name, &account, true, &who).await?;
    Ok(Json(stopped(&app, &ended).await?))
}

async fn let_back(
    State(app): State<App>,
    Auth(who): Auth,
    Path((name, account)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    let ended = app.studio.identity.cut_issued(&name, &account, false, &who).await?;
    Ok(Json(stopped(&app, &ended).await?))
}

/// What taking access away came to, with what the keys withdrawn applied
/// stopped: `sessions` ended, `withdrawn` keys (each with those made with
/// it), `stopped` and, where one could not be, `left` with why.
async fn stopped(app: &App, ended: &Ended) -> ApiResult<Value> {
    let ids: Vec<String> =
        ended.withdrawn.iter().flat_map(|one| one.all().map(|key| key.id.clone())).collect();
    let (mut stopped, mut left) = (Vec::new(), Vec::new());
    if !ids.is_empty() {
        for one in app.engine.applied_with(&ids).await? {
            match app.engine.stop_withdrawn(&one.id).await {
                Ok(()) => stopped.push(json!(one.id)),
                Err(err) => left.push(json!({ "id": one.id, "why": err.message })),
            }
        }
    }
    Ok(json!({ "sessions": ended.sessions, "withdrawn": ids, "stopped": stopped, "left": left }))
}

/// Signs in whoever the `statement` names, as signing in with a password
/// does: a token, or a cookie for a page that says `page`.
async fn issued(State(app): State<App>, headers: HeaderMap, Json(body): Json<Value>) -> ApiResult<Response> {
    let statement = required(&body, "statement")?;
    let (signed, _) = app.studio.identity.sign_in_issued(statement, &app.gateway.id()).await?;
    crate::routes::signed_in(&app, signed, &body, &headers).await
}
