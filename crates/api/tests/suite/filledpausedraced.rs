//! `std/fills` 5 raced against 4 (card 1637), each with the `std/fill` it starts: 4 with 5, as they last shipped
//! (`raced/fills4.js`, `raced/fill5.js`, loaded as the factory's own and so used in place of what ships), and 5 with 6
//! as they ship. The same work is played on each, in a factory of its own: a pipeline set, said to, paused, said to
//! while paused, turned on, said to, taken away, said to while gone, set again and said to. Counted and never scored
//! (no contest of speed): each table as it was left, each round by the name its event said, how each ended, and how
//! many processes filled it.
//!
//! The one difference meant: what was said while it was paused. 4 stopped its fill as it was paused and started
//! another as it was turned on, which began from then: that event has no round and no row. 5 keeps its fill, paused,
//! and turned on it takes that event: a round and a row. So 4 filled with three processes and 5 with two (one for
//! the pipeline before it was taken away, one after it was set again). Everything else comes out the same:
//! what was said while it was taken away is filled by neither, and set again each fills from then.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::filled::{BUILDS, key, said, set, shop};
use crate::filledpaused::ended;

/// What one way's work came to.
#[derive(Debug)]
struct Played {
    rows: Vec<Value>,
    rounds: Vec<(String, String)>,
    fills: usize,
}

async fn emitted(rig: &Rig, token: &str, name: &str) {
    let data = json!({ "name": name, "secs": 1 });
    let (status, answer) = rig.call(Method::POST, "/api/emit/build.ran", Some(token), Some(data)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

async fn switched(rig: &Rig, on: bool) {
    let path = "/api/fills/shop/Builds/on";
    let (status, answer) = rig.call(Method::PUT, path, Some(&rig.token), Some(json!({ "on": on }))).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

/// A rig of `shop` whose keeper and fill are those of `way`: `4r`, as they last shipped; else what ships.
async fn raced(way: &str) -> Rig {
    let rig = shop().await;
    if way == "4r" {
        for (version, text) in [("4", include_str!("raced/fills4.js")), ("5", include_str!("raced/fill5.js"))]
        {
            let source = text.replacen(&format!("  version: \"{version}\",\n"), "", 1);
            let loaded = rig.send("/api/blueprints", json!({ "source": source })).await;
            assert!(loaded["version"].is_string(), "{loaded}");
        }
    }
    rig
}

async fn played(way: &str) -> Played {
    let rig = raced(way).await;
    let (status, made) = set(&rig, BUILDS).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let token = key(&rig, "build.ran").await;
    let mark = rig.mark();
    said(&rig, &token, "build.ran", "x", json!({ "name": "on", "secs": 1 })).await;
    switched(&rig, false).await;
    emitted(&rig, &token, "paused").await;
    switched(&rig, true).await;
    emitted(&rig, &token, "resumed").await;
    ended(&rig, mark, "resumed").await;
    let (status, gone) = rig.call(Method::DELETE, "/api/fills/shop/Builds", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    emitted(&rig, &token, "gone").await;
    set(&rig, BUILDS).await;
    emitted(&rig, &token, "again").await;
    ended(&rig, mark, "again").await;

    let read = rig.read("/api/collections/shop/builds/records").await;
    let mut rows: Vec<Value> =
        read["records"].as_array().unwrap().iter().map(|row| row["data"]["name"].clone()).collect();
    rows.sort_by_key(|name| name.as_str().unwrap_or_default().to_string());
    let query = journal::EventQuery {
        after: mark,
        topics: "run.finished".into(),
        limit: 10_000,
        ..Default::default()
    };
    let mut rounds = Vec::new();
    for finished in rig.said(query).await.into_iter().filter(|event| event.data["flow"] == "on.heard") {
        let run =
            rig.read(&format!("/api/runs/{}", finished.source.run.as_deref().unwrap_or_default())).await;
        let name = run["event"]["data"]["name"].as_str().unwrap_or_default().to_string();
        rounds.push((name, finished.data["status"].as_str().unwrap_or_default().to_string()));
    }
    let listed = rig.read("/api/processes?project=shop&limit=1000").await;
    let fills = listed["instances"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| {
            one["blueprint"].as_str().is_some_and(|named| kernel::worded::bare(named) == "std/fill")
        })
        .count();
    Played { rows, rounds, fills }
}

#[tokio::test]
async fn fills_5_takes_what_was_said_while_paused_and_otherwise_comes_to_what_4_did() {
    let four = played("4r").await;
    let five = played("5").await;
    eprintln!("4: {four:?}\n5: {five:?}");
    let ok =
        |names: &[&str]| names.iter().map(|name| (name.to_string(), "ok".to_string())).collect::<Vec<_>>();
    assert_eq!(four.rounds, ok(&["on", "resumed", "again"]), "4 began again from where it was turned on");
    assert_eq!(five.rounds, ok(&["on", "paused", "resumed", "again"]), "5 took what was said while paused");
    assert_eq!(four.rows, [json!("again"), json!("on"), json!("resumed")]);
    assert_eq!(five.rows, [json!("again"), json!("on"), json!("paused"), json!("resumed")]);
    assert_eq!((four.fills, five.fills), (3, 2), "4 stopped one as it was paused and started another");
}
