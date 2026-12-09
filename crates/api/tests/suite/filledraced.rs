//! `std/fill` 4 raced against 3 (card 951, O3): 4 takes an event that carries a list of rows (`[source] items`) in
//! one step, `fill.items`; a contract with no `items` is a round as 3's. And 5 against 4 (card 1206, T1): 5 says how
//! many items its contract's `[source] where` passed over; the rows are the same.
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

/// A rig of `shop` whose `std/fill` is the way raced: `3` and `4r` as they last shipped (`raced/`, loaded as the
/// factory's own, which names no version here: each is known by its hash), else the version that ships.
async fn raced(way: &str) -> (Rig, String) {
    let (rig, token) = shop(Rig::new().await).await;
    let shipped = match way {
        "3" => Some(("3", include_str!("raced/fill3.js"))),
        "4r" => Some(("4", include_str!("raced/fill4.js"))),
        _ => None,
    };
    let version = match shipped {
        Some((version, text)) => {
            let source = text.replacen(&format!("  version: \"{version}\",\n"), "", 1);
            let loaded = rig.send("/api/blueprints", json!({ "source": source })).await;
            loaded["version"].as_str().unwrap_or_else(|| panic!("{loaded}")).to_string()
        }
        None => way.to_string(),
    };
    let one = json!({ "name": format!("v{way}"), "blueprint": "std/fill", "version": version });
    let asked = json!({ "name": "fill", "project": "shop", "of": "std/fill", "ways": [one] });
    assert_eq!(rig.send("/api/comparisons", asked).await["of"], "std/fill");
    (rig, token)
}

/// What `rig` ran of `std/fill`, by version.
async fn ran(rig: &Rig) -> std::collections::BTreeSet<String> {
    let listed = rig.read("/api/processes?project=shop&limit=1000").await;
    listed["instances"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|one| one["blueprint"].as_str())
        .filter(|blueprint| kernel::worded::bare(blueprint) == "std/fill")
        .map(str::to_string)
        .collect()
}

async fn played(way: &str) -> Played {
    let (rig, token) = raced(way).await;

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
    Played { rounds, builds, spans, ran: ran(&rig).await }
}

#[tokio::test]
async fn fill_4_writes_an_events_items_together_and_otherwise_comes_to_what_3_did() {
    let three = played("3").await;
    let four = played("4r").await;
    eprintln!("3: {:?}\n   builds {:?}, spans {:?}", three.rounds, three.builds, three.spans);
    eprintln!("4: {:?}\n   builds {:?}, spans {:?}", four.rounds, four.builds, four.spans);
    assert_eq!(four.ran.len(), 1, "4 as it last shipped, by its hash: {:?}", four.ran);
    assert!(three.ran.is_disjoint(&four.ran), "3 and 4 each by its hash: {:?} {:?}", three.ran, four.ran);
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

/// One round of Checkout errors (the design's example, whose `where` keeps the storefront's failed checkout spans) as
/// it is counted: its rows added and changed, what it said it passed over, and its steps.
async fn filtered(way: &str) -> (Vec<Value>, Vec<Value>, std::collections::BTreeSet<String>) {
    use crate::telemetried::tabled::{CHECKOUT, span, traces};
    let (rig, token) = raced(way).await;
    let (status, made) = set(&rig, CHECKOUT).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let mut rounds = Vec::new();
    for body in [
        traces(
            "storefront",
            vec![
                span(1, "POST /checkout", "/checkout", true, &[]),
                span(2, "GET /cart", "/cart", false, &[]),
            ],
        ),
        traces(
            "storefront",
            vec![span(1, "POST /checkout/pay", "/checkout", true, &[]), span(3, "GET /", "/", true, &[])],
        ),
    ] {
        let mark = rig.mark();
        assert_eq!(sent(&rig, &token, "traces", &body).await, StatusCode::OK);
        let run = round_after(&rig, mark).await;
        assert_eq!(run["status"], "ok", "{run}");
        let outputs = &run["outputs"];
        rounds.push(json!([
            outputs["added"],
            outputs["changed"],
            outputs["filtered"],
            run["steps"].as_array().map_or(0, Vec::len)
        ]));
    }
    let kept = rows(&rig, "checkout-errors").await.into_iter().map(|row| row["name"].clone()).collect();
    (rounds, kept, ran(&rig).await)
}

#[tokio::test]
async fn fill_5_writes_the_rows_4_did_and_says_how_many_items_its_where_passed_over() {
    let (four, four_kept, four_ran) = filtered("4r").await;
    let (five, five_kept, five_ran) = filtered("5").await;
    eprintln!("4: {four:?} {four_kept:?}\n5: {five:?} {five_kept:?}");
    assert_eq!(five_ran.iter().collect::<Vec<_>>(), ["std/fill@5"], "5 as it ships");
    assert!(!four_ran.contains("std/fill@5"), "4 as it last shipped, by its hash: {four_ran:?}");
    // The same rows, by the same steps: the filter is the step's that writes, which both hand the contract whole.
    assert_eq!(four_kept, five_kept);
    assert_eq!(five_kept, [json!("POST /checkout/pay")]);
    let without_filtered =
        |rounds: &[Value]| rounds.iter().map(|one| json!([one[0], one[1], one[3]])).collect::<Vec<_>>();
    assert_eq!(without_filtered(&four), without_filtered(&five));
    assert_eq!(five, [json!([1, 0, 1, 2]), json!([0, 1, 1, 2])]);
    // 4 says nothing of what it passed over.
    assert!(four.iter().all(|one| one[2].is_null()), "{four:?}");
}
