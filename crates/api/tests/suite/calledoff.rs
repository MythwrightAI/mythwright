//! One turn called off, its agent kept (card 715): what it was doing is
//! stopped where it is, its row says it was called off and by whom, its
//! thread says so, and the next turn waiting for its agent is begun as
//! after any turn's end. Called off by whoever may stop its agent, or by
//! whoever asked it; and never begun again by a daemon stopped as it was
//! being called off. The stand-ins wait at a hold before they answer, so
//! that what an agent is asked queues behind what it has in hand.

use std::path::PathBuf;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::kept::{key, person};
use crate::{Rig, soon};

/// A node with a project and its channel, and an agent of it, `maker`,
/// whose program waits at a hold before it answers, with the hold.
async fn rig() -> (Rig, PathBuf) {
    let mut gate = None;
    let rig = Rig::with("api-calledoff", |config, dir| {
        let pipe = dir.join("gate");
        crate::hold(&pipe);
        let does = ["swallow", "held", &pipe.to_string_lossy(), "waiter", "say", "Here it is."];
        config.adapters.push(("waiter".into(), crate::standin::argv(&does)));
        gate = Some(pipe);
    })
    .await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
    let asked = json!({ "name": "maker", "adapter": "waiter", "project": "shop", "channel": "shop" });
    let (status, made) = rig.call(Method::POST, "/api/agents", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    (rig, gate.unwrap())
}

/// `maker` asked `words` in the shop's channel by whoever `token` is: the turn it was given.
async fn ask(rig: &Rig, token: &str, words: &str, topic: &str) -> String {
    let mut follow = rig.follow_after(rig.mark(), topic);
    let body = json!({ "body": format!("@maker {words}") });
    let (status, said) = rig.call(Method::POST, "/api/channels/shop/messages", Some(token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let event = soon(&format!("maker's turn to be said on {topic}"), async {
        loop {
            let event = follow.next().await.unwrap();
            if event.data["slot"] == "maker" {
                return event;
            }
        }
    })
    .await;
    event.data["turn"].as_str().unwrap().to_string()
}

/// Calls off `turn` as whoever `token` is: how it went, and what was answered.
async fn call_off(rig: &Rig, token: &str, turn: &str) -> (StatusCode, Value) {
    rig.call(Method::POST, &format!("/api/turns/{turn}/stop"), Some(token), Some(json!({}))).await
}

async fn status_of(rig: &Rig, turn: &str) -> (String, String) {
    let turn = rig.node().app.agents.turn(turn).await.unwrap();
    (turn.status, turn.error.unwrap_or_default())
}

/// Whether `maker` is listed as at work still, and not stopped.
async fn kept(rig: &Rig) -> bool {
    let all = rig.read("/api/agents").await;
    all["agents"].as_array().unwrap().iter().any(|agent| agent["name"] == "maker" && agent["active"] == true)
}

#[tokio::test]
async fn a_turn_in_hand_called_off_ends_saying_by_whom_and_its_agent_goes_on_to_what_waits() {
    let (rig, gate) = rig().await;
    let first = ask(&rig, &rig.token, "one", "agent.turn.started").await;
    let second = ask(&rig, &rig.token, "two", "agent.turn.queued").await;

    let mark = rig.mark();
    let (status, answered) = call_off(&rig, &rig.token, &first).await;
    assert_eq!(status, StatusCode::OK, "{answered}");
    assert_eq!((&answered["slot"], &answered["by"]), (&json!("maker"), &json!("Ada")), "{answered}");
    let ended = rig.node().app.agents.wait(&first).await.unwrap();
    assert_eq!((ended.status.as_str(), ended.error.as_deref()), ("failed", Some("Ada called it off")));
    let said = rig.event("agent.turn.finished", |event| event.data["turn"] == first.as_str()).await;
    assert_eq!(said.data["called_off"], true, "{}", said.data);
    let calling = rig.event("agent.turn.called_off", |event| event.data["turn"] == first.as_str()).await;
    assert_eq!(calling.data["slot"], "maker", "{}", calling.data);

    // Its agent is kept, and takes what waited for it as after any turn.
    assert!(kept(&rig).await, "maker was stopped with its turn");
    let mut begun = rig.follow_after(mark, "agent.turn.started");
    let next = soon("the turn that waited to begin", async {
        loop {
            let event = begun.next().await.unwrap();
            if event.data["slot"] == "maker" {
                return event.data["turn"].as_str().unwrap().to_string();
            }
        }
    })
    .await;
    assert_eq!(next, second);
    crate::pass(&gate, 1);
    let done = rig.node().app.agents.wait(&second).await.unwrap();
    assert_eq!((done.status.as_str(), done.reply.as_str()), ("done", "Here it is."), "{done:?}");

    // Said in the channel it was asked in, under what asked it.
    let messages = rig.read("/api/channels/shop/messages").await;
    let bodies: Vec<&str> =
        messages["messages"].as_array().unwrap().iter().filter_map(|m| m["body"].as_str()).collect();
    assert!(bodies.contains(&"maker could not answer: Ada called it off"), "{bodies:?}");

    // One that has ended is not called off again.
    let (status, refused) = call_off(&rig, &rig.token, &first).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(refused.to_string().contains("has ended already"), "{refused}");
}

#[tokio::test]
async fn a_turn_is_called_off_by_whoever_may_stop_its_agent_or_whoever_asked_it_and_by_nobody_else() {
    let (rig, gate) = rig().await;
    // Bea holds what talking in a channel takes and may see agents, and may stop none.
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let bea = person(&rig, "Bea").await;
    let bea = key(&rig, &bea.token, &["projects", "channels", "agents:read"]).await;
    let first = ask(&rig, &rig.token, "one", "agent.turn.started").await;
    let hers = ask(&rig, &bea, "two", "agent.turn.queued").await;

    // Not hers, and she may not stop maker: refused, saying who may.
    let (status, refused) = call_off(&rig, &bea, &first).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(refused.to_string().contains("whoever asked it"), "{refused}");
    assert_eq!(status_of(&rig, &first).await.0, "running");
    // Nor one that is nobody's.
    let (status, _) = call_off(&rig, &bea, "turn_none").await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // The owner may stop maker, and so calls off any of its turns.
    let (status, answered) = call_off(&rig, &rig.token, &first).await;
    assert_eq!(status, StatusCode::OK, "{answered}");
    rig.event("agent.turn.started", |event| event.data["turn"] == hers.as_str()).await;
    // She asked this one, and calls it off.
    let (status, answered) = call_off(&rig, &bea, &hers).await;
    assert_eq!(status, StatusCode::OK, "{answered}");
    let ended = rig.node().app.agents.wait(&hers).await.unwrap();
    assert_eq!((ended.status.as_str(), ended.error.as_deref()), ("failed", Some("Bea called it off")));
    assert!(kept(&rig).await, "maker was stopped with its turn");

    // One waiting is called off where it waits, and the rest go on.
    let third = ask(&rig, &rig.token, "three", "agent.turn.started").await;
    let fourth = ask(&rig, &rig.token, "four", "agent.turn.queued").await;
    let (status, answered) = call_off(&rig, &rig.token, &fourth).await;
    assert_eq!(status, StatusCode::OK, "{answered}");
    assert_eq!(status_of(&rig, &fourth).await, ("failed".into(), "Ada called it off".into()));
    crate::pass(&gate, 1);
    assert_eq!(rig.node().app.agents.wait(&third).await.unwrap().status, "done");
}

#[tokio::test]
async fn a_turn_called_off_as_the_daemon_stops_is_not_begun_again_when_it_starts() {
    let (mut rig, gate) = rig().await;
    let first = ask(&rig, &rig.token, "one", "agent.turn.started").await;

    // The daemon goes as soon as the turn is said to be called off, before
    // its program is stopped and the turn is ended.
    let journal = rig.node().app.journal.clone();
    journal.shut_after(|event| event.topic == "agent.turn.called_off");
    // Its own event is the place, so the call is raced against the shut: what answers it may never come.
    let place = "as the turn is said to be called off";
    tokio::select! {
        _ = call_off(&rig, &rig.token, &first) => rig.shut(place).await,
        () = rig.shut(place) => {}
    }
    rig.stop().await;
    rig.start().await;

    // Found in hand, it is ended as it was called off, and its program is not started again.
    let ended = soon("the turn to end", rig.node().app.agents.wait(&first)).await.unwrap();
    assert_eq!((ended.status.as_str(), ended.error.as_deref()), ("failed", Some("Ada called it off")));
    let said = rig.event("agent.turn.finished", |event| event.data["turn"] == first.as_str()).await;
    assert_eq!(said.data["called_off"], true, "{}", said.data);
    // Nothing of its program is waiting at the hold: one let through would answer a turn nobody asked.
    assert!(kept(&rig).await);
    let next = ask(&rig, &rig.token, "two", "agent.turn.started").await;
    crate::pass(&gate, 1);
    let done = rig.node().app.agents.wait(&next).await.unwrap();
    assert_eq!(done.status, "done");
    assert_eq!(status_of(&rig, &first).await.0, "failed");
}
