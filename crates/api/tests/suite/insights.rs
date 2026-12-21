//! A project's ready-made insights (card 949): its Builds, Test runs and Deploys switched on in one press, each a
//! pipeline set from the factory's contract and a table with its charts, filled from what `measure` says of the
//! project (`build.ran.shop`), paused when switched off with its rows kept.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::filled::{said, shop};

/// Switches the shop's insights on or off, as Ada.
pub(crate) async fn switch(rig: &Rig, on: bool, insights: &[&str]) -> Value {
    let mut active = rig.follow_after(rig.mark(), "instance.active");
    let body = json!({ "on": on, "insights": insights });
    let (status, answer) =
        rig.call(Method::PUT, "/api/projects/shop/insights", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    if on {
        crate::soon("every insight's pipeline to listen", async {
            while !listening(rig, if insights.is_empty() { 3 } else { insights.len() }).await {
                active.next().await.unwrap();
            }
        })
        .await;
    }
    answer
}

/// Whether so many of the shop's pipelines that fill are active, and none is starting.
async fn listening(rig: &Rig, many: usize) -> bool {
    let read = rig.read("/api/processes?project=shop&all=true").await;
    let fills: Vec<&Value> = read["instances"]
        .as_array()
        .map(|all| {
            all.iter().filter(|one| one["key"].as_str().is_some_and(|key| key.starts_with("fill-"))).collect()
        })
        .unwrap_or_default();
    fills.iter().filter(|one| one["status"] == "active").count() >= many
        && !fills.iter().any(|one| one["status"] == "starting")
}

async fn rows(rig: &Rig, table: &str) -> Vec<Value> {
    let read = rig.read(&format!("/api/collections/shop/{table}/records")).await;
    read["records"].as_array().unwrap().iter().map(|row| row["data"].clone()).collect()
}

fn names(rows: &[Value]) -> Vec<Value> {
    rows.iter().map(|row| row["name"].clone()).collect()
}

#[tokio::test]
async fn switched_on_each_insight_is_a_table_filled_from_what_measure_says_and_switched_off_its_rows_stay() {
    let rig = shop().await;
    let before = rig.read("/api/projects/shop/insights").await;
    assert!(
        before["insights"].as_array().unwrap().iter().all(|one| one["on"] == false && one["set"] == false),
        "{before}"
    );
    let on = switch(&rig, true, &[]).await;
    let tables: Vec<&str> = on["insights"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["on"] == true)
        .filter_map(|one| one["table"].as_str())
        .collect();
    assert_eq!(tables, ["builds", "test-runs", "deploys"], "{on}");
    assert_eq!(on["insights"][0]["topic"], "build.ran.shop");

    // A build, as `measure` says it, is a row of Builds; a test run, with its counts, one of Test runs.
    let build = json!({ "name": "client", "kind": "build", "project": "shop", "seconds": 12.5, "result": "passed",
                        "code": 0, "date": "2026-12-05", "commit": "1e23456", "branch": "main" });
    said(&rig, &rig.token, "build.ran.shop", "measure", build.clone()).await;
    let built = rows(&rig, "builds").await;
    assert_eq!(names(&built), [json!("client")]);
    assert_eq!(
        (built[0]["result"].as_str(), built[0]["seconds"].as_f64(), built[0]["branch"].as_str()),
        (Some("passed"), Some(12.5), Some("main")),
        "{built:?}"
    );
    let run = json!({ "name": "suite", "kind": "test", "project": "shop", "seconds": 40, "result": "failed", "code": 101,
                      "date": "2026-12-05", "passed": 4, "failed": 1 });
    said(&rig, &rig.token, "test.ran.shop", "measure", run).await;
    let tested = rows(&rig, "test-runs").await;
    assert_eq!(
        (tested[0]["passed"].as_f64(), tested[0]["failed"].as_f64()),
        (Some(4.0), Some(1.0)),
        "{tested:?}"
    );

    // Each table is offered its charts: its time over days, and how its runs went.
    let table = rig.read("/api/collections/shop/builds/views").await;
    let views: Vec<&str> =
        table["views"].as_array().unwrap().iter().filter_map(|view| view["name"].as_str()).collect();
    assert!(views.contains(&"Time over days") && views.contains(&"Passed and failed"), "{views:?}");

    // Switched off, nothing is filled and the rows stay; switched on again, it fills what was said meanwhile, and
    // goes on (card 1637).
    let off = switch(&rig, false, &["builds"]).await;
    assert_eq!(off["insights"][0]["on"], false);
    assert_eq!(off["insights"][1]["on"], true, "only what was named is switched off: {off}");
    let (status, _) = rig
        .call(Method::POST, "/api/emit/build.ran.shop", Some(&rig.token), Some(json!({ "name": "unheard" })))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(names(&rows(&rig, "builds").await), [json!("client")]);
    let mark = rig.mark();
    switch(&rig, true, &["builds"]).await;
    let again = json!({ "name": "again", "result": "passed", "date": "2026-12-06" });
    let (status, _) = rig.call(Method::POST, "/api/emit/build.ran.shop", Some(&rig.token), Some(again)).await;
    assert_eq!(status, StatusCode::OK);
    crate::filledpaused::ended(&rig, mark, "again").await;
    assert_eq!(names(&rows(&rig, "builds").await), [json!("client"), json!("unheard"), json!("again")]);
    switch(&rig, false, &[]).await;
    assert_eq!(rows(&rig, "builds").await.len(), 3, "switched off, the rows stay");
}

#[tokio::test]
async fn an_insight_no_project_has_is_refused_in_a_sentence() {
    let rig = shop().await;
    let body = json!({ "on": true, "insights": ["builds", "coverage"] });
    let (status, answer) =
        rig.call(Method::PUT, "/api/projects/shop/insights", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(answer["error"]["message"], "`coverage` is no insight: there are builds, tests and deploys");
}
