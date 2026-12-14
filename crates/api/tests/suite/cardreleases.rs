//! A board's releases, as issue trackers keep them: rows of a
//! table beside the board (`releases`), none to begin with, each with a
//! target day, where it stands and, once out, the day it went and its git
//! tag. A card goes out in at most one of them (`release`, a relation),
//! its own whatever the card it is part of goes out in; a view of the
//! board is held to one and gathered by them. A board made before
//! releases is given the table, empty, and its cards the field.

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

/// The shop's releases, by title.
async fn releases(rig: &Rig) -> Vec<String> {
    let read = rig.read("/api/collections/shop/releases/records").await;
    let list =
        read.as_array().or_else(|| read["records"].as_array()).cloned().unwrap_or_else(|| panic!("{read}"));
    list.iter().map(|one| one["data"]["title"].as_str().unwrap().to_string()).collect()
}

/// Makes a release holding `fields`: its id.
async fn release(rig: &Rig, fields: Value) -> String {
    let path = "/api/collections/shop/releases/records";
    let (status, added) =
        rig.call(Method::POST, path, Some(&rig.token), Some(json!({ "fields": fields }))).await;
    assert_eq!(status, StatusCode::OK, "{added}");
    added["id"].as_str().unwrap().to_string()
}

/// Adds a card holding `fields` beyond a card's own: its id.
async fn add(rig: &Rig, title: &str, fields: Value) -> String {
    let card = json!({ "title": title, "fields": fields });
    let (status, added) = rig.call(Method::POST, "/api/board/shop/items", Some(&rig.token), Some(card)).await;
    assert_eq!(status, StatusCode::OK, "{added}");
    added["id"].as_str().unwrap().to_string()
}

/// Changes a card's `fields`: what was answered.
async fn change(rig: &Rig, id: &str, fields: Value) -> (StatusCode, Value) {
    let path = format!("/api/board/items/{id}");
    rig.call(Method::PATCH, &path, Some(&rig.token), Some(json!({ "fields": fields }))).await
}

/// The table `table`'s field `name`, as the daemon hands it out.
async fn field(rig: &Rig, table: &str, name: &str) -> Option<Value> {
    let tables = rig.read("/api/collections?project=shop").await;
    let table = tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == table)?;
    table["fields"].as_array().unwrap().iter().find(|one| one["name"] == name).cloned()
}

