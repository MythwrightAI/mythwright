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
    // An agent of no project opens every workspace: Grace, who opens `a` alone, neither makes one nor moves hers out.
    let (status, said) =
        asked(&rig, &grace, Method::POST, "/api/agents", Some(json!({ "name": "roving" }))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{said}");
    assert!(said["error"]["message"].as_str().unwrap().contains("agent add <name> --project P"), "{said}");
    let (status, said) =
        asked(&rig, &grace, Method::POST, "/api/agents", Some(json!({ "name": "hers", "project": "a" })))
            .await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let (status, said) =
        asked(&rig, &grace, Method::PATCH, "/api/agents/hers", Some(json!({ "project": null }))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{said}");
    let (status, said) =
        asked(&rig, &rig.token, Method::POST, "/api/agents", Some(json!({ "name": "roving" }))).await;
    assert_eq!(status, StatusCode::OK, "whoever opens everything makes one: {said}");
}

#[tokio::test]
async fn a_member_is_not_left_opening_less_than_an_agent_of_a_project_they_open_until_it_is_narrowed() {
    let rig = Rig::new().await;
    let home = rig.read("/api/workspaces").await["usual"].as_str().unwrap().to_string();
    rig.send("/api/workspaces", json!({ "name": "Lab" })).await;
    for (name, workspace) in [("A", home.as_str()), ("B", home.as_str()), ("C", "lab")] {
        rig.send("/api/projects", json!({ "name": name, "workspace": workspace, "set_up": false })).await;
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
    assert!(said.contains("builder-a") && said.contains("agent narrow builder-a"), "{said}");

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
    assert!(note.data["body"].as_str().unwrap().contains("agent narrow roamer"), "{}", note.data);
}

/// The owner's factory with `a` and `b` in `home`, an agent of `a` narrowed to it and then named on `b` too, and Grace
/// invited (`whole` in `home`): her actor.
async fn named_on_b(rig: &Rig) -> String {
    for name in ["A", "B"] {
        rig.send("/api/projects", json!({ "name": name, "set_up": false })).await;
    }
    rig.send("/api/agents", json!({ "name": "builder-a", "project": "a" })).await;
    rig.send("/api/agents/builder-a/narrow", json!({})).await;
    let (status, said) =
        rig.call(Method::PUT, "/api/projects/b/members/agent:builder-a", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let code = rig.send("/api/invites", json!({})).await["code"].as_str().unwrap().to_string();
    let grace =
        json!({ "email": "grace@example.com", "name": "Grace", "password": "correct horse", "invite": code });
    format!("user:{}", rig.send("/api/auth/register", grace).await["account"]["id"].as_str().unwrap())
}

#[tokio::test]
async fn closing_a_project_to_its_workspace_is_held_to_the_fleet_as_any_narrowing_is() {
    let rig = Rig::new().await;
    named_on_b(&rig).await;
    // Grace opens `b` by being `whole` in its workspace; closed, she would open less than builder-a, of `a`.
    let (status, refused) = asked(
        &rig,
        &rig.token,
        Method::PATCH,
        "/api/projects/b/reach",
        Some(json!({ "open_to_workspace": false })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(refused["error"]["message"].as_str().unwrap().contains("builder-a"), "{refused}");
    assert!(rig.read("/api/members").await["closed"].as_array().unwrap().is_empty(), "nothing was closed");
}

#[tokio::test]
async fn a_group_is_held_to_the_fleet_through_its_people() {
    let rig = Rig::new().await;
    let grace = named_on_b(&rig).await;
    let home = rig.read("/api/workspaces").await["usual"].as_str().unwrap().to_string();
    let group = rig.send("/api/groups", json!({ "name": "Crew", "holds": [] })).await;
    let group = group["group"]["id"].as_str().unwrap().to_string();
    rig.send(&format!("/api/groups/{group}/members"), json!({ "who": grace })).await;
    // Her own row out of the workspace, so that the group's row decides what she opens there.
    let (status, _) =
        asked(&rig, &rig.token, Method::DELETE, &format!("/api/workspaces/{home}/members/{grace}"), None)
            .await;
    assert_eq!(status, StatusCode::OK);
    let (status, said) = asked(
        &rig,
        &rig.token,
        Method::PUT,
        &format!("/api/workspaces/{home}/members/group:{group}"),
        Some(json!({ "reach": "whole" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{said}");
    // The group made `named` would leave her opening nothing of `home`'s, while builder-a opens `b`: refused.
    let (status, refused) =
        asked(&rig, &rig.token, Method::PUT, &format!("/api/projects/a/members/group:{group}"), None).await;
    assert_eq!(status, StatusCode::OK, "naming the group on `a` widens nobody past builder-a: {refused}");
    let (status, refused) = asked(
        &rig,
        &rig.token,
        Method::PUT,
        &format!("/api/workspaces/{home}/members/group:{group}"),
        Some(json!({ "reach": "named" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(refused["error"]["message"].as_str().unwrap().contains("builder-a"), "{refused}");
}

#[tokio::test]
async fn joining_or_leaving_a_group_is_held_to_the_fleet_as_naming_is() {
    let rig = Rig::new().await;
    let grace = named_on_b(&rig).await;
    let home = rig.read("/api/workspaces").await["usual"].as_str().unwrap().to_string();
    // Grace opens `a` and `b` by a group that is `whole` in `home`, and nothing by rows of her own.
    let crew = rig.send("/api/groups", json!({ "name": "Crew", "holds": [] })).await["group"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    for (method, path, body) in [
        (
            Method::PUT,
            format!("/api/workspaces/{home}/members/group:{crew}"),
            Some(json!({ "reach": "whole" })),
        ),
        (Method::POST, format!("/api/groups/{crew}/members"), Some(json!({ "who": grace }))),
        (Method::PUT, format!("/api/projects/a/members/{grace}"), None),
    ] {
        let (status, said) = asked(&rig, &rig.token, method, &path, body).await;
        assert_eq!(status, StatusCode::OK, "{path}: {said}");
    }
    let (status, _) =
        asked(&rig, &rig.token, Method::DELETE, &format!("/api/workspaces/{home}/members/{grace}"), None)
            .await;
    assert_eq!(status, StatusCode::OK);
    // Leaving the group would leave her `a` alone, while builder-a, of `a`, opens `b` too.
    let (status, refused) =
        asked(&rig, &rig.token, Method::DELETE, &format!("/api/groups/{crew}/members/{grace}"), None).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(refused["error"]["message"].as_str().unwrap().contains("builder-a"), "{refused}");

    // And an agent joining a group that would widen it beyond a person of its project is refused too.
    let (status, _) =
        asked(&rig, &rig.token, Method::DELETE, "/api/projects/b/members/agent:builder-a", None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, said) =
        asked(&rig, &rig.token, Method::DELETE, &format!("/api/groups/{crew}/members/{grace}"), None).await;
    assert_eq!(status, StatusCode::OK, "with builder-a back to `a`, she may leave: {said}");
    let (status, refused) = asked(
        &rig,
        &rig.token,
        Method::POST,
        &format!("/api/groups/{crew}/members"),
        Some(json!({ "who": "agent:builder-a" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(refused["error"]["message"].as_str().unwrap().contains("Grace"), "{refused}");
}

#[tokio::test]
async fn an_agent_moved_to_another_project_leaves_the_one_it_was_named_on() {
    let rig = Rig::new().await;
    for name in ["A", "B"] {
        rig.send("/api/projects", json!({ "name": name, "set_up": false })).await;
    }
    rig.send("/api/agents", json!({ "name": "mover", "project": "a" })).await;
    let named = |members: &Value, project: &str| {
        members["projects"][project].as_array().into_iter().flatten().any(|one| one == "agent:mover")
    };
    let before = rig.read("/api/members").await;
    assert!(named(&before, "a") && !named(&before, "b"), "{before}");
    let (status, said) =
        asked(&rig, &rig.token, Method::PATCH, "/api/agents/mover", Some(json!({ "project": "b" }))).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let after = rig.read("/api/members").await;
    assert!(!named(&after, "a") && named(&after, "b"), "{after}");
    let (status, said) =
        asked(&rig, &rig.token, Method::PATCH, "/api/agents/mover", Some(json!({ "project": null }))).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let none = rig.read("/api/members").await;
    assert!(!named(&none, "a") && !named(&none, "b"), "{none}");
}
