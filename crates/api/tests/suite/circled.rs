//! No card is part of itself, through others or not (card 1355). A change
//! of what a card is part of that would close a circle is refused with
//! nothing written, the circle named, at every door that sets it: a card
//! changed (`mw board set`, the client's Part of, a blueprint's
//! `board.update`), and a card added; the records door changes no card. A card given back from the
//! Trash that would close one comes back part of nothing, said in its
//! history. And a circle made before any door refused one is read without
//! hanging and said where the card is shown.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::card;
use crate::lanes::move_card;

/// A `shop` project with a board.
async fn board(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let board = json!({ "blueprint": "std/board", "project": "shop", "wait": true });
    assert_eq!(rig.send("/api/apply", board).await["finished"]["status"], "ok");
}

/// Adds a card holding `fields` beyond a card's own: what was answered.
async fn add(rig: &Rig, title: &str, fields: Value) -> (StatusCode, Value) {
    let card = json!({ "title": title, "fields": fields });
    rig.call(Method::POST, "/api/board/shop/items", Some(&rig.token), Some(card)).await
}

/// Adds a card that is let in: its id.
async fn added(rig: &Rig, title: &str, fields: Value) -> String {
    let (status, added) = add(rig, title, fields).await;
    assert_eq!(status, StatusCode::OK, "{added}");
    added["id"].as_str().unwrap().to_string()
}

/// Makes `id` part of `parent` through the board's door: what was answered.
async fn part_of(rig: &Rig, id: &str, parent: &str) -> (StatusCode, Value) {
    let change = json!({ "fields": { "part_of": parent } });
    rig.call(Method::PATCH, &format!("/api/board/items/{id}"), Some(&rig.token), Some(change)).await
}

/// The sentence a refusal says.
fn why(refused: &Value) -> &str {
    refused["error"]["message"].as_str().unwrap_or_default()
}

/// What card `id` is part of now.
async fn parent(rig: &Rig, id: &str) -> Value {
    card(rig, id).await["more"]["part_of"].clone()
}

/// Waits for a line of `id`'s history that `said` holds.
async fn history_says(rig: &Rig, id: &str, said: impl Fn(&str) -> bool) {
    let mut written = rig.follow("collection.history");
    crate::soon("the line in the card's history", async {
        loop {
            let history = rig.read(&format!("/api/records/{id}/history")).await;
            let lines = history["history"].as_array().cloned().unwrap_or_default();
            if lines.iter().filter_map(|one| one["said"].as_str()).any(&said) {
                return;
            }
            written.next().await.unwrap();
        }
    })
    .await;
}

#[tokio::test]
async fn a_card_is_refused_being_part_of_itself_or_of_what_is_part_of_it_at_the_boards_door_with_nothing_written()
 {
    let rig = Rig::new().await;
    board(&rig).await;
    let shop = added(&rig, "The shop", json!({})).await;
    let front = added(&rig, "The front", json!({ "part_of": shop })).await;
    let door = added(&rig, "The door", json!({ "part_of": front })).await;

    let (status, refused) = part_of(&rig, &shop, &shop).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(why(&refused).starts_with(&format!("{shop} cannot be part of itself: ")), "{refused}");

    let (status, refused) = part_of(&rig, &shop, &front).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(why(&refused).contains(&format!("({shop} → {front} → {shop})")), "{refused}");

    let mark = rig.mark();
    let (status, refused) = part_of(&rig, &shop, &door).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert_eq!(
        why(&refused),
        format!(
            "{shop} cannot be part of what is part of it: {shop} is part of {door}, which is part of {front}, which \
             is part of {shop} ({shop} → {door} → {front} → {shop}), and each would be part of the next for ever. \
             Leave one of them out of what it is part of instead"
        )
    );
    // Nothing was written, and nothing said.
    assert_eq!(parent(&rig, &shop).await, Value::Null);
    let said = rig.said(journal::EventQuery {
        topics: "board.item.updated".into(),
        after: mark,
        ..Default::default()
    });
    assert_eq!(said.await.len(), 0);

    // Beside the circle, it is let in; and a card in none is still moved and changed.
    let sign = added(&rig, "The sign", json!({})).await;
    let (status, changed) = part_of(&rig, &shop, &sign).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    move_card(&rig, &door, "doing", None).await;
}

