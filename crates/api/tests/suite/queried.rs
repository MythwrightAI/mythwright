//! A view's filter written as a line, in the syntax people know from issue trackers' search (card 36):
//! `GET …/rows?q=is:open label:ui assignee:@me kind:bug no:assignee -label:ops` holds the rows it answers to what the
//! line says, as conditions of the view after its own, and says beside them what it read (the conditions as a view
//! keeps them, its words and what it could not read), which a view's search in the client makes the view's chips.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// A `shop` project with a board.
async fn board(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let board = json!({ "blueprint": "std/board", "project": "shop", "wait": true });
    assert_eq!(rig.send("/api/apply", board).await["finished"]["status"], "ok");
}

/// Adds a card with `body` beyond its title: its id.
async fn add(rig: &Rig, title: &str, more: Value) -> String {
    let mut card = json!({ "title": title });
    card.as_object_mut().unwrap().extend(more.as_object().cloned().unwrap_or_default());
    let (status, added) = rig.call(Method::POST, "/api/board/shop/items", Some(&rig.token), Some(card)).await;
    assert_eq!(status, StatusCode::OK, "{added}");
    added["id"].as_str().unwrap().to_string()
}

/// The board's rows held to `line`, by their ids in order, and what was read.
async fn queried(rig: &Rig, line: &str) -> (Vec<String>, Value) {
    let path = format!("/api/collections/shop/board/rows?view=board&q={}", urlencode(line));
    let (status, answer) = rig.call(Method::GET, &path, Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let mut ids: Vec<String> = answer["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["id"].as_str().unwrap().to_string())
        .collect();
    ids.sort_unstable();
    (ids, answer["query"].clone())
}

fn urlencode(said: &str) -> String {
    said.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => (byte as char).to_string(),
            other => format!("%{other:02X}"),
        })
        .collect()
}

#[tokio::test]
async fn a_line_in_the_familiar_syntax_holds_a_boards_rows_to_what_it_says() {
    let rig = Rig::new().await;
    board(&rig).await;
    let me = format!("user:{}", rig.read("/api/me").await["account"]["id"].as_str().unwrap());
    let bug = rig.read("/api/collections/shop/kinds/records").await;
    let bug = bug["records"].as_array().unwrap().iter().find(|kind| kind["data"]["title"] == "Bug").unwrap()
        ["id"]
        .clone();
    let cart = add(&rig, "A cart", json!({ "labels": ["ui"], "fields": { "kind": bug } })).await;
    let wheel = add(&rig, "A wheel", json!({ "labels": ["ui", "ops"] })).await;
    let bell = add(&rig, "A bell", json!({ "labels": ["ops"] })).await;
    rig.call(
        Method::PATCH,
        &format!("/api/board/items/{cart}"),
        Some(&rig.token),
        Some(json!({ "assignee": me })),
    )
    .await;
    rig.call(
        Method::PATCH,
        &format!("/api/board/items/{bell}"),
        Some(&rig.token),
        Some(json!({ "status": "done" })),
    )
    .await;

    let (ids, read) = queried(&rig, "is:open label:ui").await;
    assert_eq!(ids, [cart.clone(), wheel.clone()], "{read}");
    assert_eq!(
        read["filter"],
        json!([
            { "field": "status", "is": "none", "value": ["done"] },
            { "field": "labels", "is": "any", "value": ["ui"] },
        ])
    );
    assert_eq!(queried(&rig, "is:closed").await.0, std::slice::from_ref(&bell));
    assert_eq!(queried(&rig, "assignee:@me").await.0, std::slice::from_ref(&cart));
    assert_eq!(queried(&rig, "no:assignee is:open").await.0, std::slice::from_ref(&wheel));
    // A kind by what it is called, in any case; a label not held, with `-`.
    assert_eq!(queried(&rig, "type:bug").await.0, std::slice::from_ref(&cart));
    assert_eq!(queried(&rig, "-label:ops").await.0, std::slice::from_ref(&cart));
    // What is no qualifier is searched for, and said back.
    let (ids, read) = queried(&rig, "label:ui wheel").await;
    assert_eq!((ids, &read["find"]), (vec![wheel.clone()], &json!("wheel")));
    // What cannot be read is said, and holds nothing back.
    let (ids, read) = queried(&rig, "flavour:mint label:ops kind:epic").await;
    assert_eq!(ids, [wheel.clone(), bell.clone()], "{read}");
    let unread: Vec<&str> =
        read["unread"].as_array().unwrap().iter().map(|one| one["said"].as_str().unwrap()).collect();
    assert_eq!(unread, ["flavour:mint", "kind:epic"], "{read}");
}

#[tokio::test]
async fn a_line_read_of_a_view_is_held_with_its_own_filter_and_changes_nothing_kept() {
    let rig = Rig::new().await;
    board(&rig).await;
    let cart = add(&rig, "A cart", json!({ "labels": ["ui"] })).await;
    add(&rig, "A wheel", json!({ "labels": ["ops"] })).await;
    let view = json!({ "name": "ui", "kind": "board", "by": "status", "filter": [{ "field": "labels", "is": "any", "value": ["ui"] }] });
    rig.send("/api/collections/shop/board/views", view).await;
    let path = format!("/api/collections/shop/board/rows?view=ui&q={}", urlencode("is:open"));
    let answer = rig.read(&path).await;
    let ids: Vec<&str> =
        answer["rows"].as_array().unwrap().iter().map(|row| row["id"].as_str().unwrap()).collect();
    assert_eq!(ids, [cart.as_str()], "{answer}");
    // The view keeps its own filter alone.
    let tables = rig.read("/api/collections?project=shop").await;
    let board =
        tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == "board").unwrap().clone();
    let kept = board["views"].as_array().unwrap().iter().find(|one| one["name"] == "ui").unwrap().clone();
    assert_eq!(kept["filter"].as_array().map(Vec::len), Some(1), "{kept}");
}
