//! What the list of agents says each has in hand and waiting
//! (`/api/agents`, `working` and `waiting`), and what the turn events say
//! of the messages they answer: a page opened after an agent began is
//! told it is at work, and which messages wait for it in what order.

use serde_json::{Value, json};

use crate::Rig;

/// What the list says of `name`.
async fn listed(rig: &Rig, name: &str) -> Value {
    let all = rig.read("/api/agents").await;
    all["agents"].as_array().unwrap().iter().find(|one| one["name"] == name).cloned().unwrap()
}

#[tokio::test]
async fn the_list_of_agents_says_what_each_is_at_and_which_messages_wait_for_it_until_each_is_answered() {
    let mut gate = None;
    let rig = Rig::with("api-athand", |config, dir| {
        let pipe = dir.join("gate");
        crate::hold(&pipe);
        let does = ["swallow", "held", &pipe.to_string_lossy(), "maker", "say", "Here it is."];
        config.adapters.push(("waiter".into(), crate::standin::argv(&does)));
        gate = Some(pipe);
    })
    .await;
    let (rig, gate) = (Rig::owned(rig).await, gate.unwrap());
    rig.send("/api/channels", json!({ "name": "shop" })).await;
    rig.send("/api/agents", json!({ "name": "maker", "adapter": "waiter", "channel": "shop" })).await;
    let idle = listed(&rig, "maker").await;
    assert!(idle.get("working").is_none() && idle.get("waiting").is_none(), "{idle}");

    let before = rig.mark();
    let first =
        rig.send("/api/channels/shop/messages", json!({ "body": "@maker three palettes, please" })).await;
    let started = rig
        .event("agent.turn.started", move |event| event.seq > before && event.data["slot"] == "maker")
        .await;
    // What began says the message it answers.
    assert_eq!(started.data["reply_to"], first["id"], "{:?}", started.data);
    let second = rig.send("/api/channels/shop/messages", json!({ "body": "@maker and a fourth" })).await;
    let queued = rig
        .event("agent.turn.queued", move |event| event.seq > before && event.data["reply_to"] == second["id"])
        .await;
    assert_eq!(queued.data["channel"], started.data["channel"], "{:?}", queued.data);

    // Read now, as a page opened after it began reads it.
    let at = listed(&rig, "maker").await;
    let (working, waiting) = (&at["working"], &at["waiting"]);
    assert_eq!((&working["turn"], &working["reply_to"]), (&started.data["turn"], &first["id"]), "{at}");
    assert!(working["started"].is_i64() && working["channel"].is_string(), "{at}");
    assert_eq!(waiting.as_array().map(Vec::len), Some(1), "{at}");
    assert_eq!(
        (&waiting[0]["turn"], &waiting[0]["reply_to"]),
        (&queued.data["turn"], &queued.data["reply_to"]),
        "{at}"
    );

    // Let go, the first is answered and the second taken up; let go again, nothing is in hand.
    crate::let_go("the agent to be waiting at its hold", &gate).await;
    let next = queued.data["turn"].clone();
    rig.event("agent.turn.started", move |event| event.seq > before && event.data["turn"] == next).await;
    let at = listed(&rig, "maker").await;
    assert_eq!(at["working"]["turn"], queued.data["turn"], "{at}");
    assert!(at.get("waiting").is_none(), "{at}");
    crate::let_go("the agent to be waiting at its hold again", &gate).await;
    let last = queued.data["turn"].clone();
    rig.event("agent.turn.finished", move |event| event.seq > before && event.data["turn"] == last).await;
    let at = listed(&rig, "maker").await;
    assert!(at.get("working").is_none() && at.get("waiting").is_none(), "{at}");
}
