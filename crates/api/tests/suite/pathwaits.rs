//! Why a card waits, told from the `waits` of its path alone (`GET
//! /api/board/items/{id}/path`), with the fleet that ships at work: its
//! project's work stopped, the cards it is behind, a role with nobody, the
//! limit of cards at once, and a question of its worker's. What the path's
//! sentence says is not read here: it is made from this field.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, card, change, shop};
use crate::lanes::{move_card, moved};
use crate::restarted::{in_hand, rig};

async fn waits(rig: &Rig, id: &str) -> Value {
    let path = rig.read(&format!("/api/board/items/{id}/path")).await;
    assert!(path.get("waits").is_some(), "said even where it waits for nothing: {path}");
    path["waits"].clone()
}

async fn press(rig: &Rig, mut body: Value) -> Value {
    body["project"] = json!("shop");
    let (status, now) = rig.call(Method::POST, "/api/work", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{now}");
    now
}

#[tokio::test]
async fn a_card_of_a_stopped_project_says_who_stopped_it_and_not_that_a_worker_is_missing() {
    if crate::kept_ways::one_journal() {
        return;
    }
    let (rig, _held) = rig().await;
    shop(&rig, json!({ "workers": 0, "reviewers": 0 })).await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let nobody = json!({ "for": "role", "role": "worker", "person": false });
    assert_eq!(waits(&rig, &id).await, nobody);

    let now = press(&rig, json!({ "to": "stopped", "wait": true })).await;
    let stopped = &now["stopped"];
    assert_eq!(stopped["by_name"], "Ada", "{now}");
    let said = json!({
        "for": "stopped", "by": stopped["by"], "by_name": "Ada", "since": stopped["since"], "until": null,
    });
    assert_eq!(waits(&rig, &id).await, said);

    // Started again, it says what holds it now, and nobody wrote anything on the card.
    press(&rig, json!({ "to": "on" })).await;
    assert_eq!(waits(&rig, &id).await, nobody);
}

#[tokio::test]
async fn a_card_behind_two_others_names_them_until_each_is_done() {
    let (rig, _held) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    let (floor, walls) = (add(&rig, "Lay the floor", &[]).await, add(&rig, "Paint", &[]).await);
    let id = add(&rig, "Put the shelves up", &[&floor, &walls]).await;
    move_card(&rig, &id, "ready", None).await;
    let behind = |ids: &[&str]| {
        let cards: Vec<Value> = ids.iter().map(|id| json!({ "card": id, "until": "done" })).collect();
        json!({ "for": "cards", "cards": cards, "unread": 0 })
    };
    assert_eq!(waits(&rig, &id).await, behind(&[&floor, &walls]));
    move_card(&rig, &floor, "done", None).await;
    assert_eq!(waits(&rig, &id).await, behind(&[&walls]));
}

#[tokio::test]
async fn a_card_that_waits_its_turn_names_the_limit_and_the_card_being_worked() {
    let (rig, mut held) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    let (first, asked) = in_hand(&rig, &mut held).await;
    assert_eq!(waits(&rig, &first).await, Value::Null, "it is being worked");
    let second = add(&rig, "Add a till", &[]).await;
    move_card(&rig, &second, "ready", None).await;
    let behind = json!([{ "card": first, "agent": "shop-worker-1" }]);
    assert_eq!(
        waits(&rig, &second).await,
        json!({ "for": "turn", "role": "worker", "limit": 1, "behind": behind })
    );

    // Worked, the first waits in review, where nobody is in the role.
    held.work();
    moved(&rig, &first, "review", asked).await;
    assert_eq!(waits(&rig, &first).await, json!({ "for": "role", "role": "reviewer", "person": true }));

    // And its rule paused, one that comes to the column waits for that.
    change(&rig, "stages", "work", json!({ "paused": true })).await;
    let third = add(&rig, "Add a door", &[]).await;
    move_card(&rig, &third, "ready", None).await;
    assert_eq!(waits(&rig, &third).await["for"], "paused");
}

#[tokio::test]
async fn a_card_whose_worker_asked_something_waits_for_an_answer_and_says_who_asked() {
    let asks = ["swallow", "say", "Which total: with tax, or without?", "say", "DECISION: ask"];
    let (rig, _) = crate::rows::rig_whose_worker(&asks).await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    let id = add(&rig, "Add a cart", &[]).await;
    let mut written = rig.follow("board.item.updated");
    move_card(&rig, &id, "ready", None).await;
    crate::soon("the question to be kept on the card", async {
        while card(&rig, &id).await["more"]["question"].as_str().unwrap_or_default().is_empty() {
            written.next().await.unwrap();
        }
    })
    .await;
    assert_eq!(
        waits(&rig, &id).await,
        json!({ "for": "person", "to": "answer", "asked_by": "shop-worker-1" })
    );
}
