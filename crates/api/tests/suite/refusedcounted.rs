//! What an agent is refused is counted by where the refusal came from
//! (`agents::refusals`): its program's own asking, as its package says its
//! program tells it; the daemon refusing what its key asked; and a person
//! asked for a change it may not make. Each is an `agent.refused` event and
//! the measurement of that name, by agent, program, source and kind, and
//! neither holds anything it was asked with.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{rig as fleet_rig, row, shop};

/// How many of `agent.refused` were measured, by source and kind, for the agent `slot`.
async fn counted(rig: &Rig, slot: &str) -> Vec<(String, String, String, u64)> {
    rig.node().app.journal.flush_metrics().await.unwrap();
    let answer = rig.read("/api/metrics?name=agent.refused&by=slot,adapter,source,kind").await;
    let mut all: Vec<(String, String, String, u64)> = answer["series"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["labels"]["slot"] == slot)
        .map(|one| {
            let said = |label: &str| one["labels"][label].as_str().unwrap_or_default().to_string();
            (said("adapter"), said("source"), said("kind"), one["total"]["count"].as_u64().unwrap())
        })
        .collect();
    all.sort();
    all
}

/// What `agent.refused` said of `slot`, each event's data.
async fn said_of(rig: &Rig, slot: &str) -> Vec<Value> {
    let query = journal::EventQuery { topics: "agent.refused".into(), ..Default::default() };
    let all = rig.said(query).await;
    all.iter().filter(|event| event.data["slot"] == slot).map(|event| event.data.clone()).collect()
}

#[tokio::test]
async fn what_the_daemon_refused_an_agent_and_what_it_asked_a_person_for_are_counted_and_nothing_it_asked_with()
 {
    let (rig, _at) = fleet_rig().await;
    shop(&rig, json!({})).await;
    let worker = std::fs::read_to_string(rig.dir.join("data/slots/shop-worker-1/token")).unwrap();
    let worker = worker.trim();
    let program = rig.read("/api/agents").await["agents"]
        .as_array()
        .unwrap()
        .iter()
        .find(|agent| agent["name"] == "shop-worker-1")
        .map(|agent| agent["adapter"].as_str().unwrap().to_string())
        .unwrap();

    // Its own row is not its to ask for: the daemon refuses it.
    let own = row(&rig, "agents", "worker").await;
    let asked = json!({ "record": own, "set": { "wall": "off" }, "why": "a secret build" });
    let (status, _) = rig.call(Method::POST, "/api/asked", Some(worker), Some(asked)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    // Another's, which takes more than it holds: a person is asked.
    let reviewer = row(&rig, "agents", "reviewer").await;
    let asked = json!({ "record": reviewer, "set": { "wall": "off" }, "why": "a secret build" });
    let (status, came) = rig.call(Method::POST, "/api/asked", Some(worker), Some(asked)).await;
    assert_eq!((status, came["came"].as_str()), (StatusCode::OK, Some("asked")), "{came}");
    // And what it may do is not counted.
    let (status, _) = rig.call(Method::GET, "/api/projects", Some(worker), None).await;
    assert_eq!(status, StatusCode::OK);

    assert_eq!(
        counted(&rig, "shop-worker-1").await,
        vec![
            (program.clone(), "person".into(), "record".into(), 1),
            (program.clone(), "scopes".into(), "POST /api/asked".into(), 1),
        ]
    );
    let said = said_of(&rig, "shop-worker-1").await;
    assert_eq!(said.len(), 2, "{said:?}");
    for one in &said {
        assert_eq!(one["program"], json!(program), "{one}");
        assert_eq!(one["project"], "shop", "{one}");
        assert!(!one.to_string().contains("secret") && !one.to_string().contains(&own), "{one}");
    }
}

#[tokio::test]
async fn what_an_agents_program_said_it_was_refused_is_counted_by_its_program_and_the_tool() {
    let rig = crate::permitted::factory("edit").await;
    std::fs::write(rig.dir.join("refuse"), "").unwrap();
    crate::permitted::worked(&rig, "Run the tests").await;
    assert_eq!(
        counted(&rig, "shop-worker-1").await,
        vec![("minded".into(), "asked".into(), "Bash".into(), 2)]
    );
    let said = said_of(&rig, "shop-worker-1").await;
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!((said[0]["source"].as_str(), said[0]["count"].as_u64()), (Some("asked"), Some(2)));
    assert!(said[0]["turn"].is_string(), "{}", said[0]);
}
