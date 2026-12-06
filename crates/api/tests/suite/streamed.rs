//! What is told goes by who opens what (decision 0012, D6): a member given the project `a` alone is told nothing of
//! `b`, past or live, and a stream already open goes quiet about a project once its member is taken off it.

use reqwest::{Method, StatusCode};
use serde_json::json;

use crate::{Rig, soon};

/// A stream of events opened with `token`, already answered.
async fn stream(rig: &Rig, token: &str) -> reqwest::Response {
    let opened =
        crate::client().get(format!("{}/api/events", rig.url)).bearer_auth(token).send().await.unwrap();
    assert_eq!(opened.status(), StatusCode::OK);
    opened
}

/// What a stream says until it says `until`: all of it, as text.
async fn told_until(stream: &mut reqwest::Response, until: &str) -> String {
    let mut said = String::new();
    soon(&format!("the stream to say {until}"), async {
        while !said.contains(until) {
            let chunk = stream.chunk().await.unwrap().expect("the stream goes on");
            said.push_str(&String::from_utf8_lossy(&chunk));
        }
    })
    .await;
    said
}

#[tokio::test]
async fn a_member_given_one_project_is_told_nothing_of_another_past_or_live() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let mut hers = stream(&rig, &grace).await;
    rig.send("/api/board/b/items", json!({ "title": "Zanzibar shipping" })).await;
    rig.send("/api/pages", json!({ "title": "Zanzibar plans", "project": "b" })).await;
    rig.send("/api/channels", json!({ "name": "b-talk", "project": "b" })).await;
    rig.send("/api/channels/b-talk/messages", json!({ "body": "the Zanzibar numbers" })).await;
    // Then something of `a`, which she is told: by then whatever was told of `b` would have been.
    rig.send("/api/board/a/items", json!({ "title": "Abacus" })).await;
    let live = told_until(&mut hers, "Abacus").await;
    assert!(!live.contains("Zanzibar") && !live.contains("\"b-"), "live: {live}");
    let (_, past) = rig.call(Method::GET, "/api/events/recent?limit=500", Some(&grace), None).await;
    let past = past.to_string();
    assert!(past.contains("Abacus"), "{past}");
    assert!(!past.contains("Zanzibar"), "past: {past}");
    let owner = rig.read("/api/events/recent?limit=500").await.to_string();
    assert!(owner.contains("Zanzibar"), "the owner is told of it");
}

#[tokio::test]
async fn an_open_stream_goes_quiet_about_a_project_once_its_member_is_taken_off_it() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let (_, said) = rig.call(Method::GET, "/api/me", Some(&grace), None).await;
    let me = said["actor"].as_str().unwrap().to_string();
    let mut hers = stream(&rig, &grace).await;
    rig.send("/api/board/a/items", json!({ "title": "Before" })).await;
    told_until(&mut hers, "Before").await;
    let (status, _) =
        rig.call(Method::DELETE, &format!("/api/projects/a/members/{me}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK);
    rig.send("/api/board/a/items", json!({ "title": "Quietly" })).await;
    // Something she is still told: the workspace's own channel, of which she is a member.
    let home = rig.read("/api/workspaces").await["usual"].as_str().unwrap().to_string();
    rig.send("/api/channels", json!({ "name": "lobby", "workspace": home })).await;
    rig.send("/api/channels/lobby/messages", json!({ "body": "Heard" })).await;
    let after = told_until(&mut hers, "Heard").await;
    assert!(!after.contains("Quietly"), "{after}");
}
