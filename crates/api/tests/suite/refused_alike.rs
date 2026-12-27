//! A refusal of a route of `resources` is answered exactly as one of `api`'s: the same status and the same body, for
//! every kind of error (`resources::Refused` beside `api::ApiError`), and so through the routes themselves for each kind
//! the resolver can be made to answer.

use axum::response::IntoResponse;
use kernel::{Error, ErrorKind};
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// What a route answered: its status and its body.
type Answered = (StatusCode, Value);

const KINDS: [ErrorKind; 9] = [
    ErrorKind::NotFound,
    ErrorKind::Invalid,
    ErrorKind::Denied,
    ErrorKind::InboxClosed,
    ErrorKind::Elevate,
    ErrorKind::Unauthenticated,
    ErrorKind::Conflict,
    ErrorKind::Unavailable,
    ErrorKind::Internal,
];

/// A response's status and its body read whole.
async fn read(response: axum::response::Response) -> (u16, Vec<u8>) {
    let status = response.status().as_u16();
    (status, axum::body::to_bytes(response.into_body(), 1 << 20).await.unwrap().to_vec())
}

#[tokio::test]
async fn every_kind_of_refusal_is_answered_by_resources_as_by_api() {
    for kind in KINDS {
        let refused = || Error { kind, message: format!("refused as {}", kind.name()) };
        let theirs = read(resources::Refused(refused()).into_response()).await;
        let ours = read(api::ApiError(refused()).into_response()).await;
        assert_eq!(theirs, ours, "{}", kind.name());
    }
}

#[tokio::test]
async fn each_refusal_the_resolver_can_be_made_to_answer_is_answered_as_an_api_route_answers_its_kind() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let made = rig.send("/api/credentials", json!({ "name": "helper", "scopes": ["channels:read"] })).await;
    let key = made["token"].as_str().unwrap().to_string();
    let asked = |path: &'static str, token: Option<String>| {
        let rig = &rig;
        async move { rig.call(Method::GET, path, token.as_deref(), None).await }
    };
    let pairs: [(&str, Answered, Answered); 4] = [
        (
            "not found",
            asked("/api/resources/project:nowhere", Some(rig.token.clone())).await,
            asked("/api/projects/nowhere", Some(rig.token.clone())).await,
        ),
        (
            "invalid",
            asked("/api/resources/nowhere", Some(rig.token.clone())).await,
            rig.call(Method::POST, "/api/projects", Some(&rig.token), Some(json!({ "name": "" }))).await,
        ),
        (
            "denied",
            asked("/api/resources/project:shop", Some(key.clone())).await,
            asked("/api/projects/shop", Some(key.clone())).await,
        ),
        (
            "unauthenticated",
            asked("/api/resources/project:shop", None).await,
            asked("/api/projects/shop", None).await,
        ),
    ];
    for (what, theirs, ours) in pairs {
        assert_eq!(theirs.0, ours.0, "{what}: {theirs:?} and {ours:?}");
        assert_eq!(theirs.1["error"]["kind"], ours.1["error"]["kind"], "{what}: {theirs:?} and {ours:?}");
        let keys =
            |body: &Value| body["error"].as_object().map(|one| one.keys().cloned().collect::<Vec<_>>());
        assert_eq!(keys(&theirs.1), keys(&ours.1), "{what}");
    }
}
