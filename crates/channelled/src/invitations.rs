//! A channel's invitations (card 278, `talk::invited`): those that wait,
//! one read, accepted or declined by whoever it invites, and withdrawn by
//! whoever made it or manages its channel. How a channel's invitations go
//! is said with its details (`PATCH /api/channels/{id}`, `asks_first`), and
//! somebody is invited where they are added (`POST /api/channels/{id}/members`).
//!
//! The waiting ones of a channel are read through its door, with the
//! invitations to register that name it (card 1349, `talk::registering`),
//! from which Remove takes the channel; one invitation is read by its
//! invitee and whoever reads its channel, and is not there for anybody else.

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{Value, json};

use crate::ApiResult;
use crate::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/channels/{id}/invitations", get(waiting))
        .route("/channels/{id}/registering/{invitation}", axum::routing::delete(unbrought))
        .route("/invitations/{id}", get(one).delete(withdrawn))
        .route("/invitations/{id}/accept", post(accepted))
        .route("/invitations/{id}/decline", post(declined))
}

/// The invitations of a channel that wait, and how its invitations go.
async fn waiting(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let reader = app.studio.channels.may_read(&id, &who).await?;
    let channel = app.studio.channels.get(&reader, &id).await?;
    let invitations = app.studio.channels.invitations(&reader, &channel.id).await?;
    // The invitations to register that name it wait too (card 1349).
    let registering = app.studio.registering(&reader, &channel.id, &who).await?;
    Ok(Json(
        json!({ "asks_first": channel.asks_first, "invitations": invitations, "registering": registering }),
    ))
}

/// The channel taken from an invitation to register that names it (card 1349), and the invitation withdrawn whole
/// where it named nothing else: what it was, and whether it was withdrawn.
async fn unbrought(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, invitation)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    let reader = app.studio.channels.may_read(&id, &who).await?;
    let (registering, withdrawn) = app.studio.unbring(&reader, &id, &invitation, &who).await?;
    Ok(Json(json!({ "registering": registering, "withdrawn": withdrawn })))
}

async fn one(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(json!(app.studio.channels.invitation(&id, &who).await?)))
}

/// Accepted: the invitation, and the channel as whoever accepted it reads it now.
async fn accepted(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let invitation = app.studio.channels.accept(&id, &who).await?;
    let reader = app.studio.channels.may_read(&invitation.channel, &who).await?;
    let channel = app.studio.channels.get(&reader, &invitation.channel).await?;
    Ok(Json(json!({ "invitation": invitation, "channel": channel })))
}

async fn declined(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "invitation": app.studio.channels.decline(&id, &who).await? })))
}

async fn withdrawn(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "invitation": app.studio.channels.withdraw_invitation(&id, &who).await? })))
}
