//! What a row says a card must have written on it to come into a column
//! (`requires` of a row of `segments` that `guards` one), asked at every
//! door a card is moved or added through and of everybody; the row a new
//! project comes with, which asks a card for its details before it is
//! ready; and a project with no such row, held to nothing. How a move is
//! read against the rows is `work::guarded`, with its cases.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add_row, card};

/// A project `shop` with a board and the fleet that ships and nobody in it, and `row` in its `segments` where there is one.
async fn shop(row: Option<Value>) -> Rig {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
    let fleet = json!({ "blueprint": "std/fleet", "project": "shop", "key": "fleet", "wait": true,
        "params": { "project": "shop", "agents": [{ "title": "worker", "role": "worker", "count": 0 }] } });
    let applied = rig.send("/api/apply", fleet).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    if let Some(row) = row {
        add_row(&rig, "segments", row).await;
    }
    rig
}

fn details() -> Value {
    json!({ "title": "Details", "guards": "ready", "requires": ["body:20"], "closes": ["duplicate"] })
}

/// A card of `shop`, added in its first column.
async fn add(rig: &Rig, title: &str, body: &str) -> String {
    let card = rig.send("/api/board/shop/items", json!({ "title": title, "body": body })).await;
    card["id"].as_str().unwrap().to_string()
}

async fn change(rig: &Rig, token: &str, id: &str, body: Value) -> (StatusCode, String) {
    let (status, answer) =
        rig.call(Method::PATCH, &format!("/api/board/items/{id}"), Some(token), Some(body)).await;
    (status, answer["error"]["message"].as_str().unwrap_or_default().to_string())
}

const LONG: &str = "The cart adds its tax twice; add it once.";

#[tokio::test]
async fn a_card_comes_to_a_guarded_column_only_with_what_its_row_requires_written_whoever_moves_it_there() {
    let rig = &shop(Some(details())).await;
    let id = add(rig, "Fix the cart", "").await;
    // A person, and past the column as well as into it; a key; and nothing of the change that came with it is made.
    for to in ["ready", "doing", "done"] {
        let (status, said) = change(rig, &rig.token, &id, json!({ "status": to, "title": "Changed" })).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{to}: {said}");
        assert!(said.contains("does not come into ready yet: its details are not written"), "{said}");
        assert!(said.contains(&format!("board set {id} body=<words>")), "{said}");
    }
    let key = crate::kept::key(rig, &rig.token, &["board"]).await;
    assert_eq!(change(rig, &key, &id, json!({ "status": "ready" })).await.0, StatusCode::BAD_REQUEST);
    let as_it_was = card(rig, &id).await;
    assert_eq!((&as_it_was["status"], &as_it_was["title"]), (&json!("draft"), &json!("Fix the cart")));

    // Written with fewer characters than are asked for, it says how many; written as it is moved, it comes.
    let (_, said) = change(rig, &rig.token, &id, json!({ "status": "ready", "body": " Tax. " })).await;
    assert!(said.contains("4 characters long, and 20 is the least"), "{said}");
    assert_eq!(card(rig, &id).await["body"], "", "a move refused writes nothing");
    let (status, said) = change(rig, &rig.token, &id, json!({ "status": "ready", "body": LONG })).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    // There, and on from there, it is asked for nothing: the row holds the way in.
    assert_eq!(change(rig, &rig.token, &id, json!({ "body": "" })).await.0, StatusCode::OK);
    assert_eq!(change(rig, &rig.token, &id, json!({ "status": "doing" })).await.0, StatusCode::OK);

    // Closed for a reason the row lets past, a card with none is closed.
    let twice = add(rig, "Fix the cart again", "").await;
    let closing = json!({ "status": "done", "closed_as": "duplicate", "duplicate_of": id });
    let (status, said) = change(rig, &rig.token, &twice, closing).await;
    assert_eq!(status, StatusCode::OK, "{said}");
}

