//! A pipeline that keeps a table to the rows of its last days (card 887, `std/retain`): set through the door as any
//! contract is, run on its timer, each round sending the rows past its days to the Trash a window at a time, credited
//! to the factory for the pipeline and seen on the Pipelines page as any round is (`−N removed`); given back from the
//! Trash; let go for good where it says so; a table people write aged by when each row was made; paused and refused.

use std::sync::Arc;
use std::time::Duration;

use kernel::{Event, ManualClock};
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::filled::{key, said, set};

const HOUR: Duration = Duration::from_secs(3_600);
const DAY: Duration = Duration::from_secs(86_400);

/// Builds, each its name and the day it ran, filled by a pipeline from what is said.
const BUILDS: &str = r#"
name = "Builds"
fills = "builds"

[source]
kind = "event"
topic = "build.ran"

[sync]
when = "each"

[[fields]]
from = "name"
to = "name"
kind = "text"

[[fields]]
from = "date"
to = "date"
kind = "date"
"#;

/// The builds' last thirty days by the day each ran, kept each hour.
const SAMPLES: &str = r#"
name = "Samples"

[retain]
table = "builds"
days = 30
field = "date"
when = "every 1h"
"#;

const NOTES: &str = r#"
blueprint: notes
steps:
  notes:
    do: collection.ensure
    with:
      name: notes
      fields: { title: { type: text, required: true } }
"#;

/// A factory of its own on a clock the test moves, from the start of 2026, with a project and its owner signed in.
async fn shop(label: &str) -> (Rig, ManualClock) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::owned(Rig::with(label, move |config, _| config.clock = Some(Arc::new(moved))).await).await;
    rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
    (rig, clock)
}

/// Sets a contract, which must be taken.
async fn taken(rig: &Rig, contract: &str) {
    let (status, said) = set(rig, contract).await;
    assert_eq!(status, StatusCode::OK, "{said}");
}

/// Once the timer begun after `mark` waits: when it wakes.
async fn timer(rig: &Rig, mark: u64) -> i64 {
    let waits = rig
        .event("step.waiting", move |event: &Event| {
            event.seq > mark && event.source.step.as_deref() == Some("waited")
        })
        .await;
    waits.data["until"].as_i64().unwrap()
}

/// The clock moved by `by`, and the round of the retention pipeline it began, once it ended: its run.
async fn round(rig: &Rig, clock: &ManualClock, by: Duration) -> Value {
    let mark = rig.mark();
    clock.advance(by);
    let ended = rig
        .event("run.finished", move |event: &Event| event.seq > mark && event.data["flow"] == "on.waited")
        .await;
    rig.read(&format!("/api/runs/{}", ended.source.run.as_deref().unwrap())).await
}

/// The values of `field` of the rows of `table`, in the order they were made.
async fn rows(rig: &Rig, table: &str, field: &str) -> Vec<String> {
    let read = rig.read(&format!("/api/collections/shop/{table}/records")).await;
    let all = read["records"].as_array().cloned().unwrap_or_default();
    all.iter().map(|row| row["data"][field].as_str().unwrap_or_default().to_string()).collect()
}

/// What is in the Trash of `table`.
async fn trashed(rig: &Rig, table: &str) -> Vec<Value> {
    let listed = rig.read("/api/trash").await;
    let all = listed["trash"].as_array().cloned().unwrap_or_default();
    all.into_iter().filter(|entry| entry["table"] == table).collect()
}

