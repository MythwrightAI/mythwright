//! The list of agents a page reads as it starts (`GET /api/agents`), read in as few questions as it can (card 1319):
//! every instance alive read once for both whose each agent is and what it activates, and each file that keeps turns
//! asked once for what all the agents have in hand, where it was asked once for each agent. What it says of each is
//! what that agent's own readings say.

use std::time::{Duration, Instant};

use kernel::Principal;
use serde_json::{Value, json};

use crate::Rig;

/// The files that keep turns, the factory's own among them, and the agents: the size of the factory the review found
/// a reload held up by (`docs/build-times.md`, *A cached reload*).
const JOURNALS: usize = 22;
const AGENTS: usize = 20;

/// The least of three timings of `read`.
async fn quickest<F, T>(mut read: impl FnMut() -> F) -> Duration
where
    F: std::future::Future<Output = T>,
{
    let mut best = Duration::MAX;
    for _ in 0..3 {
        let began = Instant::now();
        read().await;
        best = best.min(began.elapsed());
    }
    best
}

#[tokio::test]
async fn the_list_of_agents_says_of_each_what_its_own_readings_say_asking_each_file_once_for_all_of_them() {
    let mut gates = Vec::new();
    let rig = Rig::with("api-agentslisted", |config, dir| {
        for name in ["maker", "drawer"] {
            let pipe = dir.join(format!("gate-{name}"));
            crate::hold(&pipe);
            let does = ["swallow", "held", &pipe.to_string_lossy(), name, "say", "Here it is."];
            config.adapters.push((format!("waiter-{name}"), crate::standin::argv(&does)));
            gates.push(pipe);
        }
    })
    .await;
    let rig = Rig::owned(rig).await;
    let agents = &rig.node().app.agents;
    // Where every project is kept in the factory's one journal (PROJECT_JOURNALS=one) there is one file whatever the
    // projects, so the projects are counted, not the files, and the loop is bounded either way.
    let files = if crate::one_journal() { 1 } else { JOURNALS };
    let mut nth = 0;
    while nth + 1 < JOURNALS || agents.every_turns().len() < files {
        assert!(nth < 4 * JOURNALS, "{nth} projects made and still {} files", agents.every_turns().len());
        nth += 1;
        rig.send("/api/projects", json!({ "name": format!("Shop {nth}"), "set_up": [] })).await;
    }
    assert_eq!(agents.every_turns().len(), files, "a file of its own for each project, or the one journal");
    rig.send("/api/channels", json!({ "name": "talk" })).await;
    // Two with turns in hand, one of a project and one of none, so of two files; the rest idle, which nothing is known
    // of, so that any file may hold a turn of theirs.
    rig.send(
        "/api/agents",
        json!({ "name": "maker", "adapter": "waiter-maker", "channel": "talk", "project": "shop-1" }),
    )
    .await;
    rig.send("/api/agents", json!({ "name": "drawer", "adapter": "waiter-drawer", "channel": "talk" })).await;
    for one in 1..=AGENTS - 2 {
        let project = format!("shop-{}", (one % nth) + 1);
        rig.send("/api/agents", json!({ "name": format!("helper-{one}"), "project": project })).await;
    }
    let before = rig.mark();
    let mut queued = Vec::new();
    for name in ["maker", "drawer"] {
        rig.send("/api/channels/talk/messages", json!({ "body": format!("@{name} three palettes, please") }))
            .await;
        rig.event("agent.turn.started", move |event| event.seq > before && event.data["slot"] == name).await;
        let second =
            rig.send("/api/channels/talk/messages", json!({ "body": format!("@{name} and a fourth") })).await;
        let turn = rig
            .event("agent.turn.queued", move |event| {
                event.seq > before && event.data["reply_to"] == second["id"]
            })
            .await;
        queued.push(turn.data["turn"].clone());
    }

    let list = rig.read("/api/agents").await;
    let listed = list["agents"].as_array().unwrap();
    assert_eq!(listed.len(), AGENTS, "{list}");
    // What each of its own readings says, one agent at a time, as the list was read before it was read at once.
    let app = &rig.node().app;
    let (brought, activating) =
        (agents.bringing(&app.engine).await.unwrap(), agents.activating(&app.engine).await.unwrap());
    let by = Principal::system();
    for one in listed {
        let name = one["name"].as_str().unwrap();
        match brought.get(name) {
            Some(::agents::Brought::By(by)) => assert_eq!(one["held_by"], json!(by.key), "{name}: {one}"),
            Some(::agents::Brought::Own(own)) => {
                assert_eq!(one["instance"], json!(own.id), "{name}: {one}");
                let template = own.params.get("template").cloned().unwrap_or(Value::Null);
                assert_eq!(one["template"], template, "{name}: {one}");
            }
            _ => assert!(one.get("held_by").is_none() && one.get("instance").is_none(), "{name}: {one}"),
        }
        assert_eq!(one.get("activates"), activating.get(name), "{name}: {one}");
        let hand = agents.at_hand(name, &by).await.unwrap();
        assert_eq!(one.get("working").cloned().unwrap_or(Value::Null), json!(hand.working), "{name}: {one}");
        assert_eq!(one.get("waiting").cloned().unwrap_or(json!([])), json!(hand.waiting), "{name}: {one}");
    }
    for (name, turn) in ["maker", "drawer"].iter().zip(&queued) {
        let one = listed.iter().find(|one| one["name"] == *name).unwrap();
        assert!(one["working"]["turn"].is_string(), "{name} is at work: {one}");
        assert_eq!(one["waiting"][0]["turn"], *turn, "{name} has one waiting: {one}");
    }

    // At once, each file is asked one question for all twenty; one at a time, twenty: the first is held to half the
    // second's time at most, each the quickest of three, and the list to a time the debug build makes on a busy machine.
    let slots = agents.slots().await.unwrap();
    let shown: Vec<_> = slots.iter().collect();
    let at_once = quickest(|| agents.at_hand_of_each(&shown, &by)).await;
    let each = quickest(|| async {
        for slot in &shown {
            agents.at_hand(&slot.name, &by).await.unwrap();
        }
    })
    .await;
    let read = quickest(|| rig.read("/api/agents")).await;
    println!(
        "{AGENTS} agents, {JOURNALS} files: in hand at once {at_once:?}, one at a time {each:?}; the list {read:?}"
    );
    assert!(at_once * 2 <= each, "at once {at_once:?}, one at a time {each:?}");
    assert!(read < Duration::from_secs(2), "the list took {read:?}");

    // Let go, each answers both and nothing is left in hand.
    let mark = rig.mark();
    for (gate, turn) in gates.iter().zip(&queued) {
        crate::let_go("an agent to be waiting at its gate", gate).await;
        crate::let_go("an agent to be waiting at its gate again", gate).await;
        let last = turn.clone();
        rig.event("agent.turn.finished", move |event| event.seq > mark && event.data["turn"] == last).await;
    }
}
