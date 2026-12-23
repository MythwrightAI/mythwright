//! A place asked for before its pool was listening is given all the same.
//!
//! A pool hears what asks it only from when it is listening, and a stage
//! and its pool are started side by side: a card that was in the column
//! already asked nobody, and stayed there for good. Here the order is the
//! test's own and not how fast anything was: the stage's pool is taken
//! away, a card comes to the column and its place is asked of nobody, and
//! then a pool of that name is there and says that it is listening.

use serde_json::json;

use crate::fleets::{add, given, rig_told, shop};
use crate::lanes::{move_card, moved};
use crate::{Rig, soon};

// Keep the gap under test open until the test supplies the pool.
// Version 11 would put it back itself (played in fleetparts).
async fn without_repair() -> Rig {
    rig_told(|config| config.conductor_at = Some(behaviours::conducts::TENTH.into())).await.0
}

/// Takes away the pool that answers to `name`, as it is while a fleet is
/// coming up and its stage is there first: nothing hears what asks it.
async fn no_pool(rig: &Rig, name: &str) {
    let all = rig.read("/api/processes?live=true&project=shop").await;
    for one in all["instances"].as_array().unwrap().iter().filter(|one| one["blueprint"] == "std/pool@10") {
        let id = one["id"].as_str().unwrap();
        if rig.read(&format!("/api/processes/{id}")).await["instance"]["params"]["name"] == name {
            rig.send(&format!("/api/processes/{id}/stop"), json!({})).await;
            return;
        }
    }
    panic!("no pool answers to {name}");
}

/// Waits until the stage of `column` (one that works it, or reviews it)
/// is listening and has looked at its column for each thing that has it
/// look as it comes up: its own `instance.active`, `fleet.arranged` and
/// its pool's `pool.listening`, each heard or not as the stage's places
/// fell. A look still to come
/// when a card arrives says that card is due once more, and it asks for
/// its place again as late as the look is. Where that is after a pool of
/// that name is there, the pool rightly hears it, and what it holds as it
/// says it is listening would go by how fast the stage came up and not
/// by what the test shows: that the ask made before is not heard. And a
/// card put in the column with nobody told (`late.rs`) is found by such a
/// look, which takes it up there and then: it is no longer one that waits
/// to be told of when the daemon is back.
pub(crate) async fn come_up(rig: &Rig, column: &str) {
    let all = rig.read("/api/processes?live=true&project=shop").await;
    let mut stage = None;
    for one in all["instances"].as_array().unwrap() {
        let id = one["id"].as_str().unwrap();
        let read = rig.read(&format!("/api/processes/{id}")).await;
        let behaviour = one["blueprint"].as_str().unwrap_or_default();
        let stage_of = behaviour.starts_with("std/working@") || behaviour.starts_with("std/reviewing@");
        if stage_of && read["instance"]["params"]["row"]["column"] == column {
            stage = Some(id.to_string());
        }
    }
    let stage = stage.unwrap_or_else(|| panic!("no stage works {column}"));
    let active = stage.clone();
    rig.event("instance.active", move |event| event.source.instance.as_deref() == Some(active.as_str()))
        .await;
    let engine = &rig.node().app.engine;
    let journal = engine.journal().of(Some("shop"));
    let query = journal::EventQuery {
        topics: "instance.active,fleet.arranged,pool.listening".into(),
        limit: 10_000,
        ..Default::default()
    };
    for event in journal.read(query).await.unwrap() {
        let what =
            format!("what hears {} {} to have done with it, {stage} among them", event.topic, event.seq);
        soon(&what, engine.handled(&journal, &event)).await;
    }
}

/// The pool that answers to `name` there again, as a fleet brings it: the
/// fleet is arranged again for a cell of another stage's row (`other`)
/// that changes nothing here, and each stage's pool that is not there is
/// started under it. Once it has said that it is listening, which is where
/// the journal had got to then.
///
/// A pool applied on its own, which is how this was once played, is of no
/// stage's tree, and what it says of a place is not taken (card 1645,
/// `forged.rs`): a stage's pool is the one its fleet started.
async fn a_pool(rig: &Rig, name: &'static str, other: &str, cells: serde_json::Value) -> u64 {
    let before = rig.mark();
    crate::fleets::change(rig, "stages", other, cells).await;
    let said =
        rig.event("pool.listening", move |event| event.seq > before && event.data["pool"] == name).await;
    assert_eq!(said.data, json!({ "pool": name, "held": [], "waiting": [] }));
    said.seq
}

#[tokio::test]
async fn a_card_whose_place_was_asked_for_before_its_pool_was_listening_is_worked_when_the_pool_says_it_is() {
    let rig = without_repair().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    no_pool(&rig, "shop/ready").await;
    come_up(&rig, "ready").await;

    // Made ready, the card asks for its turn, and nobody hears it.
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let card = id.clone();
    let unheard = rig.event("pool.asked", move |event| event.data["as"] == card.as_str()).await.seq;
    assert_eq!(rig.count_of("pool.granted").await, 0);

    // A pool is there and says that it is listening: the stage says the
    // card is due again, it asks again, and it is worked.
    let listening = a_pool(&rig, "shop/ready", "review", json!({ "rounds": 3 })).await;
    assert!(listening > unheard);
    moved(&rig, &id, "review", listening).await;
    assert_eq!(given(&rig, "shop-worker-1").await.len(), 1, "and its agent was asked once");
}

#[tokio::test]
async fn a_review_that_asked_for_its_turn_before_its_pool_was_listening_is_begun_again_when_the_pool_says_it_is()
 {
    let rig = without_repair().await;
    shop(&rig, json!({})).await;
    no_pool(&rig, "shop/review").await;

    // Worked, the card comes to review. A review of it is begun and asks
    // for its turn, and nobody hears it.
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    moved(&rig, &id, "review", 0).await;
    let unheard = rig.event("pool.asked", |event| event.data["pool"] == "shop/review").await;
    let first = unheard.source.instance.clone().expect("a review asks as itself");
    assert_eq!(rig.count_of("agent.turn.queued").await, 1, "nobody has been asked to look");

    // A pool is there, says that it is listening, and has not got that
    // review: it ends, and the review begun in its place asks a pool that
    // hears. The card is looked at once, passes and is merged.
    let listening = a_pool(&rig, "shop/review", "work", json!({ "restarts": 4 })).await;
    let again = rig
        .event("pool.asked", move |event| event.seq > listening && event.data["pool"] == "shop/review")
        .await;
    assert_ne!(again.source.instance.as_deref(), Some(first.as_str()), "another review, and not the first");
    moved(&rig, &id, "done", listening).await;
    assert_eq!(given(&rig, "shop-reviewer-1").await.len(), 1, "and whoever looks was asked once");
    let begun = rig.read("/api/processes?project=shop").await;
    let reviews: Vec<&str> = begun["instances"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["blueprint"] == "std/review@14")
        .map(|one| one["status"].as_str().unwrap())
        .collect();
    assert_eq!(reviews.len(), 2, "{begun}");
}