/// The pipeline called `name`, as the Pipelines page reads it.
async fn pipeline(rig: &Rig, name: &str) -> Value {
    let listed = rig.read("/api/fills?project=shop").await;
    let all = listed["pipelines"].as_array().cloned().unwrap_or_default();
    all.into_iter().find(|one| one["name"] == name).unwrap_or_else(|| panic!("no {name}: {listed}"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_table_kept_to_its_last_days_sends_the_rows_past_them_to_the_trash_each_round_credited_to_the_pipeline()
 {
    let (rig, clock) = shop("api-retained-days").await;
    taken(&rig, BUILDS).await;
    let token = key(&rig, "build.ran").await;
    // On the first of January: one build two months ago, one twelve days ago, and one that says no day.
    for (name, date) in
        [("old", json!("2025-11-01")), ("recent", json!("2025-12-20T10:00:00Z")), ("undated", Value::Null)]
    {
        let run = said(&rig, &token, "build.ran", "build.sh", json!({ "name": name, "date": date })).await;
        assert_eq!(run["status"], "ok", "{run}");
    }
    let mark = rig.mark();
    taken(&rig, SAMPLES).await;
    let wakes = timer(&rig, mark).await;
    assert_eq!(wakes, kernel::Clock::now_ms(&clock) + 3_600_000, "an hour on, as its contract says");

    // Its process is a pipeline's, called by the pipeline's name.
    let listed = rig.read("/api/processes?project=shop&behaviour=std/retain").await;
    let all = listed["instances"].as_array().cloned().unwrap_or_default();
    let process =
        all.into_iter().find(|one| one["key"] == "retain-shop-fills-2").unwrap_or_else(|| panic!("{listed}"));
    assert_eq!(process["process_name"], "Samples", "{listed}");
    assert!(process["labels"].to_string().contains("pipeline"), "{process}");

    // An hour on, a round: the build before the second of December goes, the rest stay.
    let run = round(&rig, &clock, HOUR).await;
    assert_eq!(run["status"], "ok", "{run}");
    let came = &run["outputs"];
    assert_eq!((came["removed"].as_u64(), came["windows"].as_u64()), (Some(1), Some(1)), "{came}");
    assert_eq!((came["added"].as_u64(), came["changed"].as_u64()), (Some(0), Some(0)), "{came}");
    assert_eq!(came["before"], "2025-12-02", "{came}");
    assert_eq!(rows(&rig, "builds", "name").await, ["recent", "undated"]);
    let entries = trashed(&rig, "builds").await;
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0]["called"], "1 row of Builds past its keep", "{entries:?}");
    assert_eq!(entries[0]["by"], "system:Samples", "the factory's own doing for the pipeline: {entries:?}");
    assert_eq!(came["diff"]["removed"][0]["trash"], entries[0]["id"], "{came}");
    let window =
        rig.event("project.fill.retained", |event: &Event| event.data["pipeline"] == "Samples").await;
    assert_eq!((window.data["rows"].as_u64(), window.data["credit"].as_str()), (Some(1), Some("Samples")));

    // Seen as any pipeline's round is: its rows removed under Writes, its next round an hour on.
    let one = pipeline(&rig, "Samples").await;
    assert_eq!(one["origin"], "retain", "{one}");
    assert_eq!(one["steps"]["writes"]["removed"], 1, "{one}");
    assert_eq!(one["steps"]["reads"]["today"], 1, "{one}");
    assert_eq!(one["rounds"][0]["removed"], 1, "{one}");
    assert_eq!(one["contract"]["retain"]["days"], 30, "{one}");
    assert!(one["next"].as_i64().is_some_and(|next| next > kernel::Clock::now_ms(&clock)), "{one}");

    // The next round finds nothing past its days, and says so by removing none.
    let again = round(&rig, &clock, HOUR).await;
    assert_eq!(again["outputs"]["removed"], 0, "{again}");
    // Given back from the Trash, the row is there again.
    rig.send(&format!("/api/trash/{}/restore", entries[0]["id"].as_str().unwrap()), json!({})).await;
    assert_eq!(rows(&rig, "builds", "name").await.len(), 3);

    // Changed to keep a year, the next round keeps them all; paused, it keeps nothing until it is on.
    taken(&rig, &SAMPLES.replace("days = 30", "days = 365")).await;
    let kept = round(&rig, &clock, HOUR).await;
    assert_eq!(kept["outputs"]["removed"], 0, "{kept}");
    let (status, paused) = rig
        .call(Method::PUT, "/api/fills/shop/Samples/on", Some(&rig.token), Some(json!({ "on": false })))
        .await;
    assert_eq!(status, StatusCode::OK, "{paused}");
    let live = rig.read("/api/processes?project=shop&behaviour=std/retain").await;
    let instances = live["instances"].as_array().unwrap();
    let running = instances
        .iter()
        .filter(|one| one["blueprint"] == "std/retain@1" && one["status"] == "active")
        .count();
    assert_eq!(running, 0, "nothing keeps it while it is paused: {live}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_table_people_write_is_aged_by_when_each_row_was_made_and_its_rows_let_go_for_good_where_it_says() {
    let (rig, clock) = shop("api-retained-forever").await;
    let applied = rig.send("/api/apply", json!({ "source": NOTES, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    for title in ["Milk", "Bread"] {
        rig.send("/api/collections/shop/notes/records", json!({ "fields": { "title": title } })).await;
    }
    clock.advance(2 * DAY);
    rig.send("/api/collections/shop/notes/records", json!({ "fields": { "title": "Tea" } })).await;
    let contract = "name = \"Recent notes\"\n\n[retain]\ntable = \"notes\"\ndays = 1\nwhen = \"every 1h\"\ndeletes = \"forever\"\n";
    let mark = rig.mark();
    taken(&rig, contract).await;
    timer(&rig, mark).await;
    let run = round(&rig, &clock, HOUR).await;
    assert_eq!(run["outputs"]["removed"], 2, "{run}");
    assert_eq!(rows(&rig, "notes", "title").await, ["Tea"], "the row made within the day stays");
    assert!(trashed(&rig, "notes").await.is_empty(), "let go for good: nothing in the Trash");
    assert_eq!(run["outputs"]["diff"]["removed"][0]["trash"], Value::Null, "{run}");
}

#[tokio::test]
async fn a_retention_is_refused_over_what_the_factory_reads_a_field_its_table_lacks_and_a_pipeline_of_another_kind()
 {
    let (rig, _) = shop("api-retained-refused").await;
    taken(&rig, BUILDS).await;
    let refused = |contract: String, why: &'static str| {
        let rig = &rig;
        async move {
            let (status, said) = set(rig, &contract).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
            let message = said["error"]["message"].as_str().unwrap_or_default().to_string();
            assert!(message.contains(why), "{why}: {message}");
        }
    };
    refused(
        SAMPLES.replace("field = \"date\"", "field = \"day\""),
        "`builds` has no field `day` to age its rows by",
    )
    .await;
    refused(
        SAMPLES.replace("field = \"date\"", "field = \"name\"").replace("\"builds\"", "\"fills\""),
        "holds what the factory itself reads",
    )
    .await;
    refused(
        SAMPLES.replace("name = \"Samples\"", "name = \"Builds\""),
        "Builds fills a table, and this contract keeps a table to its last days",
    )
    .await;
    refused(SAMPLES.replace("every 1h", "watch"), "`[retain] when` is `watch`").await;
    // A table not made yet is kept from when it is.
    taken(
        &rig,
        &SAMPLES.replace("\"builds\"", "\"later\"").replace("name = \"Samples\"", "name = \"Later\""),
    )
    .await;
}
