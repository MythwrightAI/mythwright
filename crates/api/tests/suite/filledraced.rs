//! `std/fill` 4 raced against 3 (card 951, O3): 4 takes an event that carries a list of rows (`[source] items`) in
//! one step, `fill.items`; a contract with no `items` is a round as 3's.
//!
//! The same work is played twice, each in a factory of its own with a comparison of `std/fill` whose one way is the
//! version raced: 3 as it last shipped (`raced/fill3.js`, loaded as the factory's own), and 4 as it ships. A pipeline
//! of builds known by their names, said three times (added, changed, the same again); and the project's Spans, sent
//! over OTLP twice with the same ids. Counted and never scored: each round's rows added and changed, its steps and
//! what it said, and each table as it was left. They are to come out the same for the builds; for the spans, 4 writes
//! a row of each and changes them, where 3 makes each event one row, finds no `id` in it and writes nothing.

use reqwest::StatusCode;
use serde_json::{Value, json};

use crate::Rig;
use crate::filled::{BUILDS, key, said, set};
use crate::telemetried::{round_after, rows, sent, shop, spans};

/// One round as it is counted: its rows added and changed, how many steps it took, and how many events it said.
async fn counted(rig: &Rig, run: &Value) -> Value {
    let id = run["id"].as_str().unwrap();
    let query = journal::EventQuery { run: Some(id.to_string()), limit: 10_000, ..Default::default() };
    let events = rig.said(query).await.len();
    json!({
        "added": run["outputs"]["added"], "changed": run["outputs"]["changed"],
        "none": run["outputs"]["none"], "steps": run["steps"].as_array().map_or(0, Vec::len), "events": events,
    })
}

/// What one way's work came to: each round counted, then each table.
struct Played {
    rounds: Vec<Value>,
    builds: Vec<Value>,
    spans: Vec<Value>,
    ran: std::collections::BTreeSet<String>,
}

async fn played(way: &str) -> Played {
    let (rig, token) = shop(Rig::new().await).await;
    let version = match way {
        "3" => {
            // Its text as it shipped at 3, which names no version here: it is known by its hash.
            let source = include_str!("raced/fill3.js").replacen("  version: \"3\",\n", "", 1);
            let loaded = rig.send("/api/blueprints", json!({ "source": source })).await;
            loaded["version"].as_str().unwrap_or_else(|| panic!("{loaded}")).to_string()
        }
        _ => way.to_string(),
    };
    let one = json!({ "name": format!("v{way}"), "blueprint": "std/fill", "version": version });
    let asked = json!({ "name": "fill", "project": "shop", "of": "std/fill", "ways": [one] });
    assert_eq!(rig.send("/api/comparisons", asked).await["of"], "std/fill");

    let mut rounds = Vec::new();
    // Builds, one row an event: added, changed, and the same again.
    let (status, made) = set(&rig, BUILDS).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let builder = key(&rig, "build.ran").await;
    for data in [
        json!({ "name": "cli", "secs": 201, "result": "passed" }),
        json!({ "name": "cli", "secs": 190, "result": "failed" }),
        json!({ "name": "cli", "secs": 190, "result": "failed" }),
    ] {
        let run = said(&rig, &builder, "build.ran", "build.sh", data).await;
        assert_eq!(run["status"], "ok", "{run}");
        rounds.push(counted(&rig, &run).await);
    }
    // Spans, many rows an event: two, then the same ids, one renamed.
    let contract = shaped::insights::for_project(shaped::telemetry::TELEMETRY[0].2, "shop");
    let (status, made) = set(&rig, &contract).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    for body in [
        spans(&[(1, "GET /items/1"), (2, "GET /items/2")]),
        spans(&[(1, "GET /items/one"), (2, "GET /items/2")]),
    ] {
        let mark = rig.mark();
        assert_eq!(sent(&rig, &token, "traces", &body).await, StatusCode::OK);
        let run = round_after(&rig, mark).await;
        assert_eq!(run["status"], "ok", "{run}");
        rounds.push(counted(&rig, &run).await);
    }
    let builds = rows(&rig, "builds")
        .await
        .into_iter()
        .map(|row| json!([row["name"], row["seconds"], row["result"]]))
        .collect();
    let spans = rows(&rig, "spans").await.into_iter().map(|row| row["name"].clone()).collect();
    let listed = rig.read("/api/processes?project=shop&limit=1000").await;
    let ran = listed["instances"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|one| one["blueprint"].as_str())
        .filter(|blueprint| kernel::worded::bare(blueprint) == "std/fill")
        .map(str::to_string)
        .collect();
    Played { rounds, builds, spans, ran }
}

#[tokio::test]
async fn fill_4_writes_an_events_items_together_and_otherwise_comes_to_what_3_did() {
    let three = played("3").await;
    let four = played("4").await;
    eprintln!("3: {:?}\n   builds {:?}, spans {:?}", three.rounds, three.builds, three.spans);
    eprintln!("4: {:?}\n   builds {:?}, spans {:?}", four.rounds, four.builds, four.spans);
    assert_eq!(four.ran.iter().collect::<Vec<_>>(), ["std/fill@4"], "4 as it ships");
    assert!(!three.ran.contains("std/fill@4"), "3 as it last shipped, by its hash: {:?}", three.ran);
    // The builds: each round the same, and the table the same.
    assert_eq!(three.rounds[..3], four.rounds[..3], "a contract with no items is a round as 3's");
    assert_eq!(three.builds, four.builds);
    assert_eq!(four.builds, [json!(["cli", 190, "failed"])]);
    // The spans: 4 writes a row of each item and changes them by their ids, in one step a round.
    assert_eq!((&four.rounds[3]["added"], &four.rounds[3]["changed"]), (&json!(2), &json!(0)));
    assert_eq!((&four.rounds[4]["added"], &four.rounds[4]["changed"]), (&json!(0), &json!(1)));
    assert_eq!(four.rounds[3]["steps"], 2, "the contract read, and one step that writes");
    assert_eq!(four.spans, [json!("GET /items/one"), json!("GET /items/2")]);
    // 3 makes the event one row, finds no `id` in it, and writes nothing.
    assert!(three.spans.is_empty(), "{:?}", three.spans);
    assert!(
        three.rounds[3]["none"].as_str().is_some_and(|none| none.contains("`id`")),
        "{:?}",
        three.rounds[3]
    );
}