#[tokio::test]
async fn the_records_door_changes_no_card_and_a_card_added_cannot_name_itself() {
    let rig = Rig::new().await;
    board(&rig).await;
    let shop = added(&rig, "The shop", json!({})).await;
    let front = added(&rig, "The front", json!({ "part_of": shop })).await;
    // A card is changed by the board's door alone: the records door refuses it whole, circle or not.
    let change = json!({ "fields": { "part_of": front } });
    let (status, refused) =
        rig.call(Method::PATCH, &format!("/api/records/{shop}"), Some(&rig.token), Some(change)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(why(&refused).starts_with("a board's cards are not changed as records"), "{refused}");
    assert_eq!(parent(&rig, &shop).await, Value::Null);
    // A card added cannot name itself, which is not there yet: it is refused as any card not on the board.
    let (status, refused) = add(&rig, "The till", json!({ "part_of": "shop-3" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
}

#[tokio::test]
async fn a_card_given_back_from_the_trash_that_would_close_a_circle_comes_back_part_of_nothing_and_says_so() {
    let rig = Rig::new().await;
    board(&rig).await;
    let shop = added(&rig, "The shop", json!({})).await;
    let front = added(&rig, "The front", json!({ "part_of": shop })).await;
    let door = added(&rig, "The door", json!({ "part_of": front })).await;
    // The front goes to the Trash, and the shop is made part of the door, which still names it.
    let (status, gone) =
        rig.call(Method::DELETE, &format!("/api/board/items/{front}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    let trash = gone["trash"].as_str().expect("what it is in the Trash").to_string();
    let (status, changed) = part_of(&rig, &shop, &door).await;
    assert_eq!(status, StatusCode::OK, "{changed}");

    let (status, restored) =
        rig.call(Method::POST, &format!("/api/trash/{trash}/restore"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{restored}");
    assert_eq!(parent(&rig, &front).await, Value::Null);
    let said = rig.event("board.item.unparted", |_| true).await;
    assert_eq!((&said.data["was"], &said.data["circle"]), (&json!(shop), &json!([front, shop, door, front])));
    let words = format!(
        "gave it back part of nothing, as what it was part of is one of its parts by now ({front} → "
    );
    history_says(&rig, &front, |line| line.contains(&words)).await;
}

#[tokio::test]
async fn a_circle_of_parts_left_by_an_earlier_version_is_read_without_hanging_and_said_where_the_card_is_shown()
 {
    let mut rig = Rig::new().await;
    board(&rig).await;
    let shop = added(&rig, "The shop", json!({})).await;
    let front = added(&rig, "The front", json!({ "part_of": shop })).await;
    let door = added(&rig, "The door", json!({ "part_of": front })).await;
    let sign = added(&rig, "The sign", json!({ "part_of": door })).await;
    // Left as a version before any door refused one could leave it: the shop part of the door, with the daemon away.
    let file = rig.kept_in("shop");
    rig.stop().await;
    let db = rusqlite::Connection::open(&file).unwrap();
    let write = "UPDATE records SET data = json_set(data, '$.part_of', ?2) WHERE id = ?1";
    db.execute(write, [shop.as_str(), door.as_str()]).unwrap();
    drop(db);
    rig.start().await;

    let parts = rig.read(&format!("/api/board/items/{shop}/parts")).await;
    assert_eq!(parts["circle"], json!([shop, door, front, shop]), "{parts}");
    let said = parts["said"].as_str().unwrap_or_default();
    assert!(
        said.starts_with(&format!("{shop} is in a circle of parts: {shop} → {door} → {front} → {shop}.")),
        "{parts}"
    );
    // A card under the circle is in none, and the board reads whole.
    let under = rig.read(&format!("/api/board/items/{sign}/parts")).await;
    assert!(under.get("circle").is_none(), "{under}");
    let read = rig.read("/api/board/shop").await;
    assert_eq!(read["items"].as_array().map(Vec::len), Some(4), "{read}");
    // A card in it is still moved, and taking one out of what it is part of takes the circle apart.
    move_card(&rig, &front, "doing", None).await;
    let (status, refused) = part_of(&rig, &front, &door).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    let change = json!({ "fields": { "part_of": null } });
    let (status, changed) =
        rig.call(Method::PATCH, &format!("/api/board/items/{shop}"), Some(&rig.token), Some(change)).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    let parts = rig.read(&format!("/api/board/items/{front}/parts")).await;
    assert!(parts.get("circle").is_none(), "{parts}");
}
