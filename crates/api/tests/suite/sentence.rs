//! The owner's sentence (decision 0012, PM9): "we invite to workspace but they can only open certain spaces". Bob is
//! invited to the workspace `home` naming only the project `a`; registered, `b` beside it answers as a project that is
//! not there; and he asks `a`'s agent and is answered. An invitation that would leave him opening less than an agent of
//! a project it names is refused, naming the agent.

use reqwest::{Method, StatusCode};
use serde_json::json;

use crate::Rig;

#[tokio::test]
async fn invited_to_a_workspace_naming_one_project_bob_opens_that_project_alone_and_asks_its_agent() {
    let rig = Rig::new().await;
    let home = rig.read("/api/workspaces").await["usual"].as_str().unwrap().to_string();
    for name in ["A", "B"] {
        rig.send("/api/projects", json!({ "name": name, "set_up": false })).await;
    }
    rig.send("/api/agents", json!({ "name": "architect-a", "project": "a" })).await;
    rig.send("/api/channels", json!({ "name": "a-talk", "project": "a" })).await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;

    // While its agent opens every project, as every agent did before members, the invitation is refused.
    let asked = json!({ "workspace": home, "projects": ["a"] });
    let (status, refused) =
        rig.call(Method::POST, "/api/invites", Some(&rig.token), Some(asked.clone())).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(refused["error"]["message"].as_str().unwrap().contains("architect-a"), "{refused}");
    rig.send("/api/agents/architect-a/narrow", json!({})).await;

    let code = rig.send("/api/invites", asked).await["code"].as_str().unwrap().to_string();
    let bob =
        json!({ "email": "bob@example.com", "name": "Bob", "password": "correct horse", "invite": code });
    let (status, bob) = rig.call(Method::POST, "/api/auth/register", None, Some(bob)).await;
    assert_eq!(status, StatusCode::OK, "{bob}");
    let bob = bob["token"].as_str().unwrap().to_string();

    let (_, listed) = rig.call(Method::GET, "/api/projects", Some(&bob), None).await;
    let ids: Vec<&str> =
        listed["projects"].as_array().unwrap().iter().filter_map(|one| one["id"].as_str()).collect();
    assert_eq!(ids, ["a"]);
    let (status, said) = rig.call(Method::GET, "/api/projects/b", Some(&bob), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{said}");
    assert_eq!(said["error"]["message"], "there is no project `b`");

    let mut answered = rig.follow("channel.message");
    let (status, said) = rig
        .call(
            Method::POST,
            "/api/channels/a-talk/messages",
            Some(&bob),
            Some(json!({ "body": "@architect-a hello" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{said}");
    crate::soon("architect-a to answer Bob", async {
        loop {
            let event = answered.next().await.unwrap();
            let by = event.source.actor.as_deref().unwrap_or_default();
            if by == "agent:architect-a" || event.data["author"] == "agent:architect-a" {
                let body = event.data["body"].as_str().unwrap_or_default();
                assert!(!body.contains("was not asked"), "{body}");
                return;
            }
        }
    })
    .await;
}
