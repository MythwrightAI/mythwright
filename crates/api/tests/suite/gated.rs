//! A project's tests as a gate a card is held to: what the rows of `segments` lay into a stage's list is gone
//! through whoever looks at the card after it, and a card's own agent says nothing of whether they passed. Played
//! with stand-ins for the agents, one of which says every test passes whatever came of them.

use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, add_row, card, rig_told, shop};
use crate::lanes::{move_card, moved};

/// A row that runs `run` in a stage's list, as a person adds one by hand.
fn run_row(stage: &str, order: u64, run: &str) -> Value {
    json!({ "title": "Tests", "stage": stage, "order": order, "does": "std/run", "command": run })
}

/// A fleet whose worker says what an agent once said of tests that were never run to their end, and as many
/// reviewers as `reviewers`.
async fn boasting(reviewers: u64) -> Rig {
    let (rig, _) = rig_told(|config| {
        let does = ["swallow", "append", "CHANGES.md", "changed", "say", "All 85 tests pass."];
        config.adapters.push(("boaster".into(), crate::standin::argv(&does)));
    })
    .await;
    let with = json!({ "agents": [
        { "title": "worker", "role": "worker", "count": 1, "adapter": "boaster" },
        { "title": "reviewer", "role": "reviewer", "count": reviewers, "adapter": "critic", "permission": "read" },
    ] });
    shop(&rig, with).await;
    rig
}

/// How many times a blueprint whose name begins so was begun.
async fn begun(rig: &Rig, name: &str) -> usize {
    let query =
        journal::EventQuery { topics: "instance.started".into(), limit: 10_000, ..Default::default() };
    let begins = format!("{name}@");
    let said = rig.said(query).await;
    said.iter()
        .filter(|event| event.data["blueprint"].as_str().is_some_and(|it| it.starts_with(&begins)))
        .count()
}

#[tokio::test]
async fn a_row_before_review_is_gone_through_where_nobody_of_the_fleet_reviews_and_a_failing_card_goes_back()
{
    let rig = boasting(0).await;
    let fails = crate::standin::line(&["say", "3 of 85 failed", "exit", "1"]);
    add_row(&rig, "segments", run_row("review", 5, &fails)).await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let reviewed = moved(&rig, &id, "review", 0).await;
    let its = id.clone();
    let back = rig
        .event("board.item.moved", move |event| {
            event.seq > reviewed && event.data["id"] == its.as_str() && event.data["from"] == "review"
        })
        .await;
    assert_eq!(back.data["to"], "doing", "sent back where the review stage's row says: {}", back.data);
    assert!(back.data["note"].as_str().unwrap_or_default().contains("3 of 85 failed"), "{}", back.data);
    assert_eq!(begun(&rig, "std/run").await, 1, "the tests were run once, before anybody was to look");
}

#[tokio::test]
async fn a_card_whose_row_before_review_passes_waits_for_a_person_where_nobody_of_the_fleet_reviews() {
    let rig = boasting(0).await;
    add_row(&rig, "segments", run_row("review", 5, &crate::standin::line(&["say", "85 passed"]))).await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let its = id.clone();
    let waits = rig.event("card.waits,card.left", move |event| event.data["card"] == its.as_str()).await;
    assert_eq!(waits.topic, "card.waits", "{}", waits.data);
    assert!(waits.data["why"].as_str().unwrap_or_default().contains("waits for a person"), "{}", waits.data);
    assert_eq!(begun(&rig, "std/run").await, 1, "its tests were run before it waits");
    assert_eq!(card(&rig, &id).await["status"], "review");
}
