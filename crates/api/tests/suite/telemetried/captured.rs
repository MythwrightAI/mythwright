//! A project's captured exports (card 1120, O6): once it switches capture on, each request its telemetry receives is
//! kept as it came, redacted as O8 redacts it, compressed, beside the rows made of it; read by whoever may read the
//! project's records, downloaded a window at a time as OTLP's JSON a request a line, which replays into another
//! factory to the same rows; read again through the pipelines after their contract changed, writing nothing twice;
//! held to the bytes a day the project allows; trimmed on the project's night past its days; and taken with the
//! project deleted for good.

use std::path::PathBuf;

use reqwest::header::CONTENT_TYPE;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use super::kept::{clocked, night, on};
use super::{logs, metrics, round, round_after, rows, sent, shop, spans, turned_on};
use crate::Rig;
use crate::kept::key;
use crate::redacted::{
    BEARER, CARD, COOKIE, EMAIL, KEY_BODY, PLANTED, SECRET, found_in, planted, points, text,
};

const DAY: std::time::Duration = std::time::Duration::from_secs(86_400);
const HOUR: std::time::Duration = std::time::Duration::from_secs(3_600);

/// Sets shop's capture as its owner, and what it is then.
async fn capture(rig: &Rig, asked: Value) -> Value {
    let (status, said) =
        rig.call(Method::PUT, "/api/otlp/shop", Some(&rig.token), Some(json!({ "capture": asked }))).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    said["setting"]["capture"].clone()
}

/// What shop's Telemetry says of its captures.
async fn held(rig: &Rig) -> Value {
    rig.read("/api/otlp/shop").await["captured"].clone()
}

/// What downloading `query` of shop's captures is answered, as `token`.
async fn download(rig: &Rig, token: &str, query: &str) -> (StatusCode, String) {
    let answer = crate::client()
        .get(format!("{}/api/projects/shop/telemetry/captured?{query}", rig.url))
        .bearer_auth(token)
        .send()
        .await
        .unwrap();
    let status = answer.status();
    if status == StatusCode::OK {
        let kind = answer.headers().get(CONTENT_TYPE).and_then(|said| said.to_str().ok()).unwrap_or_default();
        assert!(kind.starts_with("application/x-ndjson"), "{kind}");
    }
    (status, answer.text().await.unwrap())
}

/// Each request of `signal` shop's captures hold, as its owner downloads them.
async fn lines(rig: &Rig, signal: &str) -> Vec<Value> {
    let (status, said) = download(rig, &rig.token, &format!("signal={signal}")).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    said.lines().map(|line| serde_json::from_str(line).unwrap()).collect()
}

/// Where shop's captures are kept.
fn kept_at(rig: &Rig) -> PathBuf {
    rig.dir.join("data").join("archive").join("otlp").join("shop")
}

/// Has shop's captures read again as `token`, and what that was answered.
async fn again(rig: &Rig, token: &str, asked: Value) -> (StatusCode, Value) {
    rig.call(Method::POST, "/api/projects/shop/telemetry/captured/again", Some(token), Some(asked)).await
}

