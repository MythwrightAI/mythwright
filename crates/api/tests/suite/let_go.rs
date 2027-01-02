//! A worker can finish its last turn without finishing the card.
use crate::Rig;
use crate::fleets::{add, card, change, given, shop};
use crate::lanes::{git, move_card, moved};
use crate::restarted::{Held, in_hand, rig};
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

async fn path(rig: &Rig, id: &str) -> Value {
    rig.read(&format!("/api/board/items/{id}/path")).await
}

async fn stop(rig: &Rig, name: &str) {
    let after = rig.mark();
    let (status, body) =
        rig.call(Method::DELETE, &format!("/api/agents/{name}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    rig.event("run.finished", move |e| {
        e.seq > after && e.data["flow"] == "on.go" && e.data["blueprint"] == "std/working@27"
    })
    .await;
}

async fn nobody(rig: &Rig, id: &str) {
    let mut changes = rig.follow("board.item.updated");
    crate::soon("the rule to clear the former worker", async {
        while !card(rig, id).await["assignee"].is_null() {
            changes.next().await.unwrap();
        }
    })
    .await;
    let shown = path(rig, id).await;
    assert_eq!(shown["status"], "doing");
    assert!(shown["now"]["holder"].is_null(), "{shown}");
    assert_eq!(shown["expected"][0]["who"], "");
    assert_eq!(shown["expected"][0]["says"], "waits: nobody is in the worker role");
    assert!(shown["past"].to_string().contains("shop-worker-"));
}

async fn left() -> (Rig, Held, String) {
    let (rig, mut held) = rig().await;
    let dir = shop(&rig, json!({"reviewers":0})).await;
    let (id, _) = in_hand(&rig, &mut held).await;
    let place = dir.join(".lanes").join(&id);
    std::fs::write(place.join("half.md"), "half done").unwrap();
    stop(&rig, "shop-worker-1").await;
    let stopped = path(&rig, &id).await;
    assert_eq!(stopped["expected"][0]["who"], "shop-worker-1");
    assert!(stopped["expected"][0]["says"].as_str().unwrap().contains("stopped"));
    change(&rig, "agents", "worker", json!({"count":0})).await;
    nobody(&rig, &id).await;
    assert_eq!(git(&place, &["branch", "--show-current"]), format!("lane/{id}"));
    assert_eq!(std::fs::read_to_string(place.join("half.md")).unwrap(), "half done");
    (rig, held, id)
}

async fn restored(rig: &Rig, held: &mut Held, id: &str) {
    change(rig, "agents", "worker", json!({"count":1})).await;
    held.until_asked("work", 2).await;
    held.work();
    moved(rig, id, "review", 0).await;
    let words = given(rig, "shop-worker-1").await;
    assert_eq!(words.len(), 2);
    assert!(words[1].contains("Nobody sent it back"), "{words:?}");
    let dir = rig.read("/api/projects/shop").await;
    let folder = std::path::Path::new(dir["path"].as_str().unwrap());
    assert_eq!(git(folder, &["show", &format!("lane/{id}:half.md")]), "half done");
}

#[tokio::test]
async fn a_role_filled_again_takes_the_work_left_in_the_lane() {
    let (rig, mut held, id) = left().await;
    restored(&rig, &mut held, &id).await;
}

#[tokio::test]
async fn a_role_filled_after_restart_takes_the_card_once() {
    let (mut rig, mut held, id) = left().await;
    rig.restart().await;
    nobody(&rig, &id).await;
    restored(&rig, &mut held, &id).await;
}

