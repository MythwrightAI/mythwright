//! A pipeline that fills a table, paused, keeps its place among the events (card 1637): turned on again, it writes
//! what was said while it was paused, in the order it was said and once each, and goes on from there. So across a
//! restart of the daemon while it is paused. One taken away is gone: set again, it fills what is said from then.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::filled::{BUILDS, key, said, set, shop};

/// Pauses the pipeline `Builds`, or turns it on.
async fn switched(rig: &Rig, on: bool) {
    let path = "/api/fills/shop/Builds/on";
    let (status, answer) = rig.call(Method::PUT, path, Some(&rig.token), Some(json!({ "on": on }))).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

/// Says `build.ran` with `data` and does not wait for any round of it.
async fn emitted(rig: &Rig, token: &str, data: Value) {
    let (status, answer) = rig.call(Method::POST, "/api/emit/build.ran", Some(token), Some(data)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

/// Waits for the round of the event said after `mark` whose `name` is `name` to end: rounds take events in the order
/// they were said, so those said before it have ended too.
pub(crate) async fn ended(rig: &Rig, mark: u64, name: &str) {
    let mut follow = rig.follow_after(mark, "run.finished");
    let waited = tokio::time::timeout(crate::PATIENCE, async {
        loop {
            let finished = follow.next().await.unwrap();
            if finished.data["flow"] != "on.heard" {
                continue;
            }
            let run =
                rig.read(&format!("/api/runs/{}", finished.source.run.as_deref().unwrap_or_default())).await;
            if run["event"]["data"]["name"] == name {
                return;
            }
        }
    })
    .await;
    if waited.is_err() {
        panic!("no round of `{name}` ended; lately:\n{}", rig.lately().await);
    }
}

/// The rows of `builds`, each its name and its seconds, in the order they were added.
async fn rows(rig: &Rig) -> Vec<(String, i64)> {
    let read = rig.read("/api/collections/shop/builds/records").await;
    let mut rows: Vec<(String, String, i64)> = read["records"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            let id = row["id"].as_str().unwrap().to_string();
            let name = row["data"]["name"].as_str().unwrap_or_default().to_string();
            (id, name, row["data"]["seconds"].as_i64().unwrap_or(-1))
        })
        .collect();
    // Ids grow as rows are added (`shop-builds-1`, …).
    rows.sort_by_key(|(id, _, _)| id.rsplit('-').next().and_then(|n| n.parse::<u64>().ok()));
    rows.into_iter().map(|(_, name, secs)| (name, secs)).collect()
}

/// Each round of the pipeline's that has ended since `mark`, as the name of what its event said.
async fn rounds_since(rig: &Rig, mark: u64) -> Vec<String> {
    let query = journal::EventQuery { after: mark, topics: "run.finished".into(), ..Default::default() };
    let mut named = Vec::new();
    for ended in rig.said(query).await {
        if ended.data["flow"] != "on.heard" {
            continue;
        }
        let run = rig.read(&format!("/api/runs/{}", ended.source.run.as_deref().unwrap_or_default())).await;
        named.push(run["event"]["data"]["name"].as_str().unwrap_or_default().to_string());
    }
    named
}

#[tokio::test]
async fn a_pipeline_paused_and_turned_on_again_writes_what_was_said_meanwhile_in_order_once_each() {
    let rig = shop().await;
    set(&rig, BUILDS).await;
    let token = key(&rig, "build.ran").await;
    said(&rig, &token, "build.ran", "x", json!({ "name": "before", "secs": 1 })).await;
    switched(&rig, false).await;
    // Said while it is paused: `cli` twice, which its key makes one row, the later said last.
    emitted(&rig, &token, json!({ "name": "cli", "secs": 10 })).await;
    emitted(&rig, &token, json!({ "name": "web", "secs": 20 })).await;
    emitted(&rig, &token, json!({ "name": "cli", "secs": 11 })).await;
    assert_eq!(rows(&rig).await, [("before".to_string(), 1)], "nothing is filled while it is paused");
    let mark = rig.mark();
    switched(&rig, true).await;
    // What is said once it is on is filled after what it missed, so its round ending is the last.
    emitted(&rig, &token, json!({ "name": "after", "secs": 3 })).await;
    ended(&rig, mark, "after").await;
    let filled = rows(&rig).await;
    let expected = [("before", 1), ("cli", 11), ("web", 20), ("after", 3)];
    assert_eq!(
        filled,
        expected.map(|(name, secs)| (name.to_string(), secs)),
        "rounds: {:?}",
        rounds_since(&rig, mark).await
    );
    assert_eq!(
        rounds_since(&rig, mark).await,
        ["cli", "web", "cli", "after"],
        "a round each, in the order said"
    );
}

#[tokio::test]
async fn a_pipeline_paused_across_a_restart_writes_what_was_said_meanwhile_once_it_is_on() {
    let mut rig = shop().await;
    set(&rig, BUILDS).await;
    let token = key(&rig, "build.ran").await;
    switched(&rig, false).await;
    emitted(&rig, &token, json!({ "name": "cli", "secs": 10 })).await;
    rig.restart().await;
    emitted(&rig, &token, json!({ "name": "web", "secs": 20 })).await;
    assert_eq!(rows(&rig).await, Vec::<(String, i64)>::new(), "nothing is filled while it is paused");
    rig.restart().await;
    let mark = rig.mark();
    switched(&rig, true).await;
    emitted(&rig, &token, json!({ "name": "after", "secs": 3 })).await;
    ended(&rig, mark, "after").await;
    let expected = [("cli", 10), ("web", 20), ("after", 3)];
    assert_eq!(rows(&rig).await, expected.map(|(name, secs)| (name.to_string(), secs)));
    assert_eq!(rounds_since(&rig, mark).await, ["cli", "web", "after"]);
}

#[tokio::test]
async fn a_pipeline_taken_away_while_paused_and_set_again_fills_only_what_is_said_from_then() {
    let rig = shop().await;
    set(&rig, BUILDS).await;
    let token = key(&rig, "build.ran").await;
    switched(&rig, false).await;
    emitted(&rig, &token, json!({ "name": "paused", "secs": 1 })).await;
    let (status, gone) = rig.call(Method::DELETE, "/api/fills/shop/Builds", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    emitted(&rig, &token, json!({ "name": "gone", "secs": 2 })).await;
    // Set again it is another pipeline, begun where it is set: what was said before is no part of it.
    set(&rig, BUILDS).await;
    said(&rig, &token, "build.ran", "x", json!({ "name": "again", "secs": 3 })).await;
    assert_eq!(rows(&rig).await, [("again".to_string(), 3)]);
}

#[tokio::test]
async fn a_field_may_record_who_said_the_event_as_the_daemon_recorded_it_whatever_the_event_carries() {
    let rig = shop().await;
    let said_by = "\n[[fields]]\nevent = \"actor\"\nto = \"said_by\"\nkind = \"text\"\n";
    let (status, made) = set(&rig, &format!("{BUILDS}{said_by}")).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let token = key(&rig, "build.ran").await;
    // What it carries says another sayer, under every name a field could read: none of it is taken.
    let forged =
        json!({ "name": "cli", "secs": 1, "actor": "person:somebody", "said_by": "person:somebody" });
    let round = said(&rig, &token, "build.ran", "x", forged).await;
    let recorded = round["event"]["source"]["actor"].as_str().unwrap().to_string();
    assert!(!recorded.is_empty() && recorded != "person:somebody", "{round}");
    let read = rig.read("/api/collections/shop/builds/records").await;
    assert_eq!(read["records"][0]["data"]["said_by"], json!(recorded), "{read}");
    // Said by the owner in place of the key, the same row says so.
    let mark = rig.mark();
    let path = "/api/emit/build.ran?from=x";
    let (status, _) =
        rig.call(Method::POST, path, Some(&rig.token), Some(json!({ "name": "cli", "secs": 2 }))).await;
    assert_eq!(status, StatusCode::OK);
    let ended = rig.event("run.finished", |event| event.seq > mark && event.data["flow"] == "on.heard").await;
    let run = rig.read(&format!("/api/runs/{}", ended.source.run.as_deref().unwrap())).await;
    let owner = run["event"]["source"]["actor"].as_str().unwrap().to_string();
    assert_ne!(owner, recorded, "{run}");
    let read = rig.read("/api/collections/shop/builds/records").await;
    assert_eq!(read["records"][0]["data"]["said_by"], json!(owner), "{read}");
    // Only what the daemon records may be read so, and only of a round of one event.
    let (status, refused) = set(&rig, &format!("{BUILDS}{}", said_by.replace("actor", "device"))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("none of what the daemon records of one: actor"), "{refused}");
    let both = said_by.replace("event = \"actor\"", "event = \"actor\"\nfrom = \"actor\"");
    let (status, refused) = set(&rig, &format!("{BUILDS}{both}")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("says `from` and `event`"), "{refused}");
}
