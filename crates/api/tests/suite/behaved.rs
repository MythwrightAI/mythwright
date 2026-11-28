//! A review stage that names no review asks the behaviour `std/review`,
//! and its steps are the behaviour's decisions.

use serde_json::{Value, json};

use crate::fleets::{add, rig, shop};
use crate::lanes::{move_card, moved};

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
    assert_eq!(reviews[0]["behaviour"], "std/review@13", "{}", reviews[0]);
    let runs = rig.read(&format!("/api/runs?instance={}", reviews[0]["id"].as_str().unwrap())).await;
    let session = runs["runs"].as_array().unwrap().iter().find(|run| run["flow"] == "on.begin").cloned();
    let session = session.unwrap_or_else(|| panic!("no session among {runs}"));
    let run = rig.read(&format!("/api/runs/{}", session["id"].as_str().unwrap())).await;
    let steps: Vec<&str> =
        run["steps"].as_array().unwrap().iter().map(|step| step["step"].as_str().unwrap()).collect();
    // Its turn in the stage's pool first, as the text asks for it.
    let meant = ["ranked", "place", "card", "shown", "session", "asks", "asked", "looked", "passed"];
    assert_eq!(steps, meant, "{run}");
    assert_eq!(run["steps"][7]["decided"]["do"], "agent.task");
}