#[tokio::test]
async fn what_a_project_receives_is_captured_only_once_it_switches_capture_on_and_only_so_much_a_day() {
    let (rig, token) = shop(Rig::new().await).await;
    turned_on(&rig).await;
    round(&rig, &token, "traces", &spans(&[(1, "GET /before")])).await;
    let said = rig.read("/api/otlp/shop").await;
    assert_eq!(
        said["setting"]["capture"],
        json!({ "on": false, "days": 7, "bytes_per_day": 64 * 1024 * 1024 })
    );
    assert_eq!((&said["captured"]["bytes"], &said["captured"]["from"]), (&json!(0), &Value::Null), "{said}");
    assert!(lines(&rig, "spans").await.is_empty(), "nothing is captured while it is off");
    assert!(!kept_at(&rig).exists());

    assert_eq!(capture(&rig, json!({ "on": true })).await["on"], true);
    let set = rig.event("otlp.set", |event| event.data["setting"]["capture"]["on"] == true).await;
    assert_eq!(set.data["was"]["capture"]["on"], false);
    round(&rig, &token, "traces", &spans(&[(2, "GET /after")])).await;
    round(&rig, &token, "metrics", &metrics()).await;
    round(&rig, &token, "logs", &logs()).await;
    let captured = held(&rig).await;
    assert_eq!(captured["files"], 3, "a file a signal of the day: {captured}");
    let bytes = captured["bytes"].as_u64().unwrap();
    assert!(bytes > 0 && captured["today"] == bytes, "{captured}");
    assert!(captured["from"].as_i64().is_some_and(|from| from > 0), "{captured}");
    let spans = lines(&rig, "spans").await;
    assert_eq!(spans.len(), 1, "{spans:?}");
    assert_eq!(spans[0]["resourceSpans"][0]["scopeSpans"][0]["spans"][0]["name"], "GET /after");
    assert_eq!(lines(&rig, "metrics").await.len(), 1);
    assert_eq!(
        lines(&rig, "logs").await[0]["resourceLogs"][0]["scopeLogs"][0]["logRecords"][0]["body"]["stringValue"],
        "disk full"
    );

    // Past the bytes it allows a day, a request is received as ever and not captured.
    assert_eq!(capture(&rig, json!({ "bytes_per_day": 1024 })).await["bytes_per_day"], 1024);
    let names: Vec<String> = (0..200)
        .map(|nth| format!("GET /{:x}", (nth as u64 + 3).wrapping_mul(0x9e37_79b9_7f4a_7c15)))
        .collect();
    let many: Vec<(u8, &str)> =
        names.iter().enumerate().map(|(nth, name)| (nth as u8 + 10, name.as_str())).collect();
    // Each item carries its attributes (card 1206), so two hundred are two events, each a round.
    let mut written = rig.follow_after(rig.mark(), "project.fill.items");
    assert_eq!(super::sent(&rig, &token, "traces", &super::spans(&many)).await, StatusCode::OK);
    crate::soon("both rounds of the two hundred to be written", async {
        while rows(&rig, "spans").await.len() < 2 + 200 {
            written.next().await.unwrap();
        }
    })
    .await;
    assert_eq!(held(&rig).await["bytes"], bytes, "not captured past the day's bytes");
    assert_eq!(rows(&rig, "spans").await.len(), 2 + 200, "and received as ever");
    let (status, refused) = rig
        .call(Method::PUT, "/api/otlp/shop", Some(&rig.token), Some(json!({ "capture": { "days": 31 } })))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("1 to 30"), "{refused}");
}

#[tokio::test]
async fn what_is_captured_is_redacted_and_no_planted_text_is_in_any_file_inflated_or_not() {
    let (mut rig, token) = planted().await;
    capture(&rig, json!({ "on": true })).await;
    let bodies = [
        format!("charge failed for {SECRET} twice"),
        format!("Authorization: Bearer {BEARER}"),
        format!("card {CARD} declined"),
        format!("mail to {EMAIL} bounced"),
        format!("loaded -----BEGIN PRIVATE KEY-----\n{KEY_BODY}\n-----END PRIVATE KEY----- from disk"),
    ];
    round(&rig, &token, "logs", &crate::redacted::logs(&bodies)).await;
    let attrs =
        vec![text("http.request.header.cookie", COOKIE), text("payment.card", CARD), text("customer", EMAIL)];
    round(&rig, &token, "metrics", &points(&[attrs])).await;
    let logs = lines(&rig, "logs").await;
    let said = logs[0].to_string();
    for mark in ["‹secret›", "‹bearer›", "‹card›", "‹email›", "‹private key›"] {
        assert!(said.contains(mark), "{mark} in {said}");
    }
    assert!(lines(&rig, "metrics").await[0].to_string().contains("‹header›"));
    let files = std::fs::read_dir(kept_at(&rig)).unwrap().count();
    assert_eq!(files, 2, "a file for the logs and one for the metrics");
    let dir = rig.dir.clone();
    rig.stop().await;
    let found = found_in(&dir, &PLANTED);
    assert!(found.is_empty(), "kept unredacted:\n{}", found.join("\n"));
}

