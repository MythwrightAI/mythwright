//! A council written as JavaScript, loaded while the factory runs and laid
//! into a review stage as a row of `segments`, through the API: it
//! reviews the card in place of the usual review, and a version loaded
//! since is what the next card is reviewed by. One that throws leaves its
//! card for a person with the sentence, and the next card is reviewed.

use serde_json::json;

use crate::Rig;
use crate::fleets::{add, add_row, card, given, rig, says, shop};
use crate::lanes::{move_card, moved};
use crate::simulated::argued::ARGUE;

const REVIEWERS: [&str; 3] = ["shop-reviewer-1", "shop-reviewer-2", "shop-reviewer-3"];

/// A factory whose review stage is argued out by `argue`, loaded from `source`.
async fn argued(source: &str) -> (Rig, std::path::PathBuf) {
    let (rig, at) = rig().await;
    shop(&rig, json!({ "reviewers": 3 })).await;
    // mw behaviour load argue.js
    let loaded = rig.send("/api/behaviours", json!({ "source": source, "file": "argue.js" })).await;
    assert_eq!(loaded["name"], "argue", "{loaded}");
    let row = json!({ "title": "Argue", "stage": "review", "order": 10, "does": "argue" });
    add_row(&rig, "segments", row).await;
    (rig, at)
}

/// Waits for the project's channel to say `what` of `id`.
async fn told(rig: &Rig, id: &str, what: &'static str) -> String {
    let id = id.to_string();
    let said = rig
        .event("channel.message", move |event| {
            let body = event.data["body"].as_str().unwrap_or_default();
            body.contains(&id) && body.contains(what)
        })
        .await;
    said.data["body"].as_str().unwrap_or_default().to_string()
}

#[tokio::test]
async fn a_council_written_as_javascript_reviews_a_card_in_place_of_the_usual_review_and_sends_one_back_with_its_words()
 {
    let (rig, at) = argued(ARGUE).await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    moved(&rig, &id, "done", 0).await;
    // Each of the three was asked once, as a seat of the council and not
    // as the usual review's.
    for reviewer in REVIEWERS {
        let asked = given(&rig, reviewer).await;
        assert_eq!(asked.len(), 1, "{reviewer}: {asked:?}");
        assert!(asked[0].contains("one of three reviewers arguing this card out"), "{}", asked[0]);
    }

    // Two that send it back send it back with what they said.
    says(&at, REVIEWERS[0], "The total is wrong.", "send_back");
    says(&at, REVIEWERS[1], "Nothing tests it.", "send_back");
    let till = add(&rig, "Add a till", &[]).await;
    let before = rig.mark();
    move_card(&rig, &till, "ready", None).await;
    let reviewed = moved(&rig, &till, "review", before).await;
    let back = moved(&rig, &till, "doing", reviewed).await;
    moved(&rig, &till, "review", back).await;
    let worker = given(&rig, "shop-worker-1").await;
    let again = worker.last().unwrap();
    assert!(again.contains("The total is wrong.") && again.contains("Nothing tests it."), "{again}");
}

#[tokio::test]
async fn a_council_that_throws_leaves_its_card_for_a_person_and_the_version_loaded_after_it_reviews_the_next()
{
    // It throws once the card has been looked at, which its cases do not
    // come to: so it is loaded, and throws as it reviews.
    let looked = "if (!settled(card) || !settled(shown)) return { do: decided };";
    let throws = ARGUE.replace(looked, &format!("{looked}\n  throw new TypeError('no votes');"));
    assert_ne!(throws, ARGUE);
    let (rig, _) = argued(&throws).await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let said = told(&rig, "", "no votes").await;
    assert!(said.contains("its `next` threw"), "{said}");
    assert_eq!(card(&rig, &id).await["status"], "review", "left where it was");

    // Loaded again as it should be: what begins from now on asks that.
    rig.send("/api/behaviours", json!({ "source": ARGUE, "file": "argue.js" })).await;
    let next = add(&rig, "Add a shelf", &[]).await;
    move_card(&rig, &next, "ready", None).await;
    moved(&rig, &next, "done", 0).await;
    assert_eq!(given(&rig, REVIEWERS[0]).await.len(), 1, "nobody was asked of the card it left");
}
