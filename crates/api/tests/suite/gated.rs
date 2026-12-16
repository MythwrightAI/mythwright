//! A project's tests as a gate a card is held to: what the rows of `segments` lay into a stage's list is gone
//! through whoever looks at the card after it, and a card's own agent says nothing of whether they passed. Played
//! with stand-ins for the agents, one of which says every test passes whatever came of them.

use reqwest::{Method, StatusCode};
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

/// A row that runs the project's tests where cards are worked and guards the column a worked card is handed on to.
fn gate_row(run: &str, more: Value) -> Value {
    let mut row = json!({
        "title": "Tests", "stage": "work", "order": 25, "does": "std/run", "command": run, "guards": "review",
        "closes": ["not-planned", "duplicate"],
    });
    for (name, value) in more.as_object().into_iter().flatten() {
        row[name] = value.clone();
    }
    row
}

/// The credential an agent of the fleet works with.
fn agents_own(rig: &Rig, agent: &str) -> String {
    std::fs::read_to_string(rig.dir.join(format!("data/slots/{agent}/token"))).unwrap().trim().to_string()
}

/// Moves a card with a credential and closing, as the client does: the answer's status and body.
async fn moves(rig: &Rig, token: &str, id: &str, body: Value) -> (StatusCode, Value) {
    rig.call(Method::PATCH, &format!("/api/board/items/{id}"), Some(token), Some(body)).await
}

#[tokio::test]
async fn a_cards_own_agent_cannot_move_it_past_the_gate_and_is_told_what_to_do() {
    let rig = boasting(0).await;
    add_row(&rig, "segments", gate_row("exit 1", json!({}))).await;
    let token = agents_own(&rig, "shop-worker-1");
    let id = add(&rig, "Add a cart", &[]).await;
    for to in ["review", "done"] {
        let (status, answer) = moves(&rig, &token, &id, json!({ "status": to, "title": "Changed" })).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{to}: {answer}");
        let said = answer["error"]["message"].as_str().unwrap_or_default().to_string();
        assert!(said.contains("only past Tests") && said.contains("who=agent:shop-worker-1"), "{said}");
    }
    let card = card(&rig, &id).await;
    assert_eq!((card["status"].clone(), card["title"].clone()), (json!("draft"), json!("Add a cart")));
}

