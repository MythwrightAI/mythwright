//! A place a pool gives is taken from the pool, and from nobody else who
//! may say `pool.granted` (card 1645).
//!
//! A stage acts with what whoever applied its fleet holds, and a pool's
//! word that a card's turn has come is what sets it to work. That word
//! was held to its topic alone: whoever might say `pool.granted` said it
//! in the pool's place, and a key that held `emit:pool.granted` and
//! nothing else had the owner's stage take a card the pool had given no
//! place, past how many it lets work at once, the order it gives places
//! in and its pause. A key that starts a project's pipelines holds that
//! scope, since a pipeline's own pool says the topic.
//!
//! Now a stage hears a place given only from its own tree: its pool, or
//! itself where it has none (`scope: tree`, `runner::whose`). The key may
//! still say the topic, and what it says is kept, and nothing of the
//! fleet acts on it. The runner's own plays hold the scope itself
//! (`plays::tree`), and what each part of the fleet says it hears is held
//! beside its cases (`behaviours`' suite).

use reqwest::{Method, StatusCode};
use serde_json::json;

use crate::fleets::shop;
use crate::lanes::{move_card, moved};
use crate::rows::{card_with_a_gate, let_go, pool, pool_is_free, rig, stands};
use crate::soon;

#[tokio::test]
async fn a_key_that_may_say_a_place_is_given_and_nothing_else_cannot_have_a_stage_take_a_card_its_pool_gave_no_place()
 {
    let (rig, at) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    // One works at once: the first card has the stage's one place, and
    // the second waits its turn behind it.
    let first = card_with_a_gate(&rig, &at, "Add a cart").await;
    let second = card_with_a_gate(&rig, &at, "Add a till").await;
    move_card(&rig, &first, "ready", None).await;
    moved(&rig, &first, "doing", 0).await;
    move_card(&rig, &second, "ready", None).await;
    // A card may be said to be due more than once, and then waits for its
    // next turn too: so by who is among them, and not by the lists whole.
    let (holds, waits) = (format!("key:{first}"), format!("key:{second}"));
    let mut said = rig.follow_after(rig.mark(), "instance.state");
    soon("the second card to wait for the place the first has", async {
        loop {
            let (held, waiting) = pool(&rig).await;
            if held.contains(&holds) && waiting.contains(&waits) && !held.contains(&waits) {
                break;
            }
            said.next().await.unwrap();
        }
    })
    .await;

    // A key that may say the topic and nothing else says the second
    // card's turn has come, as the pool would say it. It may: that is
    // all its scope says. It is kept, as anything said is.
    let made =
        rig.send("/api/credentials", json!({ "name": "narrow", "scopes": ["emit:pool.granted"] })).await;
    let narrow = made["token"].as_str().unwrap().to_string();
    let forged =
        json!({ "pool": "shop/ready", "to": format!("key:{second}"), "as": second, "waited": false });
    let (status, answer) =
        rig.call(Method::POST, "/api/emit/pool.granted", Some(&narrow), Some(forged)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let its = second.clone();
    let forged = rig
        .event("pool.granted", move |event| {
            event.source.instance.is_none() && event.data["as"] == its.as_str()
        })
        .await;
    assert!(forged.source.actor.as_deref().is_some_and(|actor| actor.starts_with("key:")), "{forged:?}");

    // The first card's worker finishes, its place is given back, and the
    // pool gives it to the second: only then is the second taken. What
    // the key said came first, and nothing was begun for it.
    let_go(&at, &first).await;
    let its = second.clone();
    let given = rig
        .event("pool.granted", move |event| {
            event.source.instance.is_some() && event.data["as"] == its.as_str()
        })
        .await;
    assert!(given.seq > forged.seq, "the pool gave the place after the key said one was given");
    let taken = moved(&rig, &second, "doing", 0).await;
    assert!(
        taken > given.seq,
        "the second card was taken at {taken}, before its pool gave it a place at {}: a place said to be given by a \
         key that may say `pool.granted` (at {}) was taken for the pool's",
        given.seq,
        forged.seq
    );
    // And it was worked once, in the turn the pool gave it.
    let_go(&at, &second).await;
    moved(&rig, &second, "review", taken).await;
    pool_is_free(&rig).await;
    assert_eq!(stands(&rig, &second).await.0, "review");
    // Each card was given to its worker once: nothing was begun for what the key said.
    assert_eq!(crate::fleets::given(&rig, "shop-worker-1").await.len(), 2);
}
