//! A pipeline's round keeps what it decided, never the table it read (card
//! 1130). A step's output is kept with its run for as long as the run is,
//! and a restart takes it up from there: a round that read the table of
//! trains whole to find one train kept the whole table in that step, round
//! after round, and a factory's journal came to most of its size in such
//! steps. Each read now keeps the rows it decides on (the train its key
//! names, the installs of its release), and what reads a round (its run,
//! the pipeline's Runs and each round's Diff) says what it said before.

use kernel::Principal;
use serde_json::{Map, Value, json};

use crate::outside::{insights, key, told};
use crate::rig::Rig;

/// How many trains and installs are kept before the rounds: tables far larger than any step may keep.
const TRAINS: usize = 2_000;
const INSTALLS: usize = 300;
/// The most a step of a round may keep, as JSON: a few rows and counts, never a table.
const MOST: usize = 16 * 1024;

/// Adds `fields` to `table` of the shop as the pipeline's rounds would have.
async fn add(rig: &Rig, table: &str, fields: Value) {
    let records = &rig.node().app.studio.records;
    let fields: Map<String, Value> = fields.as_object().cloned().unwrap();
    records.add("shop", table, fields, &Principal::system(), None).await.unwrap();
}

/// Every step of every run of the shop, each as its run, its key and how much its output comes to.
async fn kept(rig: &Rig) -> Vec<(String, String, String, usize)> {
    let listed = rig.read("/api/runs?project=shop&limit=500").await;
    let mut steps = Vec::new();
    for run in listed["runs"].as_array().unwrap() {
        let id = run["id"].as_str().unwrap();
        let read = rig.read(&format!("/api/runs/{id}")).await;
        let flow = format!("{} {}", read["instance"].as_str().unwrap_or_default(), read["flow"]);
        for step in read["steps"].as_array().into_iter().flatten() {
            let size = step["output"].to_string().len();
            steps.push((
                flow.clone(),
                id.to_string(),
                step["step"].as_str().unwrap_or_default().into(),
                size,
            ));
        }
    }
    steps
}

#[tokio::test]
async fn a_pipelines_rounds_keep_what_they_decided_and_not_the_tables_they_read() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
    rig.board("shop").await;
    insights(&rig, "shop").await;
    for nth in 0..TRAINS {
        let release = format!("{nth:08x}");
        let title = format!("Train landed Dec 1, 6:{:02} PM", nth % 60);
        add(
            &rig,
            "merge-trains",
            json!({ "release": release, "title": title, "commits": 3, "on_main": "yes" }),
        )
        .await;
    }
    for nth in 0..INSTALLS {
        let built = format!("built from {nth:08x} of release: Train {nth}");
        add(
            &rig,
            "deployments",
            json!({ "title": format!("Dec 1, 6:{:02} PM", nth % 60), "built": built, "result": "up" }),
        )
        .await;
    }
    let token = key(&rig, &["emit:train.landed", "emit:release.installed"]).await;
    // A train kept, said again; one not kept; an install of the train kept, which two pipelines hear.
    let kept_train = format!("{:08x}", 42);
    told(&rig, &token, "train.landed", json!({ "release": kept_train, "on_main": "no", "commits": 5 }), 1)
        .await;
    told(
        &rig,
        &token,
        "train.landed",
        json!({ "release": "fedcba98", "landed": "2026-12-07T09:05:00+01:00" }),
        1,
    )
    .await;
    let at = "2026-12-08T10:00:00+01:00";
    told(
        &rig,
        &token,
        "release.installed",
        json!({ "commit": format!("{kept_train}ff"), "result": "up", "at": at }),
        2,
    )
    .await;
    told(&rig, &token, "train.landed", json!({ "release": kept_train, "on_main": "yes", "commits": 6 }), 1)
        .await;

    // Each step of each round, and of each round's shaping, keeps what it decided: a few rows and counts.
    let steps = kept(&rig).await;
    assert!(steps.iter().any(|(_, _, step, _)| step == "train"), "the shaping's steps are read: {steps:?}");
    assert!(steps.iter().any(|(_, _, step, _)| step == "installs"), "{steps:?}");
    let over: Vec<&(String, String, String, usize)> = steps.iter().filter(|one| one.3 > MOST).collect();
    assert!(over.is_empty(), "steps that kept more than {MOST} bytes, each its run and size: {over:?}");

    // The rows are as they were said, found among thousands.
    let trains = crate::outside::rows(&rig, "merge-trains").await;
    assert_eq!(trains.len(), TRAINS + 1, "the one new train is added, the one kept changed");
    let train = trains.iter().find(|row| row["data"]["release"] == kept_train.as_str()).unwrap();
    assert_eq!(
        (&train["data"]["on_main"], &train["data"]["commits"], &train["data"]["installed"]),
        (&json!("yes"), &json!(6), &json!(at)),
        "{train}"
    );
    // Its Runs say what each round wrote, and its Diff what a field was and is now.
    let rounds = rig.read("/api/fills/shop/Merge%20trains/rounds").await;
    let rounds = rounds["rounds"].as_array().unwrap();
    assert_eq!(rounds.len(), 3, "{rounds:?}");
    let latest = &rounds[0]["wrote"][0];
    assert_eq!(
        (&latest["was"], &latest["values"]["release"]),
        (&json!("changed"), &json!(kept_train)),
        "{latest}"
    );
    assert_eq!(
        (&latest["before"]["on_main"], &latest["values"]["on_main"]),
        (&json!("no"), &json!("yes")),
        "{latest}"
    );
    assert_eq!(rounds[1]["wrote"][0]["was"], "added", "{:?}", rounds[1]);
    // And the round's run says the same diff it said before.
    let run = rounds[0]["run"].as_str().or_else(|| rounds[0]["id"].as_str()).unwrap();
    let read = rig.read(&format!("/api/runs/{run}")).await;
    let changed = &read["outputs"]["diff"]["changed"][0];
    assert_eq!(changed["fields"]["on_main"], json!({ "was": "no", "now": "yes" }), "{read}");
}