#[tokio::test]
async fn the_remaining_worker_takes_a_card_given_by_name() {
    let (rig, mut held) = rig().await;
    shop(&rig, json!({"workers":2,"reviewers":0})).await;
    let id = add(&rig, "A named worker", &[]).await;
    let (status, body) = rig
        .call(
            Method::PATCH,
            &format!("/api/board/items/{id}"),
            Some(&rig.token),
            Some(json!({"assignee":"agent:shop-worker-2"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    move_card(&rig, &id, "ready", None).await;
    held.until_asked("work", 1).await;
    stop(&rig, "shop-worker-2").await;
    change(&rig, "agents", "worker", json!({"count":1})).await;
    held.until_asked("work", 2).await;
    assert_eq!(card(&rig, &id).await["assignee"], "agent:shop-worker-1");
    held.work();
    moved(&rig, &id, "review", 0).await;
    assert_eq!(given(&rig, "shop-worker-1").await.len(), 1);
}

#[tokio::test]
async fn two_cards_left_are_taken_in_turn() {
    let (rig, mut held) = rig().await;
    shop(&rig, json!({"workers":2,"reviewers":0})).await;
    let (first, _) = in_hand(&rig, &mut held).await;
    let second = add(&rig, "Another cart", &[]).await;
    move_card(&rig, &second, "ready", None).await;
    held.until_asked("work", 2).await;
    stop(&rig, "shop-worker-1").await;
    stop(&rig, "shop-worker-2").await;
    change(&rig, "agents", "worker", json!({"count":0})).await;
    nobody(&rig, &first).await;
    nobody(&rig, &second).await;
    change(&rig, "agents", "worker", json!({"count":1})).await;
    held.until_asked("work", 3).await;
    assert_eq!(given(&rig, "shop-worker-1").await.len(), 2);
    held.work_once();
    held.until_asked("work", 4).await;
    held.work();
    for id in [first, second] {
        moved(&rig, &id, "review", 0).await;
    }
    assert_eq!(given(&rig, "shop-worker-1").await.len(), 3);
}

#[tokio::test]
async fn a_worker_finishing_its_last_turn_keeps_its_card() {
    let (rig, mut held) = rig().await;
    shop(&rig, json!({"reviewers":0})).await;
    let (id, _) = in_hand(&rig, &mut held).await;
    change(&rig, "agents", "worker", json!({"count":0})).await;
    assert_eq!(path(&rig, &id).await["now"]["holder"]["actor"], "agent:shop-worker-1");
    held.work();
    moved(&rig, &id, "review", 0).await;
    assert_eq!(held.asked("work"), 1);
}

#[tokio::test]
async fn a_removed_helpers_card_goes_to_the_role() {
    let (rig, mut held) = rig().await;
    shop(&rig, json!({"reviewers":0})).await;
    rig.send("/api/agents", json!({"name":"helper","project":"shop","role":"worker","adapter":"writer"}))
        .await;
    let id = add(&rig, "A helper's work", &[]).await;
    let (status, body) = rig
        .call(
            Method::PATCH,
            &format!("/api/board/items/{id}"),
            Some(&rig.token),
            Some(json!({"assignee":"agent:helper"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    move_card(&rig, &id, "ready", None).await;
    held.until_asked("work", 1).await;
    stop(&rig, "helper").await;
    rig.send("/api/agents/helper/remove", json!({})).await;
    held.until_asked("work", 2).await;
    assert_eq!(card(&rig, &id).await["assignee"], "agent:shop-worker-1");
    held.work();
    moved(&rig, &id, "review", 0).await;
    assert_eq!(given(&rig, "shop-worker-1").await.len(), 1);
}

/// The same lane, left by a stage of a version that did not notice the
/// disappearance (25), with the old assignment planted while the daemon is
/// down and no event to help it. It proves that the start carries the stage
/// over, and that the stage carried over looks for the card and gives it on:
/// the stage is on 25 whole, its text's revision with it, since one left with
/// the later revision is taken for current and is never carried.
pub(crate) async fn upgrade() {
    let (mut rig, mut held) = rig().await;
    shop(&rig, json!({"workers":2,"reviewers":0})).await;
    let (id, _) = in_hand(&rig, &mut held).await;
    let who = card(&rig, &id).await["assignee"].as_str().unwrap().to_owned();
    stop(&rig, who.strip_prefix("agent:").unwrap()).await;
    let row = crate::fleets::row(&rig, "stages", "work").await;
    let file = rig.kept_in("shop");
    rig.stop().await;
    let was = "behaviour:std/working@25";
    let edit = format!(
        "behaviour = 'std/working@25', source = '{was}', revision = '{}'",
        kernel::text::revision(was)
    );
    assert_eq!(crate::upgraded::left_as(&rig, &format!("working-{row}"), &edit), 1);
    let db = rusqlite::Connection::open(file).unwrap();
    assert_eq!(
        db.execute("UPDATE records SET data=json_set(data, '$.assignee', 'agent:former') WHERE id=?1", [&id])
            .unwrap(),
        1
    );
    drop(db);
    rig.start().await;
    held.until_asked("work", 2).await;
    let of = runner::ProcessFilter { behaviour: Some("std/working".into()), limit: 10, ..Default::default() };
    let stages = rig.node().app.engine.processes(of).await.unwrap();
    let runs: Vec<&str> = stages.iter().map(|stage| stage.behaviour.as_str()).collect();
    assert_eq!(runs, ["std/working@27"], "the stage was not carried over");
    held.work();
    moved(&rig, &id, "review", 0).await;
    assert_eq!(held.asked("work"), 2);
}

/// Stops an agent that has no turn in hand, as a person does.
async fn stop_idle(rig: &Rig, name: &str) {
    let (status, body) =
        rig.call(Method::DELETE, &format!("/api/agents/{name}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

/// Waits until the card, given again after `mark` with nobody there to take it, is left for a person, and holds
/// what is said of that: once, on its path, and with no run of the stage that works cards failed.
async fn left_to_nobody(rig: &Rig, id: &str, mark: u64) {
    let of_the_stage = |event: &kernel::Event| {
        event.data["blueprint"].as_str().is_some_and(|name| name.starts_with("std/working@"))
    };
    let left = tokio::select! {
        biased;
        failed = rig.event("run.failed", |event| of_the_stage(event)) => panic!("{}", failed.data),
        left = rig.event("card.left", |event| event.seq > mark && event.data["card"] == id) => left,
    };
    assert_eq!(left.data["as"], "nobody", "{}", left.data);
    rig.event("run.finished", |event| {
        event.seq > left.seq && of_the_stage(event) && event.data["flow"] == "on.go"
    })
    .await;
    let since =
        |topics: &str| journal::EventQuery { topics: topics.into(), after: mark, ..Default::default() };
    let said = rig.said(since("card.left")).await;
    assert_eq!(said.iter().filter(|event| event.data["card"] == id).count(), 1, "said once");
    let all = journal::EventQuery { topics: "run.failed".into(), ..Default::default() };
    let failed: Vec<Value> =
        rig.said(all).await.into_iter().filter(|event| of_the_stage(event)).map(|event| event.data).collect();
    assert!(failed.is_empty(), "{failed:?}");
    let shown = path(rig, id).await;
    let stay = shown["past"].as_array().unwrap().last().unwrap();
    assert_eq!((&stay["column"], &stay["went"]), (&json!("doing"), &json!("left")), "{shown}");
}

/// A card whose only worker was stopped by hand as it worked it, so that it was left once.
async fn left_by_its_only_worker() -> (Rig, Held, String) {
    let (rig, mut held) = rig().await;
    shop(&rig, json!({"reviewers":0})).await;
    let (id, _) = in_hand(&rig, &mut held).await;
    stop(&rig, "shop-worker-1").await;
    rig.event("card.left", |event| event.data["card"] == id.as_str()).await;
    (rig, held, id)
}

#[tokio::test]
async fn a_card_put_back_in_ready_with_its_only_worker_stopped_is_left_for_a_person_and_said_to_be() {
    let (rig, _held, id) = left_by_its_only_worker().await;
    move_card(&rig, &id, "draft", None).await;
    let mark = rig.mark();
    move_card(&rig, &id, "ready", Some("Go on from where it was left.")).await;
    left_to_nobody(&rig, &id, mark).await;
}

#[tokio::test]
async fn a_card_given_to_nobody_and_put_back_in_ready_with_its_only_worker_stopped_is_left_for_a_person() {
    let (rig, _held, id) = left_by_its_only_worker().await;
    move_card(&rig, &id, "draft", None).await;
    let nobody = json!({ "assignee": null });
    let (status, body) =
        rig.call(Method::PATCH, &format!("/api/board/items/{id}"), Some(&rig.token), Some(nobody)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let mark = rig.mark();
    move_card(&rig, &id, "ready", Some("Go on from where it was left.")).await;
    left_to_nobody(&rig, &id, mark).await;
}

#[tokio::test]
async fn a_card_answered_in_doing_with_its_only_worker_stopped_is_left_for_a_person_and_said_to_be() {
    let asks = ["swallow", "say", "Which total: with tax, or without?", "say", "DECISION: ask"];
    let (rig, _) = crate::rows::rig_whose_worker(&asks).await;
    shop(&rig, json!({"reviewers":0})).await;
    let id = add(&rig, "Add a total", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let asked = rig.event("card.asked", |event| event.data["card"] == id.as_str()).await.seq;
    crate::lanes::at_rest(&rig, asked).await;
    stop_idle(&rig, "shop-worker-1").await;
    let mark = rig.mark();
    rig.send(&format!("/api/records/{id}/comments"), json!({ "body": "Without tax." })).await;
    left_to_nobody(&rig, &id, mark).await;
}

#[tokio::test]
async fn a_worker_let_go_after_a_blocked_turn_no_longer_holds_the_card() {
    let (rig, _) =
        crate::rows::rig_whose_worker(&["swallow", "say", "The frame is done.", "say", "DECISION: blocked"])
            .await;
    shop(&rig, json!({"reviewers":0})).await;
    let id = add(&rig, "A frame", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    rig.event("card.left", |_| true).await;
    assert_eq!(card(&rig, &id).await["assignee"], "agent:shop-worker-1");
    change(&rig, "agents", "worker", json!({"count":0})).await;
    nobody(&rig, &id).await;
}