#[tokio::test]
async fn a_person_is_held_by_the_gate_too_unless_its_row_names_them_and_then_the_move_says_who_let_it_by() {
    let rig = boasting(0).await;
    let row = add_row(&rig, "segments", gate_row("exit 1", json!({}))).await;
    let id = add(&rig, "Add a cart", &[]).await;
    let (status, answer) = moves(&rig, &rig.token, &id, json!({ "status": "review" })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");
    let gate = crate::fleets::row(&rig, "segments", "Tests").await;
    crate::fleets::change(
        &rig,
        "segments",
        "Tests",
        json!({ "who": ["person"], "because": "tested by hand" }),
    )
    .await;
    let before = rig.mark();
    let (status, answer) = moves(&rig, &rig.token, &id, json!({ "status": "review" })).await;
    assert_eq!(status, StatusCode::OK, "{answer} {row}");
    let its = id.clone();
    let moved = rig
        .event("board.item.moved", move |event| event.seq > before && event.data["id"] == its.as_str())
        .await;
    assert_eq!(
        moved.data["let_past"],
        json!([{ "row": gate, "title": "Tests", "by": "person", "because": "tested by hand" }])
    );
}

#[tokio::test]
async fn closing_a_card_as_not_planned_passes_the_gate_and_closing_it_as_done_does_not() {
    let rig = boasting(0).await;
    add_row(&rig, "segments", gate_row("exit 1", json!({}))).await;
    let token = agents_own(&rig, "shop-worker-1");
    let (done, not) = (add(&rig, "Add a cart", &[]).await, add(&rig, "Add a till", &[]).await);
    let (status, answer) = moves(&rig, &token, &done, json!({ "status": "done" })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");
    let (status, answer) =
        moves(&rig, &token, &not, json!({ "status": "done", "closed_as": "not-planned" })).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

#[tokio::test]
async fn a_card_added_straight_past_a_guarded_column_is_held_as_a_move_is() {
    let rig = boasting(0).await;
    add_row(&rig, "segments", gate_row("exit 1", json!({}))).await;
    let token = agents_own(&rig, "shop-worker-1");
    let card = json!({ "title": "Add a cart", "status": "review" });
    let (status, answer) = rig.call(Method::POST, "/api/board/shop/items", Some(&token), Some(card)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");
    assert!(answer["error"]["message"].as_str().unwrap_or_default().starts_with("A new card goes to review"));
}

#[tokio::test]
async fn the_round_that_ran_the_gate_hands_its_card_on_past_it_and_a_failing_card_goes_back_to_its_worker() {
    let rig = boasting(0).await;
    let fails_once = crate::standin::line(&["fewer", "CHANGES.md", "2", "3 of 85 failed"]);
    add_row(&rig, "segments", gate_row(&fails_once, json!({}))).await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    moved(&rig, &id, "review", 0).await;
    let worked = crate::fleets::given(&rig, "shop-worker-1").await;
    assert_eq!(worked.len(), 2, "given back once");
    assert!(worked[1].contains("3 of 85 failed"), "{}", worked[1]);
}

/// The processes of the project that check its gates for its conductor, by their blueprint.
async fn checkers(rig: &Rig) -> Vec<String> {
    let all = rig.read("/api/processes?project=shop&live=true&roots=true").await;
    let list = all["instances"].as_array().cloned().unwrap_or_default();
    list.iter()
        .filter(|one| one["key"].as_str().is_some_and(|key| key.starts_with("ready-")))
        .map(|one| one["blueprint"].as_str().unwrap_or_default().to_string())
        .collect()
}

/// Waits for what the conductor said on a card, by a word of it.
async fn commented(rig: &Rig, id: &str, words: &'static str) -> String {
    let its = id.to_string();
    let said = rig
        .event("record.commented", move |event| {
            event.data["id"] == its.as_str()
                && event.data["body"].as_str().is_some_and(|body| body.contains(words))
        })
        .await;
    said.data["body"].as_str().unwrap_or_default().to_string()
}

#[tokio::test]
async fn a_project_has_its_gates_checked_by_its_conductor_only_while_a_row_guards_a_column() {
    let rig = boasting(0).await;
    add_row(&rig, "segments", run_row("work", 15, "true")).await;
    assert!(checkers(&rig).await.is_empty(), "a row that guards nothing has nothing checked");
    let before = rig.mark();
    add_row(&rig, "segments", gate_row("true", json!({}))).await;
    rig.event("instance.started", move |event| {
        event.seq > before && event.data["blueprint"].as_str().is_some_and(|it| it.starts_with("std/ready@"))
    })
    .await;
    assert_eq!(checkers(&rig).await.len(), 1);
}

#[tokio::test]
async fn a_card_a_person_let_past_the_gate_without_its_tests_passing_stays_and_the_conductor_says_who_let_it_by()
 {
    let rig = boasting(0).await;
    let more = json!({ "who": ["person"], "because": "tested by hand", "record_to": "gate-runs" });
    add_row(&rig, "segments", gate_row("true", more)).await;
    let id = add(&rig, "Add a cart", &[]).await;
    let (status, answer) = moves(&rig, &rig.token, &id, json!({ "status": "review" })).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let said = commented(&rig, &id, "let it by").await;
    assert!(said.contains("person") && said.contains("tested by hand"), "{said}");
    assert_eq!(card(&rig, &id).await["status"], "review");
}

#[tokio::test]
async fn what_passed_is_what_goes_on_a_step_after_the_gate_that_changes_the_work_has_the_card_put_back_then_left()
 {
    let rig = boasting(0).await;
    let more = json!({ "record_to": "gate-runs", "back_to": "ready", "rounds": 1 });
    add_row(&rig, "segments", gate_row("true", more)).await;
    let changes = "echo more >> later.txt && git add -A && git commit -qm later";
    add_row(&rig, "segments", run_row("work", 26, changes)).await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let said = commented(&rig, &id, "went on with").await;
    assert!(said.contains("Tests must be passing"), "{said}");
    let its = id.clone();
    let left = rig.event("card.left", move |event| event.data["card"] == its.as_str()).await;
    assert!(
        left.data["why"].as_str().unwrap_or_default().contains("left where it is for a person"),
        "{}",
        left.data
    );
}
