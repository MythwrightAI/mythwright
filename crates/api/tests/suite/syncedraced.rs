//! `std/synced` 2 raced against 1 (card 891): 2 follows a watched file
//! from its own first moment (`instance.active`), and asks for a round as
//! it does where the file is other than the last round read; 1 followed it
//! in a step of its first run, so a change said before it was active was
//! heard by nobody, and one written before the following began was taken
//! for how the file is.
//!
//! The same work is played twice, each in a factory of its own with a
//! comparison of `std/synced` whose one way is the version raced: 1 as it
//! last shipped (`raced/synced1.js`, loaded as the factory's own), and 2 as
//! it ships. A file connected and kept in sync as it changes, written as
//! soon as it is connected; written again once it is followed; written
//! while its pipeline is paused, and resumed; written while the factory is
//! stopped, and started again. Counted and never scored: each part's
//! rounds and what each came to, and the table as each part left it. They
//! are to come out the same but where the file was written before it was
//! followed, which 2 reads as the following begins and 1 never read.

use kernel::ManualClock;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::selfsynced::{SETTLE, changed_customers, connected, folder, shop, write, write_in};

/// Waits until nothing has been said for a moment and no run or agent turn is under way, moving the clock past
/// each wait for the file to be quiet as it is said.
async fn settled(rig: &Rig, clock: &ManualClock) {
    let mut follow = rig.follow("**");
    crate::soon("the factory to come to rest", async {
        loop {
            if let Ok(event) =
                tokio::time::timeout(std::time::Duration::from_millis(400), follow.next()).await
            {
                if event.is_ok_and(|event| event.topic == "project.connect.changing") {
                    clock.advance(SETTLE);
                }
                continue;
            }
            let (runs, turns, _) = crate::observed::at_work(rig).await;
            if runs == 0 && turns == 0 {
                return;
            }
        }
    })
    .await;
}

/// The rounds of the file begun after `after` (a [`Rig::mark`]), in the order they were begun: what each came to.
/// The order is the journal's: an instance's `created` is the test's clock, which two rounds begun before it is moved
/// share, and a list of them gives those newest first.
async fn rounds(rig: &Rig, after: u64) -> Vec<Value> {
    let asked = journal::EventQuery { topics: "instance.started".into(), after, ..Default::default() };
    let mut came = Vec::new();
    for started in rig.said(asked).await {
        let key = started.data["key"].as_str().unwrap_or_default();
        let blueprint = started.data["blueprint"].as_str().unwrap_or_default();
        if !key.starts_with("sync-") || kernel::worded::bare(blueprint) != "std/connect" {
            continue;
        }
        let instance = started.source.instance.clone().unwrap();
        let runs = rig.read(&format!("/api/runs?instance={instance}&limit=10")).await;
        let main = runs["runs"].as_array().unwrap().iter().find(|run| run["flow"] == "main").cloned();
        let outputs = match main {
            Some(run) => {
                rig.read(&format!("/api/runs/{}", run["id"].as_str().unwrap())).await["outputs"].clone()
            }
            None => Value::Null,
        };
        came.push(json!([outputs["came"], outputs["began"], outputs["added"], outputs["changed"]]));
    }
    came
}

/// The table as it is: each client's email and age, in order.
async fn table(rig: &Rig) -> Vec<Value> {
    let records = rig.read("/api/collections/shop/clients/records").await;
    let mut rows: Vec<Value> = records["records"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| json!([row["data"]["email"], row["data"]["age"]]))
        .collect();
    rows.sort_by_key(Value::to_string);
    rows
}

