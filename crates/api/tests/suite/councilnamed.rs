//! A council's name said in its channel tells those it seats, through a session it holds, or the message is answered
//! that it does not: nobody waits on a session that is never held. A council whose process does not run hears
//! nothing, so the factory says under the message that nobody was asked, why, and the seats to name instead; one that
//! runs, named by an agent it does not take asks from, says so itself (`std/council` 15).

use reqwest::StatusCode;
use serde_json::{Value, json};

use crate::Rig;

const APPROVES: &[&str] = &["read", "say", "Looks right.", "say", "DECISION: approve"];

/// A node whose agents' program approves, the project `shop` with its channel, the agents `ann` and `helper`, and the
/// council `review` with `ann` its seat, in `#shop`: the council's process, each agent's credential, and where the
/// node keeps its data.
async fn shop(label: &str) -> (Rig, String, String, std::path::PathBuf) {
    let mut data = std::path::PathBuf::new();
    let rig = Rig::with(label, |config, _| {
        config.adapters.push(("approves".into(), crate::standin::argv(APPROVES)));
        data = config.data_dir.clone();
    })
    .await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
    for name in ["ann", "helper"] {
        let agent = json!({ "name": name, "adapter": "approves", "project": "shop", "channel": "shop",
            "scopes": ["channels", "projects:read"] });
        rig.send("/api/agents", agent).await;
    }
    let params = json!({ "channel": "shop", "name": "review", "seats": ["agent:ann"] });
    let applied =
        json!({ "blueprint": "std/council", "key": "council-shop-review", "params": params, "wait": true });
    let (status, applied) = rig.post("/api/apply", applied).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    let council = applied["instance"].as_str().unwrap().to_string();
    let helper = std::fs::read_to_string(rig.dir.join("data/slots/helper/token")).unwrap().trim().to_string();
    (rig, council, helper, data)
}

/// Waits for what is said under the message `id` by `author`: its words.
async fn answered_under(rig: &Rig, id: &str, author: &str) -> String {
    let said = rig
        .event("channel.message", |event| {
            event.data["thread"] == id
                && event.data["author"].as_str().is_some_and(|by| by.starts_with(author))
        })
        .await;
    said.data["body"].as_str().unwrap_or_default().to_string()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_council_whose_process_failed_named_in_its_channel_is_answered_that_nobody_was_asked_with_why_and_its_seats()
 {
    let (mut rig, council, _, data) = shop("api-councilnamed-failed").await;
    // Its text taken away, it fails as the next start takes it up, and is a member of its channel still.
    rig.stop().await;
    crate::watched::its_text_gone(&data, &council);
    rig.start().await;
    let row = rig.read(&format!("/api/processes/{council}")).await;
    assert_eq!(row["instance"]["status"], "failed", "{row}");
    let asked =
        rig.send("/api/channels/shop/messages", json!({ "body": "@review a look at shop-12?" })).await;
    let id = asked["id"].as_str().unwrap().to_string();
    let said = answered_under(&rig, &id, "conductor:").await;
    assert!(
        said.starts_with(
            "The council review was not asked, and nobody it seats was told: its process failed"
        ),
        "{said}"
    );
    assert!(said.ends_with("To ask its seats, name them: ann."), "{said}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_agent_a_council_does_not_take_asks_from_is_answered_under_its_message_that_it_held_no_session() {
    let (rig, _, helper, _) = shop("api-councilnamed-asker").await;
    let answer = rig
        .client
        .post(format!("{}/api/channels/shop/messages", rig.url))
        .bearer_auth(&helper)
        .json(&json!({ "body": "@review a look at shop-12?" }))
        .send()
        .await
        .unwrap();
    assert_eq!(answer.status(), StatusCode::OK);
    let asked: Value = answer.json().await.unwrap();
    let id = asked["id"].as_str().unwrap().to_string();
    let said = answered_under(&rig, &id, "council:review").await;
    assert_eq!(
        said,
        "The council review was not asked, and held no session: it is asked by people alone (its `askers`), and \
         helper is not among them. To ask its seats, name them: ann."
    );
    let processes = rig.read("/api/processes?limit=200").await;
    let key = format!("council-review-{id}");
    assert!(
        !processes["instances"].as_array().unwrap().iter().any(|one| one["key"] == key.as_str()),
        "no session"
    );
    // What it said names nobody it seats with an `@`, so asks nobody.
    assert_eq!(crate::sat::turns_of(&rig, "ann").await, 0);
}
