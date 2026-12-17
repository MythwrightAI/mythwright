//! One project's work stopped and started again by a press (decision 0048), with a fleet at work: its agent's turn is
//! ended where it is and begun again once, as it is started; a command of a blueprint of its own runs again from its
//! start; its board goes on meanwhile, and what is moved there begins nothing; what a person asks an agent themself is
//! answered; a key that may do this and nothing else does it, and is said; and a daemon stopped meanwhile keeps it so.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, change, given, shop};
use crate::kept::{key, person};
use crate::lanes::{git, move_card, moved};
use crate::restarted::{in_hand, rig};

async fn press(rig: &Rig, token: &str, body: Value) -> (StatusCode, Value) {
    rig.call(Method::POST, "/api/projects/shop/work", Some(token), Some(body)).await
}

async fn stands(rig: &Rig) -> Value {
    rig.read("/api/projects/shop/work").await["stopped"].clone()
}

/// How many turns of `slot` there are with `status`.
async fn turns(rig: &Rig, slot: &str, status: &str) -> usize {
    let all = rig.node().app.agents.turns(slot, 100).await.unwrap();
    all.iter().filter(|turn| turn.status == status).count()
}

#[tokio::test]
async fn a_projects_work_stopped_with_a_card_in_hand_is_kept_and_taken_up_once_as_it_is_started() {
    if crate::kept_ways::one_journal() {
        return;
    }
    let (mut rig, mut held) = rig().await;
    let dir = shop(&rig, json!({ "reviewers": 0 })).await;
    // Even a turn whose program outlives the daemon is ended, and one that was to be left after a restart is begun
    // again: it is no restart.
    change(&rig, "agents", "worker", json!({ "outlives": "on" })).await;
    change(&rig, "stages", "work", json!({ "after_restart": "leave" })).await;
    let (id, asked) = in_hand(&rig, &mut held).await;

    let (status, now) = press(&rig, &rig.token, json!({ "stop": true, "wait": true })).await;
    assert_eq!(status, StatusCode::OK, "{now}");
    assert_eq!(
        (&now["stopped"]["stands"], &now["stopped"]["by_name"]),
        (&json!("held"), &json!("Ada")),
        "{now}"
    );
    assert!(now.get("said").is_none(), "std/pause did it: {now}");
    let ended = rig.event("project.held", |event| event.data["project"] == "shop").await;
    assert!(ended.data["ended"].to_string().contains("shop-worker-1's turn"), "{}", ended.data);
    assert_eq!(
        (turns(&rig, "shop-worker-1", "running").await, turns(&rig, "shop-worker-1", "queued").await),
        (0, 1)
    );

    // Its board goes on: another card is added and made ready, and nobody is given it. And the daemon is started again.
    let other = add(&rig, "Add a till", &[]).await;
    move_card(&rig, &other, "ready", None).await;
    rig.restart().await;
    assert_eq!(stands(&rig).await["stands"], "held", "it is held still");
    assert_eq!(rig.read(&format!("/api/records/{other}")).await["data"]["status"], "ready");
    let listed = rig.read("/api/projects").await;
    let listed =
        listed["projects"].as_array().unwrap().iter().find(|one| one["id"] == "shop").unwrap().clone();
    assert_eq!(listed["stopped"]["by_name"], "Ada", "said with the project: {listed}");
    assert_eq!(held.asked("work"), 1, "nothing was begun");
    // Somebody who applies something for it is told why not.
    let apply =
        json!({ "blueprint": "std/run", "project": "shop", "params": { "project": "shop", "item": id } });
    let (status, refused) = rig.post("/api/apply", apply).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(refused.to_string().contains("project start shop"), "{refused}");

    let (status, now) = press(&rig, &rig.token, json!({ "stop": false })).await;
    assert_eq!((status, &now["started"]), (StatusCode::OK, &json!(true)), "{now}");
    held.until_asked("work", 2).await;
    held.work();
    moved(&rig, &id, "review", asked).await;
    moved(&rig, &other, "review", asked).await;
    assert!(git(&dir, &["log", "--format=%s", "-1", &format!("lane/{id}")]).starts_with(&format!("{id}: ")));
    assert_eq!(given(&rig, "shop-worker-1").await.len(), 2, "a turn a card, each once");
    assert_eq!(held.asked("work"), 3, "the one that was ended was begun once more");
    assert!(stands(&rig).await.is_null());
}

