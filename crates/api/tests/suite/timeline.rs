//! Every card's times, with nothing turned on (`agents::timeline`): on
//! the card with its path (`times` of `GET /api/board/items/{id}/path`),
//! and for every card of a board a window at a time (`GET
//! /api/board/{project}/times`), each read from the card's history as it
//! is asked, on a clock the test moves. Read by whoever may read the
//! board, and by nobody else. Counted, never scored.

use std::sync::Arc;
use std::time::Duration;

use kernel::ManualClock;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::lanes::move_card;

const MINUTE: i64 = 60_000;

/// How long it was in each column it left, by column, in minutes.
fn spent(times: &Value) -> Vec<(String, i64)> {
    let each = times["spent"].as_array().unwrap().iter();
    each.map(|one| (one["column"].as_str().unwrap().to_string(), one["ms"].as_i64().unwrap() / MINUTE))
        .filter(|(_, minutes)| *minutes > 0)
        .collect()
}

#[tokio::test]
async fn every_cards_times_are_on_it_and_on_a_view_of_its_board_read_from_its_history_with_nothing_turned_on()
{
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::with("api-timeline", move |config, _| config.clock = Some(Arc::new(moved))).await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["board"] })).await;
    let add = |title: &'static str| {
        let rig = &rig;
        async move {
            rig.send("/api/board/shop/items", json!({ "title": title, "labels": ["bakery"] })).await["id"]
                .as_str()
                .unwrap()
                .to_string()
        }
    };
    let after = |minutes: u64, id: String, column: &'static str| {
        let (rig, clock) = (&rig, &clock);
        async move {
            clock.advance(Duration::from_secs(60 * minutes));
            move_card(rig, &id, column, None).await;
        }
    };
    let baked = add("Bake the bread").await;
    let begun = rig.read(&format!("/api/board/items/{baked}/path")).await["times"]["added"].as_i64().unwrap();
    after(30, baked.clone(), "doing").await;
    after(15, baked.clone(), "review").await;
    after(5, baked.clone(), "doing").await;
    after(10, baked.clone(), "done").await;
    let sold = add("Sell the loaves").await;
    after(10, sold.clone(), "ready").await;
    after(5, sold.clone(), "doing").await;
    clock.advance(Duration::from_secs(60 * 7));

    // On the card: when it was added and done, each column, sent back, who worked it.
    let done = rig.read(&format!("/api/board/items/{baked}/path")).await["times"].clone();
    assert_eq!((&done["came"], &done["whole"]), (&json!("done"), &json!(true)), "{done}");
    assert_eq!(done["done"].as_i64().unwrap() - begun, 60 * MINUTE, "{done}");
    assert_eq!(spent(&done), [("backlog".into(), 30), ("doing".into(), 25), ("review".into(), 5)], "{done}");
    assert_eq!(
        (&done["back"], &done["reached"], &done["worked"]),
        (&json!(1), &json!(1), &json!(["Ada"])),
        "{done}"
    );
    // One not done says where it is and since when; its time there so far is the reader's to count.
    let on = rig.read(&format!("/api/board/items/{sold}/path")).await["times"].clone();
    assert_eq!((&on["came"], &on["done"]), (&json!("on"), &Value::Null), "{on}");
    assert_eq!(spent(&on), [("backlog".into(), 10), ("ready".into(), 5)], "{on}");
    assert_eq!(on["since"].as_i64().unwrap() - on["added"].as_i64().unwrap(), 15 * MINUTE, "{on}");

    // Every card's, a window at a time, as each card says it.
    let all = rig.read("/api/board/shop/times").await;
    assert_eq!(all["columns"], json!(["backlog", "ready", "doing", "review", "done"]), "{all}");
    let cards: Vec<&str> =
        all["cards"].as_array().unwrap().iter().map(|one| one["card"].as_str().unwrap()).collect();
    assert_eq!(cards, [baked.as_str(), sold.as_str()], "{all}");
    assert_eq!(
        (&all["cards"][0]["title"], &all["cards"][1]["status"]),
        (&json!("Bake the bread"), &json!("doing"))
    );
    // And its labels, which a view of the times is filtered and gathered by.
    assert_eq!(all["cards"][0]["labels"], json!(["bakery"]), "{all}");
    assert_eq!(spent(&all["cards"][0]), spent(&done));
    assert!(all["after"].is_null(), "{all}");
    let first = rig.read("/api/board/shop/times?limit=1").await;
    assert_eq!(first["cards"].as_array().unwrap().len(), 1, "{first}");
    let after = first["after"].as_str().expect("a window that is not the last says where the next begins");
    let next = rig.read(&format!("/api/board/shop/times?limit=1&after={after}")).await;
    assert_eq!(next["cards"][0]["card"], json!(sold), "{next}");

    // Whoever may not read the board reads neither.
    let less = crate::held::key(&rig, &["projects:read", "records:read"]).await;
    for path in ["/api/board/shop/times".to_string(), format!("/api/board/items/{baked}/path")] {
        let (status, refused) = rig.call(Method::GET, &path, Some(&less), None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{path}: {refused}");
    }
}