#[tokio::test]
async fn a_board_starts_with_no_releases_and_a_card_goes_out_in_at_most_one_of_its_own() {
    let rig = Rig::new().await;
    board(&rig).await;
    assert_eq!(releases(&rig).await, Vec::<String>::new());
    let release_field = field(&rig, "board", "release").await.unwrap();
    assert_eq!((&release_field["kind"], &release_field["of"]), (&json!("record"), &json!(["releases"])));
    let state = field(&rig, "releases", "state").await.unwrap();
    assert_eq!(state["of"], json!(["planned", "staging", "released"]), "{state}");

    let cart = add(&rig, "A cart", json!({})).await;
    assert!(card(&rig, &cart).await["more"].get("release").is_none_or(Value::is_null));
    let three = release(&rig, json!({ "title": "0.3.0", "target": "2026-12-20" })).await;
    let four = release(&rig, json!({ "title": "0.4.0" })).await;
    assert_eq!(releases(&rig).await, ["0.3.0", "0.4.0"]);

    // One release a card, of the board's own.
    let (status, changed) = change(&rig, &cart, json!({ "release": three })).await;
    assert_eq!((status, &changed["more"]["release"]), (StatusCode::OK, &json!(three)), "{changed}");
    let (status, refused) = change(&rig, &cart, json!({ "release": [three, four] })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let (status, refused) = change(&rig, &cart, json!({ "release": cart })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("is not a record of `releases`"), "{refused}");
    // A part of the cart goes out in its own, or in none.
    let wheel = add(&rig, "A wheel", json!({ "part_of": cart })).await;
    assert!(card(&rig, &wheel).await["more"].get("release").is_none_or(Value::is_null));
    change(&rig, &wheel, json!({ "release": four })).await;
    assert_eq!(card(&rig, &cart).await["more"]["release"], json!(three));

    // Marked released, it says the day it went out and the tag it went out as; a state of no such word is refused.
    let path = format!("/api/records/{three}");
    let marked = json!({ "fields": { "state": "released", "released": "2026-12-19", "tag": "v0.3.0" } });
    let (status, now) = rig.call(Method::PATCH, &path, Some(&rig.token), Some(marked)).await;
    assert_eq!(status, StatusCode::OK, "{now}");
    assert_eq!((&now["data"]["state"], &now["data"]["tag"]), (&json!("released"), &json!("v0.3.0")), "{now}");
    let shipped = json!({ "fields": { "state": "shipped" } });
    let (status, refused) = rig.call(Method::PATCH, &path, Some(&rig.token), Some(shipped)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
}

#[tokio::test]
async fn a_board_view_is_held_to_a_release_and_gathered_by_release() {
    let rig = Rig::new().await;
    board(&rig).await;
    let three = release(&rig, json!({ "title": "0.3.0" })).await;
    let four = release(&rig, json!({ "title": "0.4.0" })).await;
    let cart = add(&rig, "A cart", json!({ "release": three })).await;
    add(&rig, "A wheel", json!({ "release": three })).await;
    add(&rig, "A bell", json!({ "release": four })).await;
    add(&rig, "Alone", json!({})).await;
    let view = json!({ "name": "out", "kind": "board", "by": "status", "only": { "release": [three] } });
    rig.send("/api/collections/shop/board/views", view).await;
    let rows = rig.read("/api/collections/shop/board/rows?view=out").await;
    let mut ids: Vec<&str> =
        rows["rows"].as_array().unwrap().iter().map(|one| one["id"].as_str().unwrap()).collect();
    ids.sort_unstable();
    assert_eq!(ids.len(), 2, "{rows}");
    assert!(ids.contains(&cart.as_str()), "{rows}");
    let all = json!({ "name": "by release", "kind": "board", "by": "status", "group": "release" });
    rig.send("/api/collections/shop/board/views", all).await;
    let counted = rig.read("/api/collections/shop/board/rows/counted?view=by%20release").await;
    let bands = counted["bands"].as_array().unwrap_or_else(|| panic!("{counted}"));
    let of = |key: &str| bands.iter().find(|one| one["key"] == key).map(|one| one["count"].clone());
    assert_eq!(
        (of(&three), of(&four), of("")),
        (Some(json!(2)), Some(json!(1)), Some(json!(1))),
        "{counted}"
    );
}

#[tokio::test]
async fn a_board_made_before_releases_is_given_the_table_with_none_in_it_and_its_cards_the_field() {
    let mut rig = Rig::new().await;
    board(&rig).await;
    let cart = add(&rig, "A cart", json!({})).await;
    // Left as an earlier version made it, with the daemon away: no table of releases, and no `release`.
    let file = rig.kept_in("shop");
    rig.stop().await;
    let db = rusqlite::Connection::open(&file).unwrap();
    let read = "SELECT fields FROM collections WHERE project = 'shop' AND name = 'board'";
    let fields: String = db.query_row(read, [], |row| row.get(0)).unwrap();
    let mut fields: Vec<Value> = serde_json::from_str(&fields).unwrap();
    fields.retain(|field| field["name"] != "release");
    let write = "UPDATE collections SET fields = ?1 WHERE project = 'shop' AND name = 'board'";
    db.execute(write, [serde_json::to_string(&fields).unwrap()]).unwrap();
    db.execute("DELETE FROM collections WHERE project = 'shop' AND name = 'releases'", []).unwrap();
    drop(db);
    rig.start().await;

    assert_eq!(releases(&rig).await, Vec::<String>::new());
    let release_field = field(&rig, "board", "release").await.expect("the board is given the field");
    assert_eq!(release_field["of"], json!(["releases"]), "{release_field}");
    // Nothing on the board changes until somebody makes a release: then a card goes out in it.
    assert!(card(&rig, &cart).await["more"].get("release").is_none_or(Value::is_null));
    let three = release(&rig, json!({ "title": "0.3.0" })).await;
    let (status, changed) = change(&rig, &cart, json!({ "release": three })).await;
    assert_eq!((status, &changed["more"]["release"]), (StatusCode::OK, &json!(three)), "{changed}");
}
