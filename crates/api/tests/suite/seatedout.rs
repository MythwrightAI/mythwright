//! A review seat given to an external agent, answered over HTTP (card 1336), and a review row that keeps its seats
//! off the program that worked the card (card 1337), played with the fleet that ships and its stand-ins.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, card, params, rig, shop};
use crate::lanes::{move_card, moved};

/// `walls`, an external agent of `shop` in the role `reviewer`, joined: its token.
async fn walls(rig: &Rig) -> String {
    let asked =
        json!({ "name": "walls", "project": "shop", "role": "reviewer", "scopes": ["inbox", "board:read"] });
    let (status, invited) = rig.call(Method::POST, "/api/agent/invite", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{invited}");
    assert_eq!(invited["agent"]["role"], "reviewer", "{invited}");
    let handed = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(handed)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    joined["token"].as_str().unwrap().to_string()
}

/// The review stage's row as the fleet ships it, with `more` said over it.
fn stages(more: Value) -> Value {
    let mut stages = params(json!({}))["stages"].clone();
    for (cell, value) in more.as_object().cloned().unwrap_or_default() {
        stages[1][cell] = value;
    }
    stages
}

#[tokio::test]
async fn an_external_reviewer_is_given_a_seat_answers_it_over_http_and_the_card_passes_with_its_word() {
    let (rig, _) = rig().await;
    shop(&rig, json!({})).await;
    let token = walls(&rig).await;
    let id = add(&rig, "Add a cart", &[]).await;
    // The card names it to sit in its review, in place of whoever its stage would pick.
    let named = json!({ "who": "walls", "set": { "role": "reviewer" } });
    rig.send(&format!("/api/board/items/{id}/members"), named).await;
    move_card(&rig, &id, "ready", None).await;
    let reviewed = moved(&rig, &id, "review", 0).await;

    // Its seat waits for it, told in its box; nothing else of it is started.
    rig.event("agent.turn.queued", |event| event.data["slot"] == "walls").await;
    let (status, asked) = rig.call(Method::GET, "/api/agent/seats", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK, "{asked}");
    let seat = asked["seats"][0].clone();
    assert_eq!(seat["options"], json!(["approve", "send_back"]), "{asked}");
    assert!(seat["prompt"].as_str().unwrap().contains("Add a cart"), "{seat}");
    assert!(seat["until"].as_i64().is_some(), "it is held to a time: {seat}");
    let (status, waiting) = rig.call(Method::GET, "/api/agent/waiting", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK, "{waiting}");
    let lines = waiting.to_string();
    assert!(lines.contains("agent answer") && lines.contains(seat["turn"].as_str().unwrap()), "{waiting}");
    // A person is told to ask with an external agent's own credential.
    let (status, refused) = rig.call(Method::GET, "/api/agent/seats", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");

    let path = format!("/api/agent/seats/{}", seat["turn"].as_str().unwrap());
    let answer = json!({ "words": "The cart adds up.", "choice": "approve" });
    let (status, ended) = rig.call(Method::POST, &path, Some(&token), Some(answer.clone())).await;
    assert_eq!(status, StatusCode::OK, "{ended}");
    assert_eq!((&ended["status"], &ended["decision"]), (&json!("done"), &json!("approve")), "{ended}");
    moved(&rig, &id, "done", reviewed).await;
    let passed = rig.event("review.passed", |event| event.data["card"] == id.as_str()).await;
    let by = passed.data["by"].as_str().unwrap();
    assert!(by.contains("walls"), "{}", passed.data);
    // Answered once.
    let (status, again) = rig.call(Method::POST, &path, Some(&token), Some(answer)).await;
    assert_eq!(status, StatusCode::CONFLICT, "{again}");
}

#[tokio::test]
async fn a_review_row_that_keeps_out_the_workers_program_gives_no_seat_on_it_and_says_why() {
    let (rig, _) = rig().await;
    // The reviewer runs on the program the worker does: with the row saying so, it may not look.
    let mut agents = params(json!({}))["agents"].clone();
    agents[1]["adapter"] = json!("writer");
    shop(&rig, json!({ "agents": agents, "stages": stages(json!({ "another_program": true })) })).await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    moved(&rig, &id, "review", 0).await;
    let undecided = rig.event("review.undecided", |event| event.data["card"] == id.as_str()).await;
    let words = undecided.data["words"].as_str().unwrap();
    assert!(
        words.contains("runs on another program than `writer`, the one `shop-worker-1` worked this on"),
        "{words}"
    );
    // It is left in review for a person, saying why.
    let left = rig.event("card.left", |event| event.data["card"] == id.as_str()).await;
    let why = left.data["why"].as_str().unwrap();
    assert!(why.contains("shop-reviewer-1 is kept out"), "{why}");
    assert_eq!(card(&rig, &id).await["status"], "review");
    let reviewer: Vec<Value> =
        rig.read("/api/agents/shop-reviewer-1/turns").await["turns"].as_array().unwrap().clone();
    assert!(reviewer.is_empty(), "it was asked nothing: {reviewer:?}");
}
