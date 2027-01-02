//! A review seat given to an external agent, answered over HTTP (card 1336), and a review row that keeps its seats
//! off the program that worked the card (card 1337), played with the fleet that ships and its stand-ins; a review
//! whose role has only an external agent, and a council a row of `segments` lays in, seating one (card 1345).

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, add_row, card, params, rig, shop};
use crate::lanes::{move_card, moved};

/// `walls`, an external agent of `shop` in the role `reviewer`, joined: its token.
async fn walls(rig: &Rig) -> String {
    outsider(rig, "reviewer").await
}

/// The same in the role `role`.
async fn outsider(rig: &Rig, role: &str) -> String {
    let asked =
        json!({ "name": "walls", "project": "shop", "role": role, "scopes": ["inbox", "board:read"] });
    let (status, invited) = rig.call(Method::POST, "/api/agent/invite", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{invited}");
    assert_eq!(invited["agent"]["role"], role, "{invited}");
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

    assert!(seat["prompt"].as_str().unwrap().contains("work past 5m"));
    let work = "/api/agent/working";
    let set = json!({"action":"set","lines":["Read","Choosing the stack","Write"]});
    let (status, response) = rig.call(Method::POST, work, Some(&token), Some(set)).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["plan"]["turn"], seat["turn"]);
    let doing = json!({"action":"doing","line":2});
    let (_, response) = rig.call(Method::POST, work, Some(&token), Some(doing)).await;
    let live = rig.read("/api/agents/walls/working").await;
    assert_eq!(live["working"][0]["line"], "Choosing the stack, 2 of 3", "{response}");
    let card_path = format!("/api/board/items/{id}/path");
    assert_eq!(rig.read(&card_path).await["plans"][0]["line"], live["working"][0]["line"]);
    let path = format!("/api/agent/seats/{}", seat["turn"].as_str().unwrap());
    let answer = json!({ "words": "The cart adds up.", "choice": "approve" });
    let (status, ended) = rig.call(Method::POST, &path, Some(&token), Some(answer.clone())).await;
    assert_eq!(status, StatusCode::OK, "{ended}");
    assert_eq!((&ended["status"], &ended["decision"]), (&json!("done"), &json!("approve")), "{ended}");
    moved(&rig, &id, "done", reviewed).await;
    assert_eq!(rig.read("/api/agents/walls/working").await["working"], json!([]));
    let last = rig.read(&card_path).await["plans"][0].clone();
    assert_eq!(last["live"], false);
    assert_eq!(last["turn"], seat["turn"]);
    assert_eq!(rig.read("/api/agents/walls/turns").await["turns"][0]["plan"], last);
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

/// The seat waiting for `walls`, answered `choice` with `words` over HTTP as it.
async fn answers(rig: &Rig, token: &str, choice: &str, words: &str) {
    rig.event("agent.turn.queued", |event| event.data["slot"] == "walls").await;
    let (status, asked) = rig.call(Method::GET, "/api/agent/seats", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{asked}");
    let turn = asked["seats"][0]["turn"].as_str().unwrap_or_else(|| panic!("a seat waits for it: {asked}"));
    let answer = json!({ "words": words, "choice": choice });
    let path = format!("/api/agent/seats/{turn}");
    let (status, ended) = rig.call(Method::POST, &path, Some(token), Some(answer)).await;
    assert_eq!(status, StatusCode::OK, "{ended}");
}

#[tokio::test]
async fn a_review_whose_role_has_only_an_external_agent_waits_for_a_person_until_it_comes_and_then_opens_for_it()
 {
    let (rig, _) = rig().await;
    // The fleet's row of reviewers brings up nobody.
    shop(&rig, json!({ "reviewers": 0 })).await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let reviewed = moved(&rig, &id, "review", 0).await;
    let waits = rig.event("card.waits", |event| event.data["card"] == id.as_str()).await;
    assert!(waits.data["why"].as_str().unwrap().contains("reviewer"), "{}", waits.data);

    // An external agent of the role comes: the fleet counts it among who reviews, and the card waiting is begun.
    let token = walls(&rig).await;
    rig.event("fleet.arranged", |event| event.data["asked"] == "agent walls").await;
    answers(&rig, &token, "approve", "The cart adds up.").await;
    moved(&rig, &id, "done", reviewed).await;
    let passed = rig.event("review.passed", |event| event.data["card"] == id.as_str()).await;
    assert!(passed.data["by"].as_str().unwrap().contains("walls"), "{}", passed.data);
}

#[tokio::test]
async fn a_council_a_row_of_segments_lays_where_a_card_is_worked_seats_an_external_agent_of_its_role() {
    let (rig, _) = rig().await;
    shop(&rig, json!({})).await;
    // Nobody the fleet starts is a `looker`: the one seat is the external agent's.
    let row = json!({
        "title": "Second look", "stage": "work", "order": 15, "does": "std/turn", "role": "looker",
        "seats": 1, "needed": 1, "ends": ["passed=on failed=back"],
    });
    add_row(&rig, "segments", row).await;
    let token = outsider(&rig, "looker").await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    answers(&rig, &token, "approve", "It is what the card asks.").await;
    // Looked at, it goes on to its review as the row says, and through it.
    let reviewed = moved(&rig, &id, "review", 0).await;
    moved(&rig, &id, "done", reviewed).await;
    let looked: Vec<Value> = rig.read("/api/agents/walls/turns").await["turns"].as_array().unwrap().clone();
    assert_eq!(looked.len(), 1, "{looked:?}");
}

#[tokio::test]
async fn an_external_agent_on_the_program_that_worked_the_card_is_kept_out_of_its_review_saying_why() {
    let (rig, _) = rig().await;
    // The worker runs on `writer`; the one reviewer is an external agent its invitation says works with it too.
    shop(&rig, json!({ "reviewers": 0, "stages": stages(json!({ "another_program": true })) })).await;
    let asked = json!({
        "name": "walls", "project": "shop", "role": "reviewer", "program": "Writer", "scopes": ["inbox"],
    });
    let (status, invited) = rig.call(Method::POST, "/api/agent/invite", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{invited}");
    assert_eq!(invited["agent"]["program"], "Writer", "{invited}");
    rig.event("fleet.arranged", |event| event.data["asked"] == "agent walls").await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    moved(&rig, &id, "review", 0).await;
    let undecided = rig.event("review.undecided", |event| event.data["card"] == id.as_str()).await;
    let words = undecided.data["words"].as_str().unwrap();
    assert!(
        words.contains("runs on another program than `writer`, the one `shop-worker-1` worked this on"),
        "{words}"
    );
    assert!(words.contains("walls is kept out"), "{words}");
    assert_eq!(card(&rig, &id).await["status"], "review");
    let (status, seats) = rig.call(Method::GET, "/api/agents/walls/turns", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{seats}");
    assert_eq!(seats["turns"], json!([]), "it was asked nothing");
}

#[tokio::test]
async fn an_external_agent_says_its_program_as_it_joins_where_its_invitation_said_none_and_the_persons_word_stands()
 {
    let (rig, _) = rig().await;
    shop(&rig, json!({})).await;
    let join = |name: &'static str, program: Option<&'static str>, saying: &'static str| {
        let rig = &rig;
        async move {
            let asked = json!({ "name": name, "project": "shop", "program": program, "scopes": ["inbox"] });
            let (status, invited) =
                rig.call(Method::POST, "/api/agent/invite", Some(&rig.token), Some(asked)).await;
            assert_eq!(status, StatusCode::OK, "{invited}");
            let handed = json!({ "invitation": invited["invitation"], "program": saying });
            let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(handed)).await;
            assert_eq!(status, StatusCode::OK, "{joined}");
            joined
        }
    };
    // Said by the agent, with none given: kept, and said as the slot changed, by the agent.
    let joined = join("walls", None, "critic").await;
    assert_eq!(joined["program"], "critic", "{joined}");
    let said = rig.event("agent.slot.updated", |event| event.data["slot"] == "walls").await;
    assert_eq!(
        (&said.data["program"], said.source.actor.as_deref()),
        (&json!("critic"), Some("agent:walls"))
    );
    // Given on the invitation, the person's word stands, and is what it is told it works with.
    let joined = join("stone", Some("writer"), "critic").await;
    assert_eq!(joined["program"], "writer", "{joined}");
    let agents = rig.read("/api/agents").await;
    let program = |name: &str| {
        let all = agents["agents"].as_array().unwrap();
        all.iter().find(|agent| agent["name"] == name).unwrap()["program"].clone()
    };
    assert_eq!((program("walls"), program("stone")), (json!("critic"), json!("writer")));

    // Changed by whoever may change agents; never of an agent the factory starts, whose program is what runs it.
    let (status, changed) =
        rig.call(Method::PATCH, "/api/agents/walls", Some(&rig.token), Some(json!({ "program": "" }))).await;
    assert_eq!((status, &changed["program"]), (StatusCode::OK, &json!("")), "{changed}");
    let (status, refused) = rig
        .call(Method::PATCH, "/api/agents/shop-worker-1", Some(&rig.token), Some(json!({ "program": "x" })))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
}