#[tokio::test]
async fn a_card_added_there_and_one_a_blueprint_adds_or_moves_there_are_asked_for_it_too() {
    let rig = &shop(Some(details())).await;
    let post = async |body: Value| {
        rig.call(Method::POST, "/api/board/shop/items", Some(&rig.token), Some(body)).await
    };
    let (status, answer) = post(json!({ "title": "Fix the cart", "status": "ready" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
    let said = answer["error"]["message"].as_str().unwrap_or_default();
    assert!(said.starts_with("A new card does not come into ready yet"), "{said}");
    assert!(said.contains("Say it as the card is added"), "{said}");
    assert_eq!(
        post(json!({ "title": "Fix the cart", "status": "ready", "body": LONG })).await.0,
        StatusCode::OK
    );

    let id = add(rig, "Add a shelf", "").await;
    let steps = [
        format!("board.move\n    with: {{ id: {id}, to: ready }}"),
        "board.add\n    with: { project: shop, title: Label it, status: ready }".to_string(),
    ];
    for (nth, step) in steps.iter().enumerate() {
        let source = format!("blueprint: hand{nth}\npermissions: [board]\nsteps:\n  one:\n    do: {step}\n");
        let body = json!({ "source": source, "project": "shop", "wait": true });
        let applied = rig.send("/api/apply", body).await;
        assert_eq!(applied["finished"]["status"], "failed", "{applied}");
        assert!(applied.to_string().contains("its details are not written"), "{applied}");
    }
    assert_eq!(card(rig, &id).await["status"], "draft");
    // What starts the building of a project moves those that have them, and says why the others were left.
    let ready = add(rig, "Paint it", LONG).await;
    let source = "blueprint: begun\npermissions: [board]\nsteps:\n  go:\n    do: build.start\n    with: { project: shop }\n";
    let applied = rig.send("/api/apply", json!({ "source": source, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    assert_eq!(card(rig, &ready).await["status"], "ready");
    assert_eq!(card(rig, &id).await["status"], "draft");
}

#[tokio::test]
async fn a_requirement_that_cannot_be_read_is_refused_as_it_is_written_and_a_row_of_one_is_checked_by_nobody()
{
    let rig = &shop(Some(details())).await;
    let row = json!({ "fields": { "title": "Size", "guards": "doing", "requires": ["body:some"] } });
    let (status, answer) =
        rig.call(Method::POST, "/api/collections/shop/segments/records", Some(&rig.token), Some(row)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
    assert!(answer.to_string().contains("least number of characters"), "{answer}");
    assert!(rig.node().app.studio.board.checkers("shop").await.unwrap().is_empty(), "it is no gate");
    // With none of it, a card is asked for nothing.
    let free = &shop(None).await;
    let id = add(free, "Fix the cart", "").await;
    assert_eq!(change(free, &free.token, &id, json!({ "status": "ready" })).await.0, StatusCode::OK);
}

#[tokio::test]
async fn a_new_project_comes_with_the_row_that_asks_for_details_and_it_is_changed_and_removed_as_any_row() {
    let rig = &Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": true })).await;
    let read = rig.read("/api/collections/shop/segments/records").await;
    let rows = read["records"].as_array().unwrap();
    assert_eq!(rows.len(), 1, "{read}");
    let cells = &rows[0]["data"];
    assert_eq!((&cells["guards"], &cells["requires"]), (&json!("ready"), &json!(["body"])), "{cells}");
    let id = add(rig, "Fix the cart", "").await;
    let (status, said) = change(rig, &rig.token, &id, json!({ "status": "ready" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said.contains("whoever works it goes by what it says"), "{said}");
    // Taken away, nothing is asked any more, with nothing begun again.
    let row = rows[0]["id"].as_str().unwrap();
    let (status, _) = rig.call(Method::DELETE, &format!("/api/records/{row}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(change(rig, &rig.token, &id, json!({ "status": "ready" })).await.0, StatusCode::OK);
}

#[tokio::test]
async fn returning_to_ready_requires_details_even_after_work_started() {
    let rig = &shop(None).await;
    let id = add(rig, "Fix the cart", "").await;
    let patch = async |body| change(rig, &rig.token, &id, body).await;
    assert_eq!(patch(json!({"status":"doing"})).await.0, StatusCode::OK);
    add_row(rig, "segments", details()).await;
    for from in ["doing", "review"] {
        assert_eq!(patch(json!({"status":from})).await.0, StatusCode::OK);
        let (status, why) = patch(json!({"status":"ready"})).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{why}");
        assert!(why.contains("details are not written"), "{why}");
        assert_eq!(card(rig, &id).await["status"], from);
    }
    assert_eq!(patch(json!({"status":"ready","body":LONG})).await.0, StatusCode::OK);
}

#[tokio::test]
async fn why_a_card_was_not_let_in_is_kept_among_its_comments_once_until_something_is_said_or_its_row_keeps_none()
 {
    let rig = &shop(Some(details())).await;
    let id = add(rig, "Fix the cart", "").await;
    let kept = async || {
        let read = rig.read(&format!("/api/records/{id}/history")).await;
        let lines = read["history"].as_array().unwrap().clone();
        lines.into_iter().filter(|line| line["topic"] == "record.commented").collect::<Vec<_>>()
    };
    let refuse = async || {
        assert_eq!(
            change(rig, &rig.token, &id, json!({ "status": "ready" })).await.0,
            StatusCode::BAD_REQUEST
        );
    };
    refuse().await;
    let words = "Ada moved it to ready, and it stays in draft: its details are not written. Write that on the card, \
                 then move it again.";
    let said = format!("Shop conductor said: {words}");
    crate::lanes::history(rig, &id, &said).await;
    let first = kept().await;
    assert_eq!((first.len(), &first[0]["data"]["body"]), (1, &json!(words)), "{first:?}");
    assert_eq!(first[0]["actor"], "system", "the factory says it, and not whoever moved it: {first:?}");
    // Moved again as it is, it is refused and not said twice; once somebody spoke on it, it is said again.
    refuse().await;
    rig.send(&format!("/api/records/{id}/comments"), json!({ "body": "Which cart?" })).await;
    crate::lanes::history(rig, &id, "Ada said: Which cart?").await;
    assert_eq!(kept().await.len(), 2);
    refuse().await;
    crate::lanes::history_with(rig, &id, &said, 2).await;
    // A row that keeps none tells whoever moved it, and leaves the card's comments alone.
    let rows = rig.read("/api/collections/shop/segments/records").await;
    let row =
        rows["records"].as_array().unwrap().iter().find(|row| row["data"]["title"] == "Details").unwrap();
    let path = format!("/api/records/{}", row["id"].as_str().unwrap());
    let (status, answer) =
        rig.call(Method::PATCH, &path, Some(&rig.token), Some(json!({ "fields": { "unsaid": true } }))).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    rig.send(&format!("/api/records/{id}/comments"), json!({ "body": "The blue one." })).await;
    crate::lanes::history(rig, &id, "Ada said: The blue one.").await;
    let before = kept().await.len();
    refuse().await;
    rig.send(&format!("/api/records/{id}/comments"), json!({ "body": "Done?" })).await;
    crate::lanes::history(rig, &id, "Ada said: Done?").await;
    assert_eq!(kept().await.len(), before + 1, "{:?}", kept().await);
}
