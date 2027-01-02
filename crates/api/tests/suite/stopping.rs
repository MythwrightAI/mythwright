//! What waits for an agent, as its slot says (card 721): what stopping it
//! does with that (`on_stop`, or `queue` of one stop), and the order it
//! takes it in (`order`). The stand-ins wait at a hold before they answer,
//! so that what an agent is asked queues behind what it has in hand.

use std::path::PathBuf;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// A node with a project and its channel, and an agent's program that
/// waits at a hold before it answers, with the hold.
async fn rig() -> (Rig, PathBuf) {
    let mut gate = None;
    let rig = Rig::with("api-stopping", |config, dir| {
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
    (rig, gate.unwrap())
}

/// An agent of the shop's that answers in its channel, with more of its slot said.
async fn agent(rig: &Rig, name: &str, more: Value) {
    let mut asked = json!({ "name": name, "adapter": "waiter", "project": "shop", "channel": "shop" });
    asked.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    let (status, made) = rig.call(Method::POST, "/api/agents", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
}

/// Waits for `count` turns of `slot` to be said on `topic` after `mark`, and gives their ids in order.
async fn turns(rig: &Rig, mark: u64, topic: &str, slot: &str, count: usize) -> Vec<String> {
    let mut follow = rig.follow_after(mark, topic);
    let mut ids = Vec::new();
    let waited = tokio::time::timeout(std::time::Duration::from_secs(30), async {
        while ids.len() < count {
            let event = follow.next().await.unwrap();
            if event.data["slot"] == slot {
                ids.push(event.data["turn"].as_str().unwrap().to_string());
            }
        }
    })
    .await;
    if waited.is_err() {
        panic!("timed out waiting for {count} turns of {slot} on {topic}; lately:\n{}", rig.lately().await);
    }
    ids
}

/// `slot` asked in the shop's channel, once for each of `words`, the first
/// begun (and held) before the rest are asked: the ids of the rest.
async fn asked_behind(rig: &Rig, slot: &str, words: &[&str]) -> Vec<String> {
    let mark = rig.mark();
    rig.send("/api/channels/shop/messages", json!({ "body": format!("@{slot} {}", words[0]) })).await;
    turns(rig, mark, "agent.turn.started", slot, 1).await;
    let mark = rig.mark();
    for said in &words[1..] {
        rig.send("/api/channels/shop/messages", json!({ "body": format!("@{slot} {said}") })).await;
    }
    turns(rig, mark, "agent.turn.queued", slot, words.len() - 1).await
}

/// An agent as the list of agents says it.
pub(crate) async fn slot_of(rig: &Rig, name: &str) -> Value {
    let all = rig.read("/api/agents").await;
    all["agents"].as_array().unwrap().iter().find(|agent| agent["name"] == name).cloned().unwrap()
}

#[tokio::test]
async fn a_team_row_that_hands_on_work_can_be_changed_and_put_back() {
    use crate::fleets::{change, rig, shop};

    let (rig, _) = rig().await;
    shop(&rig, json!({})).await;
    let worker = "shop-worker-1";
    change(&rig, "agents", "worker", json!({ "on_stop": "hand-on", "order": "people-first" })).await;
    let slot = slot_of(&rig, worker).await;
    assert_eq!(slot["on_stop"], "hand_on");
    assert_eq!(slot["order"], "people_first");
    change(&rig, "agents", "worker", json!({ "rank": 7 })).await;
    let slot = slot_of(&rig, worker).await;
    assert_eq!(slot["rank"], 7);
    assert_eq!(slot["on_stop"], "hand_on");
    change(&rig, "agents", "worker", json!({ "order": "cards-first" })).await;
    assert_eq!(slot_of(&rig, worker).await["order"], "cards_first");
    change(&rig, "agents", "worker", json!({ "on_stop": "fail", "order": "oldest" })).await;
    let slot = slot_of(&rig, worker).await;
    assert_eq!(slot["on_stop"], "fail");
    assert_eq!(slot["order"], "oldest");
}

async fn status_of(rig: &Rig, turn: &str) -> (String, String) {
    let turn = rig.node().app.agents.turn(turn).await.unwrap();
    (turn.status, turn.error.unwrap_or_default())
}

async fn stop(rig: &Rig, name: &str, how: &str) -> Value {
    let (status, stopped) =
        rig.call(Method::DELETE, &format!("/api/agents/{name}{how}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{stopped}");
    stopped
}

#[tokio::test]
async fn stopping_an_agent_fails_what_waits_for_it_as_it_always_did_unless_something_says_otherwise() {
    let (rig, _gate) = rig().await;
    agent(&rig, "maker", json!({})).await;
    let behind = asked_behind(&rig, "maker", &["one", "two", "three"]).await;
    let stopped = stop(&rig, "maker", "").await;
    assert_eq!(
        (&stopped["queue"], &stopped["failed"], &stopped["kept"]),
        (&json!("fail"), &json!(2), &json!(0))
    );
    for turn in &behind {
        assert_eq!(status_of(&rig, turn).await, ("failed".into(), "its agent was stopped".into()));
    }

    // Said for one stop, over the slot's: what waits is kept.
    agent(&rig, "maker", json!({})).await;
    let behind = asked_behind(&rig, "maker", &["four", "five"]).await;
    let stopped = stop(&rig, "maker", "?queue=keep").await;
    assert_eq!((&stopped["queue"], &stopped["kept"]), (&json!("keep"), &json!(1)), "{stopped}");
    assert_eq!(status_of(&rig, &behind[0]).await.0, "queued");
    // A word that is none is refused, saying which there are.
    let (status, refused) =
        rig.call(Method::DELETE, "/api/agents/maker?queue=drop", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("`hand_on`"), "{refused}");
}

#[tokio::test]
async fn what_waits_for_an_agent_whose_slot_says_keep_is_kept_across_a_restart_and_taken_when_it_is_back() {
    let (mut rig, gate) = rig().await;
    agent(&rig, "maker", json!({ "on_stop": "keep" })).await;
    assert_eq!(slot_of(&rig, "maker").await["on_stop"], "keep");
    let behind = asked_behind(&rig, "maker", &["one", "two", "three"]).await;
    let stopped = stop(&rig, "maker", "").await;
    assert_eq!(
        (&stopped["queue"], &stopped["kept"], &stopped["failed"]),
        (&json!("keep"), &json!(2), &json!(0))
    );
    // What it had in hand ends, and its worker takes nothing that waits.
    rig.event("agent.turn.finished", |event| event.data["slot"] == "maker").await;
    for turn in &behind {
        assert_eq!(status_of(&rig, turn).await.0, "queued");
    }

    // A daemon started meanwhile leaves them waiting: a stopped agent takes nothing.
    rig.restart().await;
    for turn in &behind {
        assert_eq!(status_of(&rig, turn).await.0, "queued");
    }

    // Added back, it takes them, the oldest first, and answers each.
    crate::pass(&gate, 8);
    let mark = rig.mark();
    agent(&rig, "maker", json!({})).await;
    assert_eq!(turns(&rig, mark, "agent.turn.started", "maker", 2).await, behind);
    for turn in &behind {
        let ended = rig.node().app.agents.wait(turn).await.unwrap();
        assert_eq!((ended.status.as_str(), ended.reply.as_str()), ("done", "Here it is."), "{ended:?}");
    }
}

#[tokio::test]
async fn what_waits_for_an_agent_stopped_with_hand_on_goes_to_another_of_its_role_and_is_kept_where_there_is_none()
 {
    let (rig, gate) = rig().await;
    agent(&rig, "first", json!({ "role": "worker", "on_stop": "hand_on" })).await;
    agent(&rig, "second", json!({ "role": "worker" })).await;
    // Of another role: never given what was the first's, and alone in its
    // own, what waits for it is kept where it is to be handed on.
    agent(&rig, "third", json!({ "role": "reviewer" })).await;
    let alone = asked_behind(&rig, "third", &["a", "b"]).await;
    let stopped = stop(&rig, "third", "?queue=hand_on").await;
    assert_eq!((&stopped["handed"], &stopped["kept"]), (&json!([]), &json!(1)), "{stopped}");
    assert_eq!(status_of(&rig, &alone[0]).await.0, "queued");
    let behind = asked_behind(&rig, "first", &["one", "two", "three"]).await;

    let mark = rig.mark();
    let stopped = stop(&rig, "first", "").await;
    let handed: Vec<(&str, &str)> = stopped["handed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (one["turn"].as_str().unwrap(), one["to"].as_str().unwrap()))
        .collect();
    assert_eq!(handed, [(behind[0].as_str(), "second"), (behind[1].as_str(), "second")], "{stopped}");
    // Each is said to be the other's, and it takes them, as its own are taken.
    let said = turns(&rig, mark, "agent.turn.handed", "second", 2).await;
    assert_eq!(said, behind);
    let first = rig.event("agent.turn.handed", |event| event.data["turn"] == behind[0].as_str()).await;
    assert_eq!((&first.data["from"], &first.data["project"]), (&json!("first"), &json!("shop")));
    crate::pass(&gate, 8);
    for turn in &behind {
        let ended = rig.node().app.agents.wait(turn).await.unwrap();
        assert_eq!((ended.slot.as_str(), ended.status.as_str()), ("second", "done"), "{ended:?}");
    }
}

#[tokio::test]
async fn an_agent_takes_what_waits_in_the_order_its_slot_says_changed_while_it_waits() {
    let (rig, gate) = rig().await;
    agent(&rig, "maker", json!({ "order": "people_first" })).await;
    // A message in hand, then messages and work a step gives it, mixed.
    let mark = rig.mark();
    rig.send("/api/channels/shop/messages", json!({ "body": "@maker first" })).await;
    turns(&rig, mark, "agent.turn.started", "maker", 1).await;
    let mark = rig.mark();
    let task = |n: usize| {
        format!(
            "blueprint: card-{n}\nsteps:\n  ask: {{ do: agent.task, with: {{ slot: maker, prompt: \"Card {n}.\" }} }}\n"
        )
    };
    let mut queued: Vec<String> = Vec::new();
    for (n, ask) in ["message", "task", "message", "task"].iter().enumerate() {
        match *ask {
            "task" => {
                let applied = rig.send("/api/apply", json!({ "source": task(n), "project": "shop" })).await;
                assert!(applied["error"].is_null(), "{applied}");
            }
            _ => {
                rig.send("/api/channels/shop/messages", json!({ "body": format!("@maker message {n}") }))
                    .await;
            }
        }
        queued = turns(&rig, mark, "agent.turn.queued", "maker", n + 1).await;
    }
    let [message, card, later, last] = [&queued[0], &queued[1], &queued[2], &queued[3]];

    // People first: of what waits, the oldest message, before the work that came after it.
    let mark = rig.mark();
    crate::pass(&gate, 1);
    assert_eq!(&turns(&rig, mark, "agent.turn.started", "maker", 1).await[0], message);

    // Changed while three wait, cards first from the next turn on: the work, then the message.
    agent(&rig, "maker", json!({ "order": "cards_first" })).await;
    assert_eq!(slot_of(&rig, "maker").await["order"], "cards_first");
    crate::pass(&gate, 8);
    let begun = turns(&rig, mark, "agent.turn.started", "maker", 4).await;
    assert_eq!(begun[1..].iter().collect::<Vec<_>>(), [card, last, later]);
    for turn in &queued {
        assert_eq!(rig.node().app.agents.wait(turn).await.unwrap().status, "done");
    }

    // An order that is none is refused, saying which there are.
    let (status, refused) = rig
        .call(
            Method::POST,
            "/api/agents",
            Some(&rig.token),
            Some(json!({ "name": "maker", "order": "newest" })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("`people_first`"), "{refused}");
}
