//! Why a card was closed (card 36), as issue trackers keep it: a card in its board's last column is
//! closed, as completed where nothing else is said, as not planned, or as a duplicate of another card of the board
//! (`closed_as`, `duplicate_of`, `typed::closing`). Said with the move that closes it, in its write, or changed once
//! it is closed; let go of as the card is moved out of the last column, which opens it again. A card that is open
//! says no reason; a board made before is given the two fields as the daemon starts.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::card;

/// A `shop` project with a board.
async fn board(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let board = json!({ "blueprint": "std/board", "project": "shop", "wait": true });
    assert_eq!(rig.send("/api/apply", board).await["finished"]["status"], "ok");
}

/// Adds a card: its id.
async fn add(rig: &Rig, title: &str) -> String {
    let (status, added) = rig
        .call(Method::POST, "/api/board/shop/items", Some(&rig.token), Some(json!({ "title": title })))
        .await;
    assert_eq!(status, StatusCode::OK, "{added}");
    added["id"].as_str().unwrap().to_string()
}

/// Changes or moves a card as `body` says: what was answered.
async fn patch(rig: &Rig, id: &str, body: Value) -> (StatusCode, Value) {
    rig.call(Method::PATCH, &format!("/api/board/items/{id}"), Some(&rig.token), Some(body)).await
}

/// Why a card is closed, and the card it duplicates, as the board hands it out.
async fn closed(rig: &Rig, id: &str) -> (Value, Value) {
    let card = card(rig, id).await;
    (card["more"]["closed_as"].clone(), card["more"]["duplicate_of"].clone())
}

/// What a card's history says, a line each.
async fn history(rig: &Rig, id: &str) -> Vec<String> {
    let kept = rig.read(&format!("/api/records/{id}/history")).await;
    kept["history"]
        .as_array()
        .unwrap()
        .iter()
        .map(|line| line["said"].as_str().unwrap_or_default().to_string())
        .collect()
}

#[tokio::test]
async fn a_card_closed_as_not_planned_says_so_and_opened_again_says_no_reason() {
    let rig = Rig::new().await;
    board(&rig).await;
    let field = rig.read("/api/collections?project=shop").await["collections"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["name"] == "board")
        .and_then(|board| {
            board["fields"].as_array().unwrap().iter().find(|one| one["name"] == "closed_as").cloned()
        })
        .expect("a board declares why its cards were closed");
    assert_eq!(field["of"], json!(["completed", "not-planned", "duplicate"]), "{field}");

    let cart = add(&rig, "A cart").await;
    // Closed by its move to the last column, saying why, in the move's write.
    let (status, moved) = patch(&rig, &cart, json!({ "status": "done", "closed_as": "not_planned" })).await;
    assert_eq!(
        (status, &moved["status"], &moved["more"]["closed_as"]),
        (StatusCode::OK, &json!("done"), &json!("not-planned")),
        "{moved}"
    );
    let said = history(&rig, &cart).await;
    assert!(
        said.iter().any(|line| line.ends_with("moved it from backlog to done as not planned")),
        "{said:?}"
    );

    // Opened again, it says no reason.
    let (status, opened) = patch(&rig, &cart, json!({ "status": "doing" })).await;
    assert_eq!(status, StatusCode::OK, "{opened}");
    assert_eq!(closed(&rig, &cart).await, (Value::Null, Value::Null));
    // And closed with nothing said, it was completed: it says nothing more.
    patch(&rig, &cart, json!({ "status": "done" })).await;
    assert_eq!(closed(&rig, &cart).await, (Value::Null, Value::Null));
    // Closed, it may be said again why, as a change of it.
    let (status, changed) = patch(&rig, &cart, json!({ "fields": { "closed_as": "not planned" } })).await;
    assert_eq!((status, &changed["more"]["closed_as"]), (StatusCode::OK, &json!("not-planned")), "{changed}");
}

