//! A stage looks at a column of a thousand cards, and every one of them is
//! said to be due and given what the stage does, once.
//!
//! A run of a behaviour decides at most `behaviour::MOST_DECIDED` things,
//! and a stage that said each card of its column as a decision of its own
//! stopped a little past two hundred and fifty. Said as one decision over
//! the column, the look is one step whatever the column holds, and each
//! card is said as the step comes to it.

use std::collections::BTreeSet;
use std::time::Duration;

use axum::http::{Method, StatusCode};
use serde_json::json;

use crate::fleets::{change, rig, shop_with};

/// How many cards the column holds.
const CARDS: usize = 1000;

/// What the stage starts for each card: it says which, and is over.
const CHECKS: &str = "\
blueprint: checks
params:
  project: { type: string }
  item: { type: string }
  channel: { type: string, default: \"\" }
  role: { type: string, default: \"\" }
  picks: { type: string, default: first }
  from: { type: string, default: \"\" }
  to: { type: string, default: \"\" }
  pool: { type: string, default: \"\" }
  note: { type: string, default: \"\" }
steps:
  said:
    do: emit
    with: { topic: shop.checked, card: \"${params.item}\" }
";

#[tokio::test]
async fn a_stage_given_a_column_of_a_thousand_cards_says_each_is_due_once_and_starts_what_it_does_for_each() {
    let (rig, _) = rig().await;
    let agents = json!([{ "title": "worker", "role": "worker", "count": 1, "adapter": "writer" }]);
    let stages = json!([{ "title": "check", "column": "ready", "does": "checks", "role": "worker" }]);
    shop_with(
        &rig,
        &["draft", "ready", "doing", "review", "done"],
        json!({ "agents": agents, "stages": stages }),
    )
    .await;
    let path = format!("@blueprints/{}", brand::blueprint_file("checks"));
    let body = json!({ "path": path, "content": CHECKS });
    let (status, answer) =
        rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");

    // A thousand cards in a column that is nobody's.
    let mut cards = BTreeSet::new();
    for n in 0..CARDS {
        let card = json!({ "title": format!("Card {n}"), "status": "review" });
        let added = rig.send("/api/board/shop/items", card).await;
        cards.insert(added["id"].as_str().unwrap().to_string());
    }

    // The stage's row is given that column, and looks at it.
    let before = rig.mark();
    let mut follow = rig.follow_after(before, "stage.due,shop.checked,run.finished");
    change(&rig, "stages", "check", json!({ "column": "review" })).await;
    let (mut due, mut checked) = (Vec::new(), Vec::new());
    while checked.len() < CARDS || due.len() < CARDS {
        let next = tokio::time::timeout(Duration::from_secs(60), follow.next()).await;
        let Ok(Ok(event)) = next else {
            panic!(
                "{} of {CARDS} cards were said to be due and {} given what the stage does",
                due.len(),
                checked.len()
            )
        };
        let card = event.data["card"].as_str().unwrap_or_default().to_string();
        match event.topic.as_str() {
            // Said by the look; a card whose coming the stage's handler
            // for what arrives hears is said to be due by that too, which
            // is the card's row's to make nothing of (`comings.rs`).
            "stage.due" if event.source.step.as_deref() == Some("look-each") => due.push(card),
            "shop.checked" => checked.push(card),
            _ if event.data["blueprint"] == "std/planning@7" && event.data["status"] == "failed" => {
                panic!(
                    "a run of the stage failed, {} of {CARDS} cards said to be due: {}",
                    due.len(),
                    event.data
                )
            }
            _ => {}
        }
    }
    let said: BTreeSet<String> = due.iter().cloned().collect();
    assert_eq!((due.len(), said), (CARDS, cards.clone()), "the look said each card to be due once");
    let given: BTreeSet<String> = checked.iter().cloned().collect();
    assert_eq!((checked.len(), given), (CARDS, cards), "each card was given what the stage does once");
}