/// What each part of the work came to: the rounds it began, and the table after it.
type Parts = Vec<(&'static str, Vec<Value>, Vec<Value>)>;

/// Once the factory is at rest, what the part `called` came to: the rounds begun since the part before it was seen.
async fn part(rig: &Rig, clock: &ManualClock, called: &'static str, seen: &mut u64, parts: &mut Parts) {
    settled(rig, clock).await;
    parts.push((called, rounds(rig, *seen).await, table(rig).await));
    *seen = rig.mark();
}

async fn played(way: &str) -> Parts {
    let mut parts: Parts = Vec::new();
    let (mut rig, clock) = shop(&format!("api-syncedraced-{way}"), None).await;
    let version = match way {
        "1" => {
            // Its text as it shipped at 1, which names no version here: 1 is found as what ships now, and the text
            // loaded is known by its hash.
            let source = include_str!("raced/synced1.js").replacen("  version: \"1\",\n", "", 1);
            // Handed its pipeline as its keeper hands it since 3 (card 901), by its name with the row as `row`: 1
            // acts on the row as it did, and decides nothing else otherwise.
            let source = source
                .replacen(
                    "  takes: [\n",
                    "  takes: [\n    { name: \"row\", kind: \"text\", optional: true, says: \"The row.\" },\n",
                    1,
                )
                .replace("${params.pipeline}", "${params.row ?? params.pipeline}")
                .replacen(
                    "  var about = view.about || {};\n",
                    "  var about = view.about || {};\n  if (about.row) about.pipeline = about.row;\n",
                    1,
                );
            let loaded = rig.send("/api/blueprints", json!({ "source": source })).await;
            loaded["version"].as_str().unwrap_or_else(|| panic!("{loaded}")).to_string()
        }
        _ => way.to_string(),
    };
    let one = json!({ "name": format!("v{way}"), "blueprint": "std/synced", "version": version });
    let asked = json!({ "name": "synced", "project": "shop", "of": "std/synced", "ways": [one] });
    assert_eq!(rig.send("/api/comparisons", asked).await["of"], "std/synced");
    let mut seen: u64 = 0;

    // Connected, and written at once, as somebody saving the file as soon as it is connected would.
    connected(&rig, "watch").await;
    write(&rig, &changed_customers());
    part(&rig, &clock, "written as it is connected", &mut seen, &mut parts).await;

    // Written again once both have long been listening.
    write(&rig, &changed_customers().replace("pro,40", "pro,41"));
    part(&rig, &clock, "written once it is followed", &mut seen, &mut parts).await;

    // Paused, written, and resumed: a new instance, which follows the file from its first moment.
    let on = |on: bool| json!({ "on": on });
    let (status, _) =
        rig.call(Method::PUT, "/api/fills/shop/Clients/on", Some(&rig.token), Some(on(false))).await;
    assert_eq!(status, StatusCode::OK);
    settled(&rig, &clock).await;
    write(&rig, &changed_customers().replace("pro,40", "pro,42"));
    let (status, _) =
        rig.call(Method::PUT, "/api/fills/shop/Clients/on", Some(&rig.token), Some(on(true))).await;
    assert_eq!(status, StatusCode::OK);
    part(&rig, &clock, "written while paused, and resumed", &mut seen, &mut parts).await;

    // Written while the factory is stopped, and started again.
    let at = folder(&rig);
    rig.stop().await;
    write_in(&at, &changed_customers().replace("pro,40", "pro,43"));
    rig.start().await;
    part(&rig, &clock, "written while the factory was stopped", &mut seen, &mut parts).await;

    // Which versions its instances ran.
    let listed = rig.read("/api/processes?project=shop&limit=1000").await;
    let ran: std::collections::BTreeSet<String> = listed["instances"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|one| one["blueprint"].as_str())
        .filter(|blueprint| kernel::worded::bare(blueprint) == "std/synced")
        .map(str::to_string)
        .collect();
    assert!(!ran.is_empty(), "{listed}");
    if way == "2" {
        assert_eq!(ran.into_iter().collect::<Vec<_>>(), ["std/synced@2"], "2 as it ships");
    } else {
        assert!(!ran.contains("std/synced@2"), "1 as it last shipped, by its hash: {ran:?}");
    }
    parts
}

#[tokio::test]
async fn synced_2_reads_what_was_written_before_it_listened_and_otherwise_comes_to_what_1_did() {
    let one = played("1").await;
    let two = played("2").await;
    let said = |parts: &Parts| -> String {
        let part = |(called, rounds, table): &(&str, Vec<Value>, Vec<Value>)| {
            format!("{called}: {rounds:?}, leaving {table:?}")
        };
        parts.iter().map(part).collect::<Vec<_>>().join("; ")
    };
    eprintln!("1: {}\n2: {}", said(&one), said(&two));
    let synced = |change: u64| json!(["synced", "watch", 0, change]);
    // 2, each part as it is meant: what was written before it was followed read as the following began.
    assert_eq!(two[0].1, [json!(["synced", "watch", 1, 1])], "2, written as it is connected");
    assert_eq!(two[1].1, [synced(1)], "2, written once it is followed");
    assert_eq!(two[2].1, [synced(1)], "2, written while paused");
    assert_eq!(two[3].1, [synced(1)], "2, written while the factory was stopped");
    // 1 the same where the file was written while it listened.
    assert_eq!(one[1].1.len(), 1, "1, written once it is followed: {}", said(&one));
    assert_eq!(one[3].1, two[3].1, "the same once started again");
    assert_eq!(one[3].2, two[3].2, "the table the same at the end");
    // Where it was written before it was followed, 1 began no round.
    assert!(one[2].1.is_empty(), "1 never read what was written while it was paused: {}", said(&one));
}
