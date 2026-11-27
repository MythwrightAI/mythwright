//! A review stage whose review is the behaviour `std/review` (Rust, the
//! bare name since it was raced, `raced.rs`, and `std/review@12` by its
//! version) comes to what the same stage comes to with the blueprint it
//! took the place of (`std/review@11`, kept until texts go), on the same
//! cards: one all approve, one sent back as often as is allowed, one
//! nobody decides. The stage (`std/reviewing`) is a text either way, and
//! cannot tell.

use std::path::Path;

use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, card, change, given, rig, says, shop};
use crate::lanes::{move_card, moved};

const REVIEWERS: [&str; 3] = ["shop-reviewer-1", "shop-reviewer-2", "shop-reviewer-3"];

/// What every verdict said of `id`, in order: the topic, who and how many.
async fn verdicts(rig: &Rig, id: &str) -> Vec<Value> {
    let query = journal::EventQuery { topics: "review.*".into(), limit: 10_000, ..Default::default() };
    let said = rig.said(query).await;
    let of_card = said.iter().filter(|event| event.data["card"] == id);
    let verdicts = of_card.filter(|event| {
        ["review.passed", "review.failed", "review.undecided"].contains(&event.topic.as_str())
    });
    verdicts
        .map(|event| {
            let mut by: Vec<&str> = event.data["by"].as_str().unwrap_or_default().split(", ").collect();
            by.sort();
            // Passed, it is passed by the first who approved as many as were
            // needed, and which of three who all approve answer first is the
            // machine's: how many is what the review decided.
            let by = match event.topic.as_str() {
                "review.passed" => json!(by.len()),
                _ => json!(by),
            };
            json!({
                "topic": event.topic, "by": by, "approved": event.data["approved"],
                "against": event.data["against"], "seats": event.data["seats"],
            })
        })
        .collect()
}

/// Waits for what is said in the project's channel of `id` saying `what`.
async fn told(rig: &Rig, id: &str, what: &'static str) {
    let id = id.to_string();
    rig.event("channel.message", move |event| {
        let body = event.data["body"].as_str().unwrap_or_default();
        body.contains(&id) && body.contains(what)
    })
    .await;
}

/// The three cards through a review stage that reviews with `review`, and
/// what came of each: its verdicts, where it ended up, and what each
/// reviewer was asked, with where the project is written as it is named.
async fn played(review: &str) -> (Value, Vec<String>) {
    let (rig, at) = rig().await;
    let dir = shop(&rig, json!({ "reviewers": 3, "rounds": 1 })).await;
    change(&rig, "stages", "review", json!({ "review": review })).await;

    // All three approve.
    let approved = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &approved, "ready", None).await;
    moved(&rig, &approved, "done", 0).await;

    // Two send it back, each time, until it is left for a person.
    says(&at, REVIEWERS[0], "The total is wrong.", "send_back");
    says(&at, REVIEWERS[2], "Nothing tests it.", "send_back");
    let sent_back = add(&rig, "Add a till", &[]).await;
    move_card(&rig, &sent_back, "ready", None).await;
    told(&rig, &sent_back, "left for a person").await;

    // Nobody says either.
    for reviewer in REVIEWERS {
        std::fs::write(at.join(format!("says-{reviewer}")), "I am not sure what to make of this.\n").unwrap();
    }
    let undecided = add(&rig, "Add a shelf", &[]).await;
    move_card(&rig, &undecided, "ready", None).await;
    told(&rig, &undecided, "neither approved it nor sent it back").await;

    let mut came = serde_json::Map::new();
    for id in [&approved, &sent_back, &undecided] {
        let status = card(&rig, id).await["status"].clone();
        came.insert(id.clone(), json!({ "verdicts": verdicts(&rig, id).await, "status": status }));
    }
    let mut asked = serde_json::Map::new();
    for reviewer in REVIEWERS {
        let prompts: Vec<String> = given(&rig, reviewer).await.iter().map(|one| written(one, &dir)).collect();
        asked.insert(reviewer.to_string(), json!(prompts));
    }
    // Which reviewed them: every review's instance, by what it ran.
    let instances = rig.read("/api/instances?limit=500").await;
    let mut reviewed: Vec<String> = instances["instances"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["key"].as_str().unwrap_or_default().starts_with("review-"))
        .map(|one| one["blueprint"].as_str().unwrap_or_default().to_string())
        .collect();
    reviewed.dedup();
    (json!({ "cards": came, "asked": asked }), reviewed)
}

/// A prompt with the project's folder written as it is named.
fn written(prompt: &str, dir: &Path) -> String {
    prompt.replace(&dir.to_string_lossy().into_owned(), "<shop>")
}

#[tokio::test]
async fn a_review_stage_whose_review_is_the_behaviour_comes_to_what_it_comes_to_with_the_blueprint() {
    let (text, by_text) = played("std/review@11").await;
    let (behaviour, by_behaviour) = played("std/review").await;
    let (named, by_named) = played("std/review@12").await;
    let behaved = vec!["std/review@12".to_string()];
    assert_eq!((by_text, by_behaviour, by_named), (vec!["std/review".to_string()], behaved.clone(), behaved));
    assert_eq!(behaviour, text);
    assert_eq!(named, text);
    // And what the two came to is what is meant: one done, one left in
    // review sent back as often as allowed, one left undecided.
    let cards = text["cards"].as_object().unwrap();
    let statuses: Vec<&Value> = cards.values().map(|card| &card["status"]).collect();
    assert_eq!(statuses, [&json!("done"), &json!("review"), &json!("review")], "{text}");
}

#[tokio::test]
async fn a_review_stage_that_names_no_review_asks_the_behaviour_and_its_steps_are_its_decisions() {
    let (rig, _) = rig().await;
    shop(&rig, json!({})).await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    moved(&rig, &id, "done", 0).await;
    let asked = rig.count_of("instance.started").await;
    assert!(asked > 0);
    let instances = rig.read("/api/instances?limit=500").await;
    let reviews: Vec<&Value> = instances["instances"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["key"].as_str().unwrap_or_default().starts_with(&format!("review-{id}")))
        .collect();
    assert_eq!(reviews.len(), 1, "{instances}");
    assert_eq!(reviews[0]["blueprint"], "std/review@12", "{}", reviews[0]);
    let runs = rig.read(&format!("/api/runs?instance={}", reviews[0]["id"].as_str().unwrap())).await;
    let session = runs["runs"].as_array().unwrap().iter().find(|run| run["flow"] == "on.heard-1").cloned();
    let session = session.unwrap_or_else(|| panic!("no session among {runs}"));
    let run = rig.read(&format!("/api/runs/{}", session["id"].as_str().unwrap())).await;
    let steps: Vec<&str> =
        run["steps"].as_array().unwrap().iter().map(|step| step["step"].as_str().unwrap()).collect();
    // Its turn in the stage's pool first, as the text asks for it.
    let meant = ["ranked", "place", "card", "shown", "session", "asks", "asked", "looked", "passed"];
    assert_eq!(steps, meant, "{run}");
    assert_eq!(run["steps"][7]["decided"]["do"], "agent.task");
}