#[tokio::test]
async fn a_card_closed_as_a_duplicate_names_the_card_it_duplicates_on_its_board() {
    let rig = Rig::new().await;
    board(&rig).await;
    let (cart, again) = (add(&rig, "A cart").await, add(&rig, "A cart, again").await);
    let (status, moved) = patch(&rig, &again, json!({ "status": "done", "duplicate_of": cart })).await;
    assert_eq!(status, StatusCode::OK, "{moved}");
    assert_eq!(closed(&rig, &again).await, (json!("duplicate"), json!(cart)));
    let said = history(&rig, &again).await;
    let line = format!("moved it from backlog to done as a duplicate of {cart}");
    assert!(said.iter().any(|one| one.ends_with(&line)), "{said:?}");

    // Closed as something else, it names no card it duplicates.
    let (status, changed) = patch(&rig, &again, json!({ "fields": { "closed_as": "completed" } })).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    assert_eq!(closed(&rig, &again).await, (json!("completed"), Value::Null));
    // A card it names is the board's, and not itself.
    let (status, refused) = patch(&rig, &again, json!({ "fields": { "duplicate_of": again } })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("cannot be a duplicate of itself"), "{refused}");
    let (status, refused) = patch(&rig, &again, json!({ "fields": { "duplicate_of": "shop-99" } })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert_eq!(closed(&rig, &again).await, (json!("completed"), Value::Null));
}

#[tokio::test]
async fn an_open_card_is_given_no_reason_it_was_closed_and_nothing_of_it_is_written() {
    let rig = Rig::new().await;
    board(&rig).await;
    let cart = add(&rig, "A cart").await;
    // A move anywhere but the last column says no reason.
    let (status, refused) =
        patch(&rig, &cart, json!({ "status": "doing", "closed_as": "not planned" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("the board's last column"), "{refused}");
    assert_eq!(card(&rig, &cart).await["status"], "backlog");
    // Nor a change of a card that is open.
    let (status, refused) = patch(&rig, &cart, json!({ "fields": { "closed_as": "not planned" } })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("is open"), "{refused}");
    // A reason that is none of them is refused, naming them.
    let (status, refused) = patch(&rig, &cart, json!({ "status": "done", "closed_as": "wontfix" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("`not-planned`"), "{refused}");
    assert_eq!(
        (card(&rig, &cart).await["status"].clone(), closed(&rig, &cart).await),
        (json!("backlog"), (Value::Null, Value::Null))
    );
}

#[tokio::test]
async fn a_board_made_before_a_card_said_why_it_was_closed_is_given_the_fields_as_the_daemon_starts() {
    let mut rig = Rig::new().await;
    board(&rig).await;
    let cart = add(&rig, "A cart").await;
    patch(&rig, &cart, json!({ "status": "done" })).await;
    // Left as an earlier version made it, with the daemon away: no `closed_as`, no `duplicate_of`.
    let file = rig.kept_in("shop");
    rig.stop().await;
    let db = rusqlite::Connection::open(&file).unwrap();
    let read = "SELECT fields FROM collections WHERE project = 'shop' AND name = 'board'";
    let fields: String = db.query_row(read, [], |row| row.get(0)).unwrap();
    let mut fields: Vec<Value> = serde_json::from_str(&fields).unwrap();
    fields.retain(|field| field["name"] != "closed_as" && field["name"] != "duplicate_of");
    let write = "UPDATE collections SET fields = ?1 WHERE project = 'shop' AND name = 'board'";
    db.execute(write, [serde_json::to_string(&fields).unwrap()]).unwrap();
    drop(db);
    rig.start().await;

    // The card closed before says nothing, and is completed; it is said why from now on.
    assert_eq!(closed(&rig, &cart).await, (Value::Null, Value::Null));
    let (status, changed) = patch(&rig, &cart, json!({ "fields": { "closed_as": "not planned" } })).await;
    assert_eq!((status, &changed["more"]["closed_as"]), (StatusCode::OK, &json!("not-planned")), "{changed}");
}
