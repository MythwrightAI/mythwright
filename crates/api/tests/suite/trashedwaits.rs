//! A card taken to the Trash lets go of what waited on it, and given back
//! is waited on again (card 1342): what waits on it keeps naming it, read
//! as waited on by nobody while it is there, so the fleet begins it, a
//! board that frees cards moves it to Ready, and a blocked start lets it
//! go; given back, it blocks again, and a card that says what it waits for
//! says it again. A daemon stopped before the cards it freed were moved
//! moves them as it starts.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, card};
use crate::lanes::moved;

/// A `shop` project with a board, and so with what looks after its cards;
/// its Waits on frees a card to Ready where `freed` says so.
async fn board(rig: &Rig, freed: &str) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let board = json!({ "blueprint": "std/board", "project": "shop", "wait": true });
    assert_eq!(rig.send("/api/apply", board).await["finished"]["status"], "ok");
    let path = "/api/collections/shop/board/fields/after";
    for set in [json!({ "freed": freed }), json!({ "blocked_start": "refuse" })] {
        let (status, said) = rig.call(Method::PATCH, path, Some(&rig.token), Some(set)).await;
        assert_eq!(status, StatusCode::OK, "{said}");
    }
}

/// Takes a card away as its owner does: what was answered.
async fn remove(rig: &Rig, id: &str) -> Value {
    let (status, gone) =
        rig.call(Method::DELETE, &format!("/api/board/items/{id}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    gone
}

/// What `id` says it waits for, once it says `what`.
async fn says(rig: &Rig, id: &str, what: String, after: u64) {
    let card = id.to_string();
    rig.event("card.waiting", move |event| {
        event.seq > after && event.data["card"] == card.as_str() && event.data["what"] == what.as_str()
    })
    .await;
}

#[tokio::test]
async fn a_card_taken_to_the_trash_frees_what_waited_on_it_and_given_back_is_waited_on_again() {
    let rig = Rig::new().await;
    board(&rig, "ready").await;
    let (floor, walls) = (add(&rig, "Lay the floor", &[]).await, add(&rig, "Paint the walls", &[]).await);
    let shelves = add(&rig, "Put the shelves up", &[floor.as_str()]).await;
    let rug = add(&rig, "Roll the rug out", &[floor.as_str(), walls.as_str()]).await;
    // The rug was asked whether it may begin: it says what it waits for.
    let data = json!({ "card": rug, "project": "shop" });
    rig.node().app.journal.emit("after.asked", kernel::Source::default(), data).await.unwrap();
    says(&rig, &rug, format!("after {floor}, {walls}, not done yet"), 0).await;

    // The floor goes to the Trash: what waited on it is said, and waits on it no more; answered once it is freed.
    let mark = rig.mark();
    let gone = remove(&rig, &floor).await;
    let trash = gone["trash"].as_str().expect("what it is in the Trash").to_string();
    let waited: Vec<&str> =
        gone["waited"].as_array().unwrap().iter().filter_map(|one| one["id"].as_str()).collect();
    assert_eq!(waited, [shelves.as_str(), rug.as_str()], "{gone}");
    assert_eq!(gone["waited"][0]["title"], "Put the shelves up");
    assert_eq!(gone["waited"][0]["status"], "ready");
    assert_eq!(gone["waited"][1]["status"], "backlog");
    assert_eq!(gone["unseen"], 0);
    // The shelves waited on nothing else: the board frees them to Ready, saying why.
    let freed = moved(&rig, &shelves, "ready", mark).await;
    let said = rig.event("board.item.moved", move |event| event.seq == freed).await;
    assert_eq!(said.data["note"], "nothing it waited on is left: the last went to the Trash");
    // The rug waits on the walls alone, and stays where it is; both still name the floor.
    says(&rig, &rug, format!("after {walls}, not done yet"), mark).await;
    assert_eq!(card(&rig, &rug).await["status"], "backlog");
    assert_eq!(card(&rig, &shelves).await["more"]["after"], json!([floor]));
    // And begun, nothing blocks it.
    let (status, begun) = rig
        .call(
            Method::PATCH,
            &format!("/api/board/items/{shelves}"),
            Some(&rig.token),
            Some(json!({ "status": "doing" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{begun}");
    let back = json!({ "status": "ready" });
    let (status, _) =
        rig.call(Method::PATCH, &format!("/api/board/items/{shelves}"), Some(&rig.token), Some(back)).await;
    assert_eq!(status, StatusCode::OK);

    // Given back, it is waited on again: it blocks the shelves, names both back, and the rug says it again.
    let mark = rig.mark();
    let (status, restored) =
        rig.call(Method::POST, &format!("/api/trash/{trash}/restore"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{restored}");
    says(&rig, &rug, format!("after {floor}, {walls}, not done yet"), mark).await;
    let blocking = card(&rig, &floor).await["more"]["blocking"].clone();
    assert_eq!(blocking, json!([shelves, rug]));
    let (status, refused) = rig
        .call(
            Method::PATCH,
            &format!("/api/board/items/{shelves}"),
            Some(&rig.token),
            Some(json!({ "status": "doing" })),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    let why = refused["error"]["message"].as_str().unwrap_or_default();
    assert!(why.contains(&floor) && why.contains("Lay the floor"), "{refused}");
}

#[tokio::test]
async fn a_card_freed_by_one_taken_to_the_trash_as_the_daemon_stopped_is_moved_to_ready_as_it_starts() {
    let mut rig = Rig::new().await;
    board(&rig, "stays").await;
    let floor = add(&rig, "Lay the floor", &[]).await;
    let shelves = add(&rig, "Put the shelves up", &[floor.as_str()]).await;
    // Taken away where the board frees nothing: the shelves stay, as a daemon stopped before it moved them
    // leaves them.
    let gone = remove(&rig, &floor).await;
    assert_eq!(gone["waited"][0]["id"], json!(shelves));
    let path = "/api/collections/shop/board/fields/after";
    let set = json!({ "freed": "ready" });
    let (status, said) = rig.call(Method::PATCH, path, Some(&rig.token), Some(set)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    assert_eq!(card(&rig, &shelves).await["status"], "backlog");

    rig.restart().await;

    moved(&rig, &shelves, "ready", 0).await;
    assert_eq!(card(&rig, &shelves).await["status"], "ready");
}