#[tokio::test]
async fn a_window_downloaded_replays_into_a_fresh_factory_to_the_same_rows() {
    let (rig, token) = shop(Rig::new().await).await;
    turned_on(&rig).await;
    capture(&rig, json!({ "on": true })).await;
    round(&rig, &token, "traces", &spans(&[(1, "GET /items/1"), (2, "POST /pay")])).await;
    round(&rig, &token, "metrics", &metrics()).await;
    round(&rig, &token, "logs", &logs()).await;
    let (other, theirs) = shop(Rig::new().await).await;
    turned_on(&other).await;
    for (signal, path, table) in
        [("spans", "traces", "spans"), ("metrics", "metrics", "metrics"), ("logs", "logs", "logs")]
    {
        for line in lines(&rig, signal).await {
            round(&other, &theirs, path, &line).await;
        }
        assert_eq!(rows(&other, table).await, rows(&rig, table).await, "{table}");
    }
    assert_eq!(rows(&other, "spans").await.len(), 2);
}

#[tokio::test]
async fn read_again_after_the_contract_changed_makes_its_rows_afresh_and_writes_none_twice() {
    let (rig, token) = shop(Rig::new().await).await;
    turned_on(&rig).await;
    capture(&rig, json!({ "on": true })).await;
    round(&rig, &token, "traces", &spans(&[(1, "GET /items/1"), (2, "GET /items/2")])).await;
    assert!(rows(&rig, "spans").await.iter().all(|row| row.get("endpoint").is_none()));
    // The contract now also keeps each span's route as its endpoint.
    let (_, _, shipped) =
        shaped::telemetry::TELEMETRY.iter().find(|(_, table, _)| *table == "spans").unwrap();
    let changed = format!(
        "{}\n[[fields]]\nfrom = \"route\"\nto = \"endpoint\"\nkind = \"text\"\n",
        shaped::insights::for_project(shipped, "shop")
    );
    let (status, set) = rig
        .call(Method::PUT, "/api/fills/shop", Some(&rig.token), Some(json!({ "contract": changed })))
        .await;
    assert_eq!(status, StatusCode::OK, "{set}");
    let mark = rig.mark();
    let (status, asked) = again(&rig, &rig.token, json!({})).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{asked}");
    let read =
        rig.event("otlp.captured.read", |event| event.seq > mark && event.data["project"] == "shop").await;
    assert_eq!(
        (read.data["requests"].as_u64(), read.data["events"].as_u64()),
        (Some(1), Some(1)),
        "{:?}",
        read.data
    );
    let run = round_after(&rig, mark).await;
    assert_eq!(run["status"], "ok", "{run}");
    assert_eq!((&run["outputs"]["added"], &run["outputs"]["changed"]), (&json!(0), &json!(2)), "{run}");
    let made = rows(&rig, "spans").await;
    assert_eq!(made.len(), 2, "nothing written twice: {made:?}");
    assert!(made.iter().all(|row| row["endpoint"] == "/items/{id}"), "{made:?}");
    // A window that holds nothing reads nothing.
    let mark = rig.mark();
    again(&rig, &rig.token, json!({ "to": 1_000 })).await;
    let read = rig.event("otlp.captured.read", |event| event.seq > mark).await;
    assert_eq!(read.data["requests"], 0, "{:?}", read.data);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_projects_night_deletes_its_captures_past_their_days() {
    let (rig, clock) = clocked("api-captured-night").await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    crate::runskept::listening(&rig, &clock, "shop", "03:00 UTC").await;
    let token = on(&rig).await;
    capture(&rig, json!({ "on": true, "days": 1 })).await;
    round(&rig, &token, "traces", &spans(&[(1, "GET /items/1")])).await;
    assert_eq!(held(&rig).await["files"], 1);
    let first = night(&rig, &clock, 3 * HOUR).await;
    assert_eq!(first["rows"]["captured"]["files"], 0, "a day old at most: {first}");
    let later = night(&rig, &clock, 2 * DAY).await;
    assert_eq!(later["rows"]["captured"]["files"], 1, "{later}");
    let trimmed = rig.event("otlp.captured.trimmed", |event| event.data["project"] == "shop").await;
    assert_eq!((&trimmed.data["files"], &trimmed.data["days"]), (&json!(1), &json!(1)), "{:?}", trimmed.data);
    let captured = held(&rig).await;
    assert_eq!((&captured["files"], &captured["bytes"]), (&json!(0), &json!(0)), "{captured}");
    assert_eq!(rows(&rig, "spans").await.len(), 1, "its rows go by their own keep");
}

#[tokio::test]
async fn a_projects_captures_go_with_it_once_it_is_deleted_for_good() {
    let (rig, token) = shop(Rig::new().await).await;
    turned_on(&rig).await;
    capture(&rig, json!({ "on": true })).await;
    round(&rig, &token, "traces", &spans(&[(1, "GET /items/1")])).await;
    assert!(kept_at(&rig).is_dir());
    let (status, forgot) = rig.call(Method::DELETE, "/api/projects/shop", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{forgot}");
    if let Some(id) = forgot["trash"].as_str() {
        assert!(kept_at(&rig).is_dir(), "kept while it is in the Trash, to be given back whole");
        let (status, gone) =
            rig.call(Method::DELETE, &format!("/api/trash/{id}"), Some(&rig.token), None).await;
        assert_eq!(status, StatusCode::OK, "{gone}");
    }
    assert!(!kept_at(&rig).exists());
}

#[tokio::test]
async fn only_whoever_may_read_the_projects_records_downloads_its_captures_and_only_who_may_write_them_reads_again()
 {
    let (rig, token) = shop(Rig::new().await).await;
    turned_on(&rig).await;
    capture(&rig, json!({ "on": true })).await;
    round(&rig, &token, "traces", &spans(&[(1, "GET /items/1")])).await;
    let projects = key(&rig, &rig.token, &["projects:read"]).await;
    let (status, said) = download(&rig, &projects, "signal=spans").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{said}");
    assert!(said.contains("records:read"), "{said}");
    let (status, said) = download(&rig, &token, "signal=spans").await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "the application's key says its signals and reads nothing: {said}"
    );
    let reader = key(&rig, &rig.token, &["records:read"]).await;
    let (status, said) = download(&rig, &reader, "signal=spans").await;
    assert_eq!((status, said.lines().count()), (StatusCode::OK, 1), "{said}");
    let (status, said) = again(&rig, &reader, json!({})).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{said}");
    assert!(said.to_string().contains("records:write"), "{said}");
    let (status, said) = download(&rig, &rig.token, "signal=traces").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    let (status, said) = download(&rig, &rig.token, "signal=spans&from=9&to=3").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    let answer = crate::client()
        .get(format!("{}/api/projects/depot/telemetry/captured?signal=spans", rig.url))
        .bearer_auth(&rig.token)
        .send()
        .await
        .unwrap();
    assert_eq!(answer.status(), StatusCode::NOT_FOUND);
    // Captured exports are never said: no event carries what one holds.
    let said = rig.said(journal::EventQuery { limit: 10_000, ..Default::default() }).await;
    assert!(
        said.iter()
            .all(|event| !event.topic.starts_with("otlp.captured") || event.data.get("request").is_none())
    );
    assert_eq!(sent(&rig, &token, "traces", &spans(&[(3, "GET /items/3")])).await, StatusCode::OK);
}
