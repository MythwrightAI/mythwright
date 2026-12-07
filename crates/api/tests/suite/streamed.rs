//! What is told goes by who opens what (decision 0012, D6): a member given the project `a` alone is told nothing of
//! `b`, past or live, and a stream already open goes quiet about a project once its member is taken off it.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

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

/// The events of `topic` about the record `record` (its `record`, or its `id`) in what `token` is told of the past.
async fn told_of(rig: &Rig, token: &str, topic: &str, record: &str) -> usize {
    let (status, past) = rig.call(Method::GET, "/api/events/recent?limit=500", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{past}");
    let events = past["events"].as_array().cloned().unwrap_or_default();
    let of = |event: &&Value| event["data"]["record"] == record || event["data"]["id"] == record;
    events.iter().filter(|event| event["topic"] == topic && of(event)).count()
}

#[tokio::test]
async fn a_comment_changed_or_a_file_attached_on_a_page_is_told_to_whoever_opens_its_place_and_nobody_else() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let mut pages = Vec::new();
    for project in ["a", "b"] {
        let made = json!({ "discussion": true, "title": format!("Weighing {project}"), "body": "We weigh.", "project": project });
        pages.push(rig.send("/api/pages", made).await["id"].as_str().unwrap().to_string());
    }
    let (of_a, of_b) = (&pages[0], &pages[1]);
    // Grace's own on the page of `a`, and the owner's on the page of `b`, each edited by whoever said it.
    for (token, page) in [(&grace, of_a), (&rig.token, of_b)] {
        let at = format!("/api/records/{page}/comments");
        let (status, said) = rig.call(Method::POST, &at, Some(token), Some(json!({ "body": "Mine." }))).await;
        assert_eq!(status, StatusCode::OK, "{said}");
        let mark = rig.mark();
        let history = loop {
            let history = rig.read(&format!("/api/records/{page}/history")).await["history"].clone();
            if let Some(line) =
                history.as_array().unwrap().iter().find(|line| line["topic"] == "record.commented")
            {
                break line.clone();
            }
            rig.event("collection.history", |event| event.seq > mark).await;
        };
        let at = format!("/api/records/{page}/comments/{}", history["seq"]);
        let (status, said) =
            rig.call(Method::PATCH, &at, Some(token), Some(json!({ "body": "Mine, put right." }))).await;
        assert_eq!(status, StatusCode::OK, "{said}");
    }
    rig.event("comment.edited", |event| event.data["record"] == of_b.as_str()).await;
    // And a picture on each, which the owner attaches.
    for page in [of_a, of_b] {
        let attached = (rig.client.post(format!("{}/api/records/{page}/attachments?name=pond.png", rig.url)))
            .bearer_auth(&rig.token)
            .header("content-type", "image/png")
            .body(b"\x89PNG a pond".to_vec());
        assert_eq!(attached.send().await.unwrap().status(), StatusCode::OK);
    }
    for topic in ["comment.edited", "collection.history", "record.attached"] {
        assert!(told_of(&rig, &grace, topic, of_a).await > 0, "{topic} of the page of a, told to Grace");
        assert_eq!(told_of(&rig, &grace, topic, of_b).await, 0, "{topic} of the page of b, kept from Grace");
        assert!(
            told_of(&rig, &rig.token, topic, of_b).await > 0,
            "{topic} of the page of b, told to the owner"
        );
    }
}
