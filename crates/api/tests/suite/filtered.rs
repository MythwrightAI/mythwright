//! A view's filter and sorts through the API (`windowed::window::filter`):
//! a view saved before a filter could say more shows the rows it showed; one
//! filtered by conditions shows those that meet all of them, a day said by a
//! word worked out in the reader's zone when they read; a condition a column
//! does not have is refused, saying what it could be; and rows alike in one
//! sort are sorted by the next, as the client asks (`sort=state,-points`).

use std::sync::Arc;

use kernel::ManualClock;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

const BUILDS: &str = "blueprint: builds
steps:
  builds:
    do: collection.ensure
    with:
      name: builds
      fields:
        title: { type: text, required: true }
        points: { type: number }
        built: { type: date }
        state: { type: choice, of: [queued, passed, failed] }
      views:
        all: { kind: table }
        passed: { kind: table, only: { state: [passed] } }
        recent: { kind: table, filter: [{ field: built, is: on_or_after, value: yesterday }] }
";

/// A factory whose clock stands at 2026-01-01T00:00Z until the test moves it, with a shop's builds.
async fn built() -> (Rig, ManualClock) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::with("api-filtered", |config, _| config.clock = Some(Arc::new(moved))).await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let made = rig.send("/api/apply", json!({ "source": BUILDS, "project": "shop", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    for (title, points, built, state) in [
        ("New year", json!(5), json!("2026-01-01"), "passed"),
        ("Second", json!(1), json!("2026-01-02"), "failed"),
        ("Old year", json!(8), json!("2025-12-31"), "passed"),
        ("Undated", Value::Null, Value::Null, "queued"),
    ] {
        let fields = json!({ "title": title, "points": points, "built": built, "state": state });
        rig.send("/api/collections/shop/builds/records", json!({ "fields": fields })).await;
    }
    (rig, clock)
}

/// The titles of the rows a reading answers, in its order.
async fn titles(rig: &Rig, asked: &str) -> Vec<String> {
    let answer = rig.read(&format!("/api/collections/shop/builds/rows?{asked}")).await;
    answer["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["data"]["title"].as_str().unwrap_or_default().to_string())
        .collect()
}

/// Saves a view of the builds, and what the daemon answers.
async fn saved(rig: &Rig, view: Value) -> (StatusCode, Value) {
    rig.call(Method::POST, "/api/collections/shop/builds/views", Some(&rig.token), Some(view)).await
}

#[tokio::test]
async fn a_view_saved_before_a_filter_could_say_more_shows_the_rows_it_showed() {
    let (rig, _) = built().await;
    assert_eq!(titles(&rig, "view=passed").await, ["New year", "Old year"]);
    // Saved again as it is, it says its filter as conditions and shows the same rows.
    let tables = rig.read("/api/collections?project=shop").await;
    let builds =
        tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == "builds").unwrap().clone();
    let passed =
        builds["views"].as_array().unwrap().iter().find(|one| one["name"] == "passed").unwrap().clone();
    assert_eq!(passed["only"], json!({ "state": ["passed"] }), "kept as it was declared");
    let filter = json!([{ "field": "state", "is": "any", "value": ["passed"] }]);
    let (status, answer) =
        saved(&rig, json!({ "name": "passed", "kind": "table", "only": null, "filter": filter })).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(titles(&rig, "view=passed").await, ["New year", "Old year"]);
}

#[tokio::test]
async fn a_view_shows_the_rows_that_meet_every_condition_a_day_worked_out_where_the_reader_is_when_they_read()
{
    let (rig, clock) = built().await;
    let filter = json!([
        { "field": "built", "is": "is", "value": "today" },
        { "field": "points", "is": "gt", "value": 2 },
    ]);
    let (status, answer) = saved(&rig, json!({ "name": "today", "kind": "table", "filter": filter })).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(titles(&rig, "view=today&zone=UTC").await, ["New year"]);
    // A condition given nothing to go by holds nothing back.
    let filter =
        json!([{ "field": "built", "is": "is", "value": "today" }, { "field": "title", "is": "contains" }]);
    saved(&rig, json!({ "name": "today only", "kind": "table", "filter": filter })).await;
    assert_eq!(titles(&rig, "view=today%20only&zone=UTC").await, ["New year"]);
    // Late on the first in UTC is the second in Auckland: its today is another day.
    clock.advance(std::time::Duration::from_secs(22 * 3600 + 1800));
    assert_eq!(titles(&rig, "view=today%20only&zone=UTC").await, ["New year"]);
    assert_eq!(titles(&rig, "view=today%20only&zone=Pacific/Auckland").await, ["Second"]);
    // A day later the same view shows the next day's builds, a declared one too.
    clock.advance(std::time::Duration::from_secs(3600 + 1800));
    assert_eq!(titles(&rig, "view=today%20only&zone=UTC").await, ["Second"]);
    assert_eq!(titles(&rig, "view=recent&zone=UTC").await, ["New year", "Second"]);
}

#[tokio::test]
async fn a_condition_a_column_does_not_have_is_refused_with_what_it_could_be() {
    let (rig, _) = built().await;
    let wrong = json!([{ "field": "built", "is": "contains", "value": "x" }]);
    let (status, answer) = saved(&rig, json!({ "name": "wrong", "kind": "table", "filter": wrong })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
    assert!(answer.to_string().contains("on_or_before"), "{answer}");
    let gone = json!([{ "field": "nowhere", "is": "contains", "value": "x" }]);
    let (status, answer) = saved(&rig, json!({ "name": "wrong", "kind": "table", "filter": gone })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
    let day = json!([{ "field": "built", "is": "before", "value": "someday" }]);
    let (status, answer) = saved(&rig, json!({ "name": "wrong", "kind": "table", "filter": day })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
    assert!(answer.to_string().contains("past_week"), "{answer}");
}

#[tokio::test]
async fn rows_alike_in_one_sort_are_sorted_by_the_next_each_its_own_way_and_a_view_keeps_its_sorts() {
    let (rig, _) = built().await;
    assert_eq!(titles(&rig, "sort=state,-points").await, ["Undated", "Old year", "New year", "Second"]);
    assert_eq!(titles(&rig, "sort=-state,-points").await, ["Second", "Old year", "New year", "Undated"]);
    // A reading goes on from where it got to by both.
    let first = rig.read("/api/collections/shop/builds/rows?sort=state,-points&limit=2").await;
    let after = first["after"].as_str().unwrap();
    assert_eq!(titles(&rig, &format!("sort=state,-points&after={after}")).await, ["New year", "Second"]);
    let sorts = json!([{ "field": "state" }, { "field": "points", "down": true }]);
    let (status, answer) = saved(&rig, json!({ "name": "sorted", "kind": "table", "sorts": sorts })).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let view =
        answer["views"].as_array().unwrap().iter().find(|one| one["name"] == "sorted").unwrap().clone();
    assert_eq!(view["sorts"], sorts);
}

#[tokio::test]
async fn a_view_filtered_by_conditions_joined_by_or_in_groups_shows_the_rows_that_meet_one_and_its_groups_are_checked()
 {
    let (rig, _) = built().await;
    // Where any of: failed, or more than six points.
    let any = json!([{ "any": [
        { "field": "state", "is": "any", "value": ["failed"] },
        { "field": "points", "is": "gt", "value": 6 },
    ] }]);
    let (status, answer) = saved(&rig, json!({ "name": "either", "kind": "table", "filter": any })).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let view =
        answer["views"].as_array().unwrap().iter().find(|one| one["name"] == "either").unwrap().clone();
    assert_eq!(view["filter"], any, "kept as it was sent");
    assert_eq!(titles(&rig, "view=either&sort=title").await, ["Old year", "Second"]);
    // A condition beside a group: both hold; a group all of in a group any of.
    let nested = json!([
        { "field": "title", "is": "lacks", "value": "old" },
        { "any": [
            { "field": "state", "is": "any", "value": ["queued"] },
            { "all": [{ "field": "state", "is": "any", "value": ["passed"] }, { "field": "points", "is": "ge", "value": 5 }] },
        ] },
    ]);
    let (status, answer) = saved(&rig, json!({ "name": "nested", "kind": "table", "filter": nested })).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(titles(&rig, "view=nested&sort=title").await, ["New year", "Undated"]);
    // Counted by the daemon, as a window is read.
    let counted = rig.read("/api/collections/shop/builds/rows/counted?view=nested").await;
    assert_eq!(counted["count"], json!(2), "{counted}");
    // An empty rule in a group any of is left out, and does not show every row.
    let empty = json!([{ "any": [{ "field": "state", "is": "any", "value": ["failed"] }, { "field": "title", "is": "contains" }] }]);
    saved(&rig, json!({ "name": "empty rule", "kind": "table", "filter": empty })).await;
    assert_eq!(titles(&rig, "view=empty%20rule").await, ["Second"]);
    // The reader's own change, read before it is saved, holds the same.
    let draft = json!({ "name": "all", "kind": "table", "filter": any });
    let (status, answer) = rig
        .call(Method::PUT, "/api/collections/shop/builds/views/all/draft", Some(&rig.token), Some(draft))
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(titles(&rig, "view=all&sort=title").await, ["Old year", "Second"]);

    // A condition in a group is checked as one beside it is, and groups go three deep at most.
    let wrong = json!([{ "any": [{ "all": [{ "field": "built", "is": "contains", "value": "x" }] }] }]);
    let (status, answer) = saved(&rig, json!({ "name": "wrong", "kind": "table", "filter": wrong })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
    assert!(answer.to_string().contains("on_or_before"), "{answer}");
    let deep = json!([{ "any": [{ "all": [{ "any": [{ "all": [{ "field": "points", "is": "gt", "value": 1 }] }] }] }] }]);
    let (status, answer) = saved(&rig, json!({ "name": "deep", "kind": "table", "filter": deep })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
    assert!(answer.to_string().contains("at most 3 deep"), "{answer}");
    let or = json!([{ "or": [{ "field": "points", "is": "gt", "value": 1 }] }]);
    let (status, answer) = saved(&rig, json!({ "name": "or", "kind": "table", "filter": or })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
    assert!(answer.to_string().contains("{ any: [...] }"), "{answer}");
}
