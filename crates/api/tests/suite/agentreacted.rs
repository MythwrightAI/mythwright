//! An agent's own reactions on what it was asked (card 1177, decision
//! 0026): every agent the factory starts activates `std/agent-reactions`
//! unless its slot says otherwise, which puts the agent's 👍 on a message or
//! a card's comment as its turn for it is taken, its ⏳ while the turn is at
//! work, and takes the ⏳ off however the turn ends: answered, called off,
//! or begun again by a daemon started again and then answered. Each
//! reaction is the agent's own, by its name. The stand-ins wait at a hold
//! before they answer, so that the test sees the turn at work.

use std::path::PathBuf;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::{Rig, soon};

const WORKING: &str = "⏳";
const TAKEN: &str = "👍";

/// A node with a project, its channel and its board, and an agent of it,
/// `maker`, added with `params` and whose program waits at a hold before
/// it answers, with the hold.
async fn rig(label: &str, params: Value) -> (Rig, PathBuf) {
    let mut gate = None;
    let rig = Rig::with(label, |config, dir| {
        let pipe = dir.join("gate");
        crate::hold(&pipe);
        let does = ["swallow", "held", &pipe.to_string_lossy(), "waiter", "say", "Here it is."];
        config.adapters.push(("waiter".into(), crate::standin::argv(&does)));
        gate = Some(pipe);
    })
    .await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop" })).await;
    rig.send("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
    let applied =
        rig.send("/api/apply", json!({ "blueprint": "std/board", "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let asked = json!({
        "name": "maker", "adapter": "waiter", "project": "shop", "channel": "shop",
        "params": params,
    });
    let (status, made) = rig.call(Method::POST, "/api/agents", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    (rig, gate.unwrap())
}

/// `maker` asked `words` in the shop's channel: the message, and the turn it was given.
async fn ask(rig: &Rig, words: &str) -> (String, String) {
    let body = json!({ "body": format!("@maker {words}") });
    let said = rig.send("/api/channels/shop/messages", body).await;
    let message = said["id"].as_str().unwrap_or_else(|| panic!("{said}")).to_string();
    let turn = rig.event("agent.turn.queued", |event| event.data["reply_to"] == message.as_str()).await;
    (message, turn.data["turn"].as_str().unwrap().to_string())
}

/// Waits for `emoji` to be put on (`added`) or taken off (`removed`) what `topic` says it is of (`id`).
async fn reacted(rig: &Rig, topic: &str, id: (&str, &str), emoji: &str, did: &str) -> Value {
    let (field, id) = id;
    let wanted = |event: &kernel::Event| {
        event.data[field] == id && event.data["emoji"] == emoji && event.data["did"] == did
    };
    let event = soon(&format!("{emoji} {did} on {id}"), rig.event(topic, wanted)).await;
    event.data.clone()
}

/// Each emoji on `reactions` with who put it there by name: `👍 maker`.
fn counted(reactions: &Value) -> Vec<String> {
    let all = reactions.as_array().into_iter().flatten();
    all.map(|one| {
        let by: Vec<&str> =
            one["by"].as_array().unwrap().iter().map(|who| who["name"].as_str().unwrap()).collect();
        format!("{} {}", one["emoji"].as_str().unwrap(), by.join(", "))
    })
    .collect()
}

async fn on_message(rig: &Rig, message: &str) -> Vec<String> {
    let listed = rig.read(&format!("/api/messages/{message}/reactions")).await;
    counted(&listed["reactions"])
}

async fn bodies(rig: &Rig) -> Vec<String> {
    let messages = rig.read("/api/channels/shop/messages").await;
    let all = messages["messages"].as_array().unwrap().iter();
    all.filter_map(|message| message["body"].as_str().map(str::to_string)).collect()
}

#[tokio::test]
async fn an_agent_at_work_on_a_message_shows_its_hourglass_there_until_it_has_answered_and_its_thumb_after() {
    let (rig, gate) = rig("api-agentreacted-message", json!({})).await;
    let (message, turn) = ask(&rig, "price the mugs").await;
    let put = reacted(&rig, "channel.reaction", ("id", &message), WORKING, "added").await;
    // The agent's own, credited to it.
    assert_eq!((&put["by"], &put["by_name"]), (&json!("agent:maker"), &json!("maker")), "{put}");
    reacted(&rig, "channel.reaction", ("id", &message), TAKEN, "added").await;
    let mut now = on_message(&rig, &message).await;
    now.sort();
    assert_eq!(now, [format!("{WORKING} maker"), format!("{TAKEN} maker")]);
    // What it marked as at work, listed by its name: this message.
    let marked = rig.read(&format!("/api/reactions?emoji={WORKING}&by=maker")).await;
    assert_eq!(marked["messages"][0]["message"], message.as_str(), "{marked}");
    // No line says it is on it: the reaction does.
    assert!(!bodies(&rig).await.iter().any(|body| body.contains("is on it")));

    crate::pass(&gate, 1);
    assert_eq!(rig.node().app.agents.wait(&turn).await.unwrap().status, "done");
    reacted(&rig, "channel.reaction", ("id", &message), WORKING, "removed").await;
    assert_eq!(on_message(&rig, &message).await, [format!("{TAKEN} maker")]);
    let marked = rig.read(&format!("/api/reactions?emoji={WORKING}&by=maker")).await;
    assert_eq!(marked["messages"], json!([]), "{marked}");
    assert!(bodies(&rig).await.contains(&"Here it is.".to_string()));
}

#[tokio::test]
async fn an_agent_at_work_on_a_cards_comment_shows_its_hourglass_on_that_comment_until_it_has_answered() {
    // It may read the board, as it must to be asked on a card.
    let (rig, gate) = rig("api-agentreacted-card", json!({ "holds": ["board:read", "records:read"] })).await;
    let made = rig.send("/api/board/shop/items", json!({ "title": "Sell mugs" })).await;
    let card = made["id"].as_str().unwrap().to_string();
    rig.send(&format!("/api/records/{card}/comments"), json!({ "body": "@maker what is left?" })).await;
    let put = reacted(&rig, "comment.reacted", ("record", &card), WORKING, "added").await;
    assert_eq!(put["by"], "agent:maker", "{put}");
    let comment = put["comment"].as_u64().unwrap();
    let turn = rig.event("agent.turn.started", |event| event.data["slot"] == "maker").await;
    let turn = turn.data["turn"].as_str().unwrap().to_string();
    let line = |history: &Value| {
        let mut all = history["history"].as_array().unwrap().iter();
        all.find(|line| line["seq"].as_u64() == Some(comment)).cloned().unwrap_or(Value::Null)
    };
    reacted(&rig, "comment.reacted", ("record", &card), TAKEN, "added").await;
    let marked = rig.read(&format!("/api/reactions?emoji={WORKING}&by=agent:maker")).await;
    assert_eq!(
        marked["comments"],
        json!([{ "record": card, "comment": comment, "project": "shop" }]),
        "{marked}"
    );

    crate::pass(&gate, 1);
    assert_eq!(rig.node().app.agents.wait(&turn).await.unwrap().status, "done");
    reacted(&rig, "comment.reacted", ("record", &card), WORKING, "removed").await;
    let history = rig.read(&format!("/api/records/{card}/history")).await;
    assert_eq!(counted(&line(&history)["data"]["reactions"]), [format!("{TAKEN} maker")], "{history}");
}

#[tokio::test]
async fn a_turn_called_off_or_begun_again_after_a_stop_has_its_hourglass_taken_off_once_it_ends() {
    let (mut rig, gate) = rig("api-agentreacted-stopped", json!({})).await;
    // Called off as it works: the ⏳ goes, and why it did not answer is said as ever.
    let (first, turn) = ask(&rig, "one").await;
    reacted(&rig, "channel.reaction", ("id", &first), WORKING, "added").await;
    let (status, answered) =
        rig.call(Method::POST, &format!("/api/turns/{turn}/stop"), Some(&rig.token), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{answered}");
    reacted(&rig, "channel.reaction", ("id", &first), WORKING, "removed").await;
    assert!(bodies(&rig).await.contains(&"maker could not answer: Ada called it off".to_string()));

    // At work as the daemon stops: begun again as it starts, with its ⏳ there all along, and taken off once it ends.
    let (second, turn) = ask(&rig, "two").await;
    reacted(&rig, "channel.reaction", ("id", &second), WORKING, "added").await;
    rig.restart().await;
    rig.event("agent.turn.started", |event| event.data["turn"] == turn.as_str() && event.data["again"] == 1)
        .await;
    assert!(on_message(&rig, &second).await.contains(&format!("{WORKING} maker")));
    crate::pass(&gate, 1);
    assert_eq!(soon("the turn to end", rig.node().app.agents.wait(&turn)).await.unwrap().status, "done");
    reacted(&rig, "channel.reaction", ("id", &second), WORKING, "removed").await;
    assert_eq!(on_message(&rig, &second).await, [format!("{TAKEN} maker")]);
}

#[tokio::test]
async fn an_agent_whose_slot_activates_nothing_puts_no_reaction_on_what_it_is_asked() {
    let (rig, gate) = rig("api-agentreacted-none", json!({ "activates": ["none"] })).await;
    let (message, turn) = ask(&rig, "price the mugs").await;
    rig.event("agent.turn.started", |event| event.data["turn"] == turn.as_str()).await;
    crate::pass(&gate, 1);
    assert_eq!(rig.node().app.agents.wait(&turn).await.unwrap().status, "done");
    let processes = rig.read("/api/processes").await;
    let listed = processes.to_string();
    assert!(!listed.contains("std/agent-reactions"), "{listed}");
    assert_eq!(on_message(&rig, &message).await, [] as [String; 0]);
}

const KEY: &str = "activates:maker:std/agent-reactions";

/// The live instance of what `maker`'s slot activates, by its id, where there is one.
async fn activated(rig: &Rig) -> Option<String> {
    let processes = rig.read("/api/processes?limit=200").await;
    let all = processes["instances"].as_array().unwrap().iter();
    let mut found = all.filter(|one| one["key"] == KEY && one["status"] == "active");
    found.next().map(|one| one["id"].as_str().unwrap().to_string())
}

#[tokio::test]
async fn an_agent_without_what_its_slot_activates_is_given_it_as_the_daemon_starts_and_reacts_from_then() {
    let (mut rig, gate) = rig("api-agentreacted-owed", json!({})).await;
    // As an agent from before agents activated anything: nothing under it.
    let started = rig.event("instance.started", |event| event.data["key"] == KEY).await;
    let of = started.source.instance.clone();
    rig.event("instance.active", move |event| event.source.instance == of).await;
    let id = activated(&rig).await.expect("what maker activates");
    let (status, stopped) =
        rig.call(Method::POST, &format!("/api/processes/{id}/stop"), Some(&rig.token), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{stopped}");
    assert_eq!(activated(&rig).await, None);
    let mark = rig.mark();
    rig.restart().await;
    let started = rig.event("instance.started", |event| event.seq > mark && event.data["key"] == KEY).await;
    let of = started.source.instance.clone();
    rig.event("instance.active", move |event| event.seq > mark && event.source.instance == of).await;
    assert!(activated(&rig).await.is_some_and(|again| again != id), "given it again as it started");
    let (message, turn) = ask(&rig, "price the mugs").await;
    reacted(&rig, "channel.reaction", ("id", &message), WORKING, "added").await;
    crate::pass(&gate, 1);
    assert_eq!(rig.node().app.agents.wait(&turn).await.unwrap().status, "done");
    reacted(&rig, "channel.reaction", ("id", &message), WORKING, "removed").await;
}
