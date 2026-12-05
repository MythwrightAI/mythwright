//! A stage looks at a column of more cards than one run decides things,
//! and every one of them is said to be due and given what the stage
//! does, once.
//!
//! A run of a behaviour decides at most `behaviour::MOST_DECIDED` things,
//! and a stage that said each card of its column as a decision of its own
//! stopped a little past two hundred and fifty. Said as one decision over
//! the column, the look is one step whatever the column holds, and each
//! card is said as the step comes to it.
//!
//! The factory here is given a limit of its own (`api::Config::
//! most_decided`), so that a column just past it is a few dozen cards:
//! the column was a thousand cards under the limit every factory has,
//! some forty seconds of a test on its own, for the same fault found.

use std::collections::BTreeSet;
use std::time::Duration;

use axum::http::{Method, StatusCode};
use serde_json::json;

use crate::fleets::{change, rig_told, shop_with};

/// The most one run of this factory decides. Every other run the test
/// makes (the board's, the fleet's, the stage's own beside its look, each
/// card's `checks`) decides fewer, and any that would not fails the test
/// saying so, below.
const MOST: usize = 24;

/// How many cards the column holds: past what one run decides, by more
/// than the decisions the stage's run makes before its look says them.
const CARDS: usize = MOST + 6;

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
async fn a_stage_given_a_column_of_more_cards_than_a_run_decides_says_each_is_due_once_and_starts_what_it_does_for_each()
 {
    let (rig, _) = rig_told(|config| config.most_decided = Some(MOST)).await;
    // Every run from here on: one that fails for want of decisions is
    // the limit set too low for the rest of the factory, or the fault
    // this test is for, and either is said as it is.
    let mut follow = rig.follow_after(rig.mark(), "stage.due,shop.checked,run.finished");
    let agents = json!([{ "title": "worker", "role": "worker", "count": 1, "adapter": "writer" }]);
    let stages = json!([{ "title": "check", "column": "ready", "does": "checks", "role": "worker" }]);
    shop_with(
        &rig,
        &["draft", "ready", "doing", "review", "done"],
        json!({ "agents": agents, "stages": stages }),
    )
    .await;
    let path = format!("@blueprints/{}", brand::text_file("checks"));
    let body = json!({ "path": path, "content": CHECKS });
    let (status, answer) =
        rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");

    // The cards, in a column that is nobody's.
    let mut cards = BTreeSet::new();
    for n in 0..CARDS {
        let card = json!({ "title": format!("Card {n}"), "status": "review" });
        let added = rig.send("/api/board/shop/items", card).await;
        cards.insert(added["id"].as_str().unwrap().to_string());
    }

    // The stage's row is given that column, and looks at it.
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
            "run.finished" if event.data["status"] == "failed" => {
                panic!(
                    "a run of {} failed, {} of {CARDS} cards said to be due: {}",
                    event.data["blueprint"],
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

    // And the limit was this factory's: a run that decides one thing
    // more is refused, as the stage's look is that says each card as a
    // decision of its own. Without it the column is too short to find
    // that, and the test would pass whatever the look did.
    let steps: String =
        (0..=MOST).map(|n| format!("  s{n}: {{ do: emit, with: {{ topic: shop.counted }} }}\n")).collect();
    let source = format!("blueprint: counted\nsteps:\n{steps}");
    let applied = rig.send("/api/apply", json!({ "source": source, "project": "shop", "wait": true })).await;
    let error = applied["finished"]["error"].as_str().unwrap_or_default();
    assert!(error.ends_with(&format!("and at most {MOST} are made")), "{applied}");

    // And still once each, now that all of it is over: the loop above
    // stopped at the last card it waited for, and would not have seen
    // one said again after it.
    let kept =
        |topic: &str| journal::EventQuery { topics: topic.into(), limit: 10_000, ..Default::default() };
    let looked = rig.said(kept("stage.due")).await;
    let due: Vec<_> = looked
        .iter()
        .filter(|event| event.source.step.as_deref() == Some("look-each") && event.data["stage"] == "review")
        .collect();
    assert_eq!(due.len(), CARDS, "the look said each card to be due once, to the end: {due:?}");
    let checked = rig.said(kept("shop.checked")).await;
    assert_eq!(checked.len(), CARDS, "each card was given what the stage does once, to the end: {checked:?}");
}