#[tokio::test]
async fn what_a_person_asks_an_agent_themself_is_answered_while_the_work_is_stopped_and_what_work_asks_waits()
{
    if crate::kept_ways::one_journal() {
        return;
    }
    let (rig, mut held) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    let agent = json!({ "name": "scout", "adapter": "builtin", "project": "shop", "channel": "shop", "scopes": ["channels"] });
    rig.send("/api/agents", agent).await;
    let token = std::fs::read_to_string(rig.dir.join("data/slots/scout/token")).unwrap();
    let (_, now) = press(&rig, &rig.token, json!({ "stop": true, "wait": true })).await;
    assert_eq!(now["stopped"]["stands"], "held", "{now}");

    // Ada speaks to the worker in the channel: its turn is begun, and goes on though the work is stopped.
    let said =
        rig.send("/api/channels/shop/messages", json!({ "body": "@shop-worker-1 how is it going?" })).await;
    let message = said["id"].as_str().or(said["message"]["id"].as_str()).unwrap().to_string();
    let asked = message.clone();
    rig.event("agent.turn.started", move |event| event.data["reply_to"] == asked.as_str()).await;
    held.until_asked("work", 1).await;
    held.work();
    rig.event("agent.turn.finished", move |event| event.data["reply_to"] == message.as_str()).await;

    // The same words said by an agent are work, and wait.
    let mark = rig.mark();
    let body = json!({ "body": "@shop-worker-1 how is it going? This is urgent" });
    let (status, said) =
        rig.call(Method::POST, "/api/channels/shop/messages", Some(token.trim()), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    rig.event("agent.turn.queued", |event| event.seq > mark && event.data["slot"] == "shop-worker-1").await;
    assert_eq!(turns(&rig, "shop-worker-1", "queued").await, 1);
    let (_, now) = press(&rig, &rig.token, json!({ "stop": false })).await;
    assert_eq!(now["started"], true, "{now}");
    rig.event("agent.turn.started", |event| event.seq > mark && event.data["slot"] == "shop-worker-1").await;
}

#[tokio::test]
async fn a_key_that_holds_this_alone_stops_and_starts_the_work_and_does_nothing_else_and_the_record_says_whose_it_is()
 {
    if crate::kept_ways::one_journal() {
        return;
    }
    let (rig, _held) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    let app = key(&rig, &rig.token, &["projects:hold"]).await;
    let (status, refused) = rig.call(Method::GET, "/api/projects", Some(&app), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let (status, now) = press(&rig, &app, json!({ "stop": true, "for": "1h" })).await;
    assert_eq!(status, StatusCode::OK, "{now}");
    let holding = rig.event("project.holding", |event| event.data["project"] == "shop").await;
    assert_eq!(holding.data["by_name"], "Ada", "the person who pressed: {}", holding.data);
    assert!(holding.data["through"] == "key" && holding.data["until"].is_i64(), "{}", holding.data);
    rig.event("project.held", |event| event.data["project"] == "shop").await;
    let (status, now) = press(&rig, &app, json!({ "stop": false })).await;
    assert_eq!((status, &now["started"]), (StatusCode::OK, &json!(true)), "{now}");

    // Somebody who does not hold it is refused, and one who does not open the project is not told of it.
    let nell = person(&rig, "Nell").await;
    let reads = key(&rig, &nell.token, &["projects:read"]).await;
    let (status, refused) = press(&rig, &reads, json!({ "stop": true })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(stands(&rig).await.is_null());
}
