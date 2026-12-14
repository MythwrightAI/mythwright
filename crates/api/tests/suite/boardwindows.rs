//! A board read a column's window at a time (`routes::lanes`), as a page
//! that lays it out in columns reads it: each column's first cards with how
//! many it has, a long column newest first, the next window of one column
//! by the cursor it was handed, what is said of the cards left out so that
//! a card's parts and parent are told whole; and one card read by itself.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::held::key;

async fn shop() -> Rig {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
    rig
}

async fn add(rig: &Rig, title: &str, status: &str, more: Value) -> String {
    let card = json!({ "title": title, "status": status, "fields": more });
    rig.send("/api/board/shop/items", card).await["id"].as_str().unwrap().to_string()
}

fn ids(cards: &Value) -> Vec<String> {
    cards.as_array().unwrap().iter().map(|card| card["id"].as_str().unwrap().to_string()).collect()
}

#[tokio::test]
async fn a_long_column_comes_newest_first_a_window_at_a_time_counted_whole_and_its_parts_told_whole() {
    let rig = shop().await;
    let feature = add(&rig, "Sell mugs", "ready", json!({})).await;
    let mut done = Vec::new();
    for nth in 0..60 {
        // The first done is part of the feature, and is left out of the first window.
        let more = if nth == 0 { json!({ "part_of": feature }) } else { json!({}) };
        done.push(add(&rig, &format!("Done {nth}"), "done", more).await);
    }
    // A card in Ready that is part of the first done, which is left out.
    let part = add(&rig, "Glaze them", "ready", json!({ "part_of": done[0] })).await;

    let board = rig.read("/api/board/shop?first=50").await;
    let windows = &board["windows"];
    assert_eq!(
        (windows["done"]["total"].as_u64(), windows["done"]["sort"].as_str()),
        (Some(60), Some("arrived")),
        "{windows}"
    );
    assert_eq!(
        (windows["ready"]["total"].as_u64(), windows["ready"]["sort"].as_str()),
        (Some(2), Some("placed"))
    );
    assert!(windows["ready"]["after"].is_null() && windows["draft"]["total"] == 0, "{windows}");
    let items = ids(&board["items"]);
    let first: Vec<String> = items.iter().filter(|id| done.contains(id)).cloned().collect();
    let newest: Vec<String> = done.iter().rev().take(50).cloned().collect();
    assert_eq!(first, newest, "Done's newest fifty, the last put there first");
    assert!(items.contains(&feature) && items.contains(&part));
    assert_eq!(
        board["rest"],
        json!([[done[0], "done", feature]]),
        "what is part of something among those left out"
    );
    assert_eq!(
        board["called"],
        json!({ done[0].clone(): "Done 0" }),
        "what a card answered is part of, called"
    );

    // The rest a window at a time, from where the first left off, each card once.
    let after = windows["done"]["after"].as_str().unwrap();
    let next =
        rig.read(&format!("/api/board/shop/columns/done/cards?sort=arrived&limit=8&after={after}")).await;
    assert_eq!(next["total"], 60);
    let mut rest = ids(&next["cards"]);
    assert_eq!(rest, done.iter().rev().skip(50).take(8).cloned().collect::<Vec<_>>());
    let after = next["after"].as_str().unwrap();
    let last = rig.read(&format!("/api/board/shop/columns/done/cards?sort=arrived&after={after}")).await;
    assert!(last["after"].is_null(), "{last}");
    rest.extend(ids(&last["cards"]));
    assert_eq!(rest, done.iter().rev().skip(50).cloned().collect::<Vec<_>>());

    // A cursor of one order is no cursor of another; an order nobody offers is refused.
    let (status, _) = rig.get(&format!("/api/board/shop/columns/done/cards?sort=newest&after={after}")).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, said) = rig.get("/api/board/shop?first=50&sort=sideways").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");

    // A column's own order is read in that order; and the board asked whole is whole.
    let lanes = json!({ "done": "newest" }).to_string();
    let newest = rig.read(&format!("/api/board/shop?first=5&lanes={lanes}")).await;
    assert_eq!(newest["windows"]["done"]["sort"], "newest");
    assert_eq!(ids(&rig.read("/api/board/shop").await["items"]).len(), 62);
}

#[tokio::test]
async fn one_card_is_read_as_the_board_lists_it_by_whoever_may_read_the_board() {
    let rig = shop().await;
    let mugs = add(&rig, "Sell mugs", "ready", json!({})).await;
    let card = rig.read(&format!("/api/board/items/{mugs}")).await;
    let listed = rig.read("/api/board/shop").await["items"][0].clone();
    assert_eq!(card, listed);
    assert_eq!((card["title"].as_str(), card["status"].as_str()), (Some("Sell mugs"), Some("ready")));

    let narrow = key(&rig, &["projects:read"]).await;
    let (status, _) = rig.call(Method::GET, &format!("/api/board/items/{mugs}"), Some(&narrow), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = rig.call(Method::GET, "/api/board/shop/columns/ready/cards", Some(&narrow), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _) =
        rig.call(Method::DELETE, &format!("/api/board/items/{mugs}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = rig.get(&format!("/api/board/items/{mugs}")).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "a card taken away is not found");
}
