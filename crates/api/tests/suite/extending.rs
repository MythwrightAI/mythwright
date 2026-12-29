//! A channel to make an extension in with an agent (card 1123, `POST /api/packages/create`): the person, an agent of
//! the factory that is running and the factory's conductor, who says there how an extension is made, with a link to
//! the guide, and tells the agent what the channel is for, in words the factory may change while it runs.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// A factory whose start made its owner, signed in as them, that gives its workspace (where its words are files of
/// its application project), with the agent `builder` up, on a program that says back what it is told.
pub(crate) async fn factory(label: &str) -> Rig {
    let mut rig = Rig::with(label, |config, _| {
        config.makes_owner = true;
        config.gives_workspace = true;
        config.adapters.push(("echo".into(), crate::standin::argv(&["cat"])));
    })
    .await;
    rig.token = rig.node().made.as_ref().expect("the start made the owner").token.clone();
    rig.send("/api/channels", json!({ "name": "general" })).await;
    rig.send("/api/agents", json!({ "name": "builder", "adapter": "echo", "channel": "general" })).await;
    rig
}

/// The messages of a channel, oldest first.
async fn said(rig: &Rig, channel: &str) -> Vec<Value> {
    let read = rig.read(&format!("/api/channels/{channel}/messages")).await;
    let all = read.get("messages").unwrap_or(&read);
    all.as_array().cloned().unwrap_or_default()
}

/// What the agent answered in `channel`, once it has.
async fn answered(rig: &Rig, mark: u64, channel: &str) -> String {
    let said = rig
        .event("channel.message", |event| {
            event.seq > mark
                && event.data["channel"] == channel
                && event.data["author"].as_str().is_some_and(|by| by == "agent:builder")
        })
        .await;
    said.data["body"].as_str().unwrap_or_default().to_string()
}

#[tokio::test]
async fn a_channel_to_make_an_extension_has_the_person_the_agent_and_the_conductor_who_says_how_with_the_guide_and_tells_the_agent()
 {
    let rig = factory("api-extending").await;
    let mark = rig.mark();
    let channel =
        rig.send("/api/packages/create", json!({ "name": "Issue Tracker", "agent": "builder" })).await;
    // Named for the extension to be, as a package is named.
    assert_eq!(channel["name"], "extension-issue-tracker", "{channel}");
    let id = channel["id"].as_str().unwrap().to_string();
    let members: Vec<&str> =
        channel["members"].as_array().unwrap().iter().filter_map(|one| one["actor"].as_str()).collect();
    assert!(members.iter().any(|actor| actor.starts_with("user:")), "the person: {members:?}");
    assert!(members.contains(&"agent:builder"), "the agent: {members:?}");
    assert!(members.iter().any(|actor| actor.starts_with("bot:")), "the factory's conductor: {members:?}");

    // As it opens, the conductor says how an extension is made, for the person, with the guide; then the agent.
    let messages = said(&rig, &id).await;
    let first = messages[0]["body"].as_str().unwrap_or_default();
    assert!(messages[0]["author"].as_str().unwrap().starts_with("bot:"), "{messages:?}");
    assert!(first.contains("making the extension `issue-tracker`, with `builder`"), "{first}");
    assert!(first.contains("[Extension packages](/about#docs/extensions)"), "the guide's page: {first}");
    assert!(first.contains("help extension"), "the guide in a terminal: {first}");
    let asked = messages[1]["body"].as_str().unwrap_or_default();
    assert!(asked.starts_with("@builder This channel is for helping"), "{asked}");

    // Named, the agent is asked, and is told what the channel is for: a program that says back what it reads.
    let heard = answered(&rig, mark, &id).await;
    assert!(heard.contains("Do not install it yourself"), "{heard}");
    assert!(heard.contains("`issue-tracker`"), "{heard}");

    // What the conductor says is the factory's words: changed while it runs, they are said from the next channel.
    let parts = rig.read("/api/parts").await;
    let application = parts["application"].as_str().expect("an application project");
    let body = json!({ "path": "prompts/conductor/extension.md", "content": "Here we make `${name}`; see ${guide}.\n" });
    let at = format!("/api/projects/{application}/file");
    let (status, written) = rig.call(Method::PUT, &at, Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{written}");
    let next = rig.send("/api/packages/create", json!({ "name": "notes", "agent": "builder" })).await;
    let messages = said(&rig, next["id"].as_str().unwrap()).await;
    assert_eq!(messages[0]["body"], "Here we make `notes`; see /about#docs/extensions.", "{messages:?}");
}

#[tokio::test]
async fn a_channel_to_make_an_extension_is_refused_an_agent_that_is_not_running_and_whoever_may_not_bring_one_in()
 {
    let rig = factory("api-extending-refused").await;
    let channels = || async { rig.read("/api/channels").await.to_string() };
    // One there is not.
    let (status, refused) =
        rig.post("/api/packages/create", json!({ "name": "one", "agent": "nobody" })).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
    // One stopped, which would not hear what it is asked.
    rig.send("/api/agents", json!({ "name": "resting", "adapter": "echo", "channel": "general" })).await;
    let (status, stopped) = rig.call(Method::DELETE, "/api/agents/resting", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{stopped}");
    let (status, refused) =
        rig.post("/api/packages/create", json!({ "name": "two", "agent": "resting" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(
        refused["error"]["message"].as_str().unwrap().contains("is not running in this factory"),
        "{refused}"
    );
    // Whoever may make a channel and not bring an agent into one.
    let made = rig.send("/api/credentials", json!({ "name": "narrow", "scopes": ["channels"] })).await;
    let token = made["token"].as_str().unwrap();
    let body = Some(json!({ "name": "three", "agent": "builder" }));
    let (status, refused) = rig.call(Method::POST, "/api/packages/create", Some(token), body).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    // Nothing was made for any of them.
    let listed = channels().await;
    assert!(!listed.contains("extension-"), "{listed}");
}
