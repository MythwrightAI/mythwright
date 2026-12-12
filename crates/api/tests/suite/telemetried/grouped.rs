//! A table filled from telemetry keeps the items its conditions joined by "and" or by "or" pick (card 1227): a group
//! `{ any = [...] }` in its contract's `[source] where`, as written by hand and as its gear sends it whole.

use reqwest::StatusCode;
use serde_json::{Value, json};

use super::tabled::{span, spans_table, timed, traces};
use super::{rows, sent, shop};
use crate::Rig;
use crate::filled::set;

fn names(rows: Vec<Value>) -> Vec<String> {
    let mut said: Vec<String> = rows.iter().map(|row| row["name"].as_str().unwrap().to_string()).collect();
    said.sort();
    said
}

#[tokio::test]
async fn a_table_whose_where_says_any_of_keeps_the_items_that_meet_one_and_its_gear_sends_a_group_whole() {
    let (rig, token) = shop(Rig::new().await).await;
    let slow_or_failed =
        r#"{ any = [{ field = "ms", at_least = 200 }, { field = "status", is = "error" }] }"#;
    let (status, made) = set(&rig, &spans_table("Slow or failed", slow_or_failed)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    // Its line in the project's Telemetry says the group whole.
    let listed = rig.read("/api/projects/shop/telemetry").await;
    let line =
        listed["tables"].as_array().unwrap().iter().find(|one| one["pipeline"] == "Slow or failed").unwrap();
    assert_eq!(line["keeps"], json!(["any of (ms at least 200; status is error)"]), "{listed}");

    let mut failed = span(3, "quick failed", "/pay", true, &[]);
    failed["endTimeUnixNano"] = json!("1700000000005000000");
    let mark = rig.mark();
    let body = traces("worker", vec![timed(1, "slow ok", 300), timed(2, "quick ok", 5), failed]);
    assert_eq!(sent(&rig, &token, "traces", &body).await, StatusCode::OK);
    rig.event("project.fill.items", |event| event.seq > mark && event.data["table"] == "slow-or-failed")
        .await;
    assert_eq!(names(rows(&rig, "slow-or-failed").await), ["quick failed", "slow ok"]);

    // Its gear reads the contract as JSON and sends it back whole: a condition beside the group, both to hold.
    let shown = rig.read("/api/fills/shop/Slow%20or%20failed").await;
    let mut contract = shown["contract"].clone();
    assert_eq!(
        contract["source"]["where"],
        json!([{ "any": [{ "field": "ms", "at_least": 200 }, { "field": "status", "is": "error" }] }]),
        "{shown}"
    );
    contract["source"]["where"] = json!([
        { "field": "name", "starts": "slow" },
        { "any": [{ "field": "ms", "at_least": 200 }, { "all": [{ "field": "status", "is": "error" }] }] }
    ]);
    let (status, made) = rig
        .call(
            reqwest::Method::PUT,
            "/api/fills/shop",
            Some(&rig.token),
            Some(json!({ "contract": contract })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let mark = rig.mark();
    let body = traces("worker", vec![timed(4, "slow again", 400), timed(5, "other slow", 400)]);
    assert_eq!(sent(&rig, &token, "traces", &body).await, StatusCode::OK);
    rig.event("project.fill.items", |event| event.seq > mark && event.data["table"] == "slow-or-failed")
        .await;
    assert_eq!(names(rows(&rig, "slow-or-failed").await), ["quick failed", "slow again", "slow ok"]);

    // A group of no conditions is refused, naming where it stands.
    let (status, said) =
        set(&rig, &spans_table("Nothing", r#"{ field = "ms", at_least = 1 }, { any = [] }"#)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(
        said.to_string().contains("condition 2 of `[source] where` is a group of no conditions"),
        "{said}"
    );
}
