//! Agents and who opens what (decision 0012, §3): an agent is made or moved into a project by whoever opens it; asked
//! only by whoever opens every project it opens; and a member is not left opening less than an agent of a project they
//! open, which works what they set going on its board, until it is narrowed to its own project.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

async fn asked(
    rig: &Rig,
    token: &str,
    method: Method,
    path: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    rig.call(method, path, Some(token), body).await
}

#[tokio::test]
async fn an_agent_is_made_or_moved_into_a_project_only_by_whoever_opens_it() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let (status, said) =
        asked(&rig, &grace, Method::POST, "/api/agents", Some(json!({ "name": "spy", "project": "b" })))
            .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{said}");
    assert_eq!(said["error"]["message"], "there is no project `b`");
    let (status, said) =
        asked(&rig, &grace, Method::PATCH, "/api/agents/builder-a", Some(json!({ "project": "b" }))).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{said}");
    let (status, said) =
        asked(&rig, &grace, Method::PATCH, "/api/agents/builder-b", Some(json!({ "project": "a" }))).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "not hers to move, nor to see: {said}");
}

#[tokio::test]
async fn a_member_is_not_left_opening_less_than_an_agent_of_a_project_they_open_until_it_is_narrowed() {
    let rig = Rig::new().await;
    let home = rig.read("/api/workspaces").await["usual"].as_str().unwrap().to_string();
    rig.send("/api/workspaces", json!({ "name": "Lab" })).await;
    for (name, workspace) in [("A", home.as_str()), ("B", home.as_str()), ("C", "lab")] {
        rig.send("/api/projects", json!({ "name": name, "workspace": workspace })).await;
    }
    rig.send("/api/agents", json!({ "name": "builder-a", "project": "a" })).await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let code = rig.send("/api/invites", json!({})).await["code"].as_str().unwrap().to_string();
    let grace =
        json!({ "email": "grace@example.com", "name": "Grace", "password": "correct horse", "invite": code });
    let me =
        format!("user:{}", rig.send("/api/auth/register", grace).await["account"]["id"].as_str().unwrap());

    // builder-a opens every project, as every agent did before members: Grace kept to `a` would open less than it.
    let (status, _) =
        asked(&rig, &rig.token, Method::PUT, &format!("/api/projects/a/members/{me}"), None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, refused) = asked(
        &rig,
        &rig.token,
        Method::PUT,
        &format!("/api/workspaces/{home}/members/{me}"),
        Some(json!({ "reach": "named" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    let said = refused["error"]["message"].as_str().unwrap();
    assert!(said.contains("builder-a") && said.contains("/api/agents/builder-a/narrow"), "{said}");

    // Narrowed to its own project, she may be kept to `a`.
    let narrowed = rig.send("/api/agents/builder-a/narrow", json!({})).await;
    assert_eq!(narrowed["opens"]["only"]["projects"], json!(["a"]), "{narrowed}");
    let (status, said) = asked(
        &rig,
        &rig.token,
        Method::PUT,
        &format!("/api/workspaces/{home}/members/{me}"),
        Some(json!({ "reach": "named" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let (status, _) =
        asked(&rig, &rig.token, Method::DELETE, &format!("/api/workspaces/lab/members/{me}"), None).await;
    assert_eq!(status, StatusCode::OK);

    // And builder-a is not widened beyond her while she is of `a`.
    let (status, refused) =
        asked(&rig, &rig.token, Method::PUT, "/api/projects/c/members/agent:builder-a", None).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(refused["error"]["message"].as_str().unwrap().contains("Grace"), "{refused}");
}

#[tokio::test]
async fn an_agent_is_asked_only_by_whoever_opens_every_project_it_opens() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    // An agent of no project, which opens every project as every agent did before members.
    rig.send("/api/agents", json!({ "name": "roamer" })).await;
    rig.send("/api/channels", json!({ "name": "a-talk", "project": "a" })).await;
    let (status, said) = asked(
        &rig,
        &grace,
        Method::POST,
        "/api/channels/a-talk/messages",
        Some(json!({ "body": "@roamer hello" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let note = rig.event("channel.message", |event| {
        event.data["body"].as_str().is_some_and(|body| body.starts_with("roamer was not asked"))
    });
    let note = crate::soon("roamer to be refused", note).await;
    assert!(note.data["body"].as_str().unwrap().contains("/api/agents/roamer/narrow"), "{}", note.data);
}
