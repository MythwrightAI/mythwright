//! OpenTelemetry kept as rows (card 951, O3): where a project's telemetry is turned on (for now, its three pipelines
//! set from the contracts that ship, `shaped::telemetry`; O4 adds the switch), what the OTLP routes say of it becomes
//! rows of its Spans, Metrics and Logs, each event's items written together by `std/fill` 4 (`fill.items`). The same
//! ids sent again change their rows; items past the most one event carries are refused and counted; a round taken up
//! after a stop writes nothing twice; and a project whose telemetry is off is given no table and no pipeline.

use reqwest::header::CONTENT_TYPE;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::key;

mod captured;
mod grouped;
mod kept;
mod services;
pub(crate) mod tabled;

const JSON: &str = "application/json";

/// A rig with the project `shop`, and a key that says each of its signals and nothing else.
pub(crate) async fn shop(rig: Rig) -> (Rig, String) {
    rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
    let scopes = ["emit:otel.spans.shop", "emit:otel.metrics.shop", "emit:otel.logs.shop"];
    let token = key(&rig, &rig.token, &scopes).await;
    (rig, token)
}

/// Turns the project's telemetry on as O4's switch will: its three pipelines set from the contracts that ship.
pub(crate) async fn turned_on(rig: &Rig) {
    for (_, table, text) in shaped::telemetry::TELEMETRY {
        let contract = shaped::insights::for_project(text, "shop");
        let (status, made) = rig
            .call(Method::PUT, "/api/fills/shop", Some(&rig.token), Some(json!({ "contract": contract })))
            .await;
        assert_eq!(status, StatusCode::OK, "{table}: {made}");
    }
}

/// Sends a request of `signal` (`traces`, `metrics`, `logs`) in JSON with `token`.
pub(crate) async fn sent(rig: &Rig, token: &str, signal: &str, body: &Value) -> StatusCode {
    let answer = crate::client()
        .post(format!("{}/api/otlp/shop/v1/{signal}", rig.url))
        .header(CONTENT_TYPE, JSON)
        .bearer_auth(token)
        .body(serde_json::to_vec(body).unwrap())
        .send()
        .await
        .unwrap();
    answer.status()
}

/// The run of the next round of `std/fill` that ends after `mark`, once it has.
pub(crate) async fn round_after(rig: &Rig, mark: u64) -> Value {
    let ended = rig
        .event("run.finished", |event| {
            event.seq > mark
                && event.data["flow"] == "on.heard"
                && kernel::worded::bare(event.data["blueprint"].as_str().unwrap_or_default()) == "std/fill"
        })
        .await;
    rig.read(&format!("/api/runs/{}", ended.source.run.as_deref().unwrap())).await
}

/// Sends `body` as `signal` and gives back the round it began.
pub(crate) async fn round(rig: &Rig, token: &str, signal: &str, body: &Value) -> Value {
    let mark = rig.mark();
    assert_eq!(sent(rig, token, signal, body).await, StatusCode::OK);
    let run = round_after(rig, mark).await;
    assert_eq!(run["status"], "ok", "{run}");
    run
}

pub(crate) async fn rows(rig: &Rig, table: &str) -> Vec<Value> {
    let read = rig.read(&format!("/api/collections/shop/{table}/records")).await;
    let mut rows: Vec<Value> = read["records"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|row| row["data"].clone())
        .collect();
    rows.sort_by_key(|row| row["id"].as_str().unwrap_or_default().to_string());
    rows
}

fn resource() -> Value {
    json!({ "attributes": [
        { "key": "service.name", "value": { "stringValue": "shop" } },
        { "key": "service.instance.id", "value": { "stringValue": "web-1" } },
    ] })
}

/// A server's span, its ids made of `nth`, called `name`.
pub(crate) fn spans(all: &[(u8, &str)]) -> Value {
    let hex = |byte: u8, count: usize| format!("{byte:02x}").repeat(count);
    let spans: Vec<Value> = all
        .iter()
        .map(|(nth, name)| {
            json!({
                "traceId": hex(*nth, 16), "spanId": hex(*nth, 8), "name": name, "kind": 2,
                "startTimeUnixNano": "1700000000000000000", "endTimeUnixNano": "1700000000250000000",
                "attributes": [{ "key": "http.route", "value": { "stringValue": "/items/{id}" } }],
            })
        })
        .collect();
    json!({ "resourceSpans": [{ "resource": resource(), "scopeSpans": [{ "scope": { "name": "web" }, "spans": spans }] }] })
}

pub(crate) fn metrics() -> Value {
    let point = json!({ "timeUnixNano": "1700000000000000000", "asInt": "3" });
    let metric = json!({ "name": "queue.depth", "unit": "1", "gauge": { "dataPoints": [point] } });
    json!({ "resourceMetrics": [{ "resource": resource(), "scopeMetrics": [{ "scope": { "name": "q" }, "metrics": [metric] }] }] })
}

pub(crate) fn logs() -> Value {
    let record = json!({ "timeUnixNano": "1700000000000000000", "severityNumber": 17, "body": { "stringValue": "disk full" } });
    json!({ "resourceLogs": [{ "resource": resource(), "scopeLogs": [{ "scope": { "name": "app" }, "logRecords": [record] }] }] })
}

#[tokio::test]
async fn a_span_a_metric_point_and_a_log_record_posted_become_rows_of_their_tables() {
    let (rig, token) = shop(Rig::new().await).await;
    turned_on(&rig).await;

    let run = round(&rig, &token, "traces", &spans(&[(1, "GET /items/1")])).await;
    assert_eq!((&run["outputs"]["added"], &run["outputs"]["changed"]), (&json!(1), &json!(0)), "{run}");
    let spans = rows(&rig, "spans").await;
    assert_eq!(spans.len(), 1, "{spans:?}");
    let span = &spans[0];
    assert_eq!(
        (&span["name"], &span["service"], &span["instance"], &span["kind"], &span["route"], &span["ms"]),
        (
            &json!("GET /items/1"),
            &json!("shop"),
            &json!("web-1"),
            &json!("server"),
            &json!("/items/{id}"),
            &json!(250)
        )
    );
    // When it began is a date with its time, which a chart runs along and a table sorts (card 1183).
    assert_eq!(
        (&span["trace"], &span["start"]),
        (&json!("01".repeat(16)), &json!("2023-11-14T22:13:20.000Z"))
    );
    assert!(span["id"].as_str().is_some_and(|id| !id.is_empty()), "{span}");

    round(&rig, &token, "metrics", &metrics()).await;
    let points = rows(&rig, "metrics").await;
    assert_eq!(points.len(), 1, "{points:?}");
    assert_eq!(
        (&points[0]["name"], &points[0]["kind"], &points[0]["value"], &points[0]["unit"]),
        (&json!("queue.depth"), &json!("gauge"), &json!(3), &json!("1"))
    );
    assert!(
        points[0]["time"].as_str().is_some_and(|time| time.ends_with('Z') && time.contains('T')),
        "{points:?}"
    );

    round(&rig, &token, "logs", &logs()).await;
    let logged = rows(&rig, "logs").await;
    assert_eq!(logged.len(), 1, "{logged:?}");
    assert_eq!((&logged[0]["body"], &logged[0]["severity"]), (&json!("disk full"), &json!("ERROR")));
    assert!(
        logged[0]["time"].as_str().is_some_and(|time| time.ends_with('Z') && time.contains('T')),
        "{logged:?}"
    );

    // One step wrote each event's rows, and the round keeps no diff of them (`history = false`).
    let steps: Vec<&str> =
        run["steps"].as_array().unwrap().iter().filter_map(|step| step["step"].as_str()).collect();
    assert_eq!(steps, ["contract", "items"], "{run}");
    assert!(run["outputs"].get("diff").is_none(), "{run}");
}

#[tokio::test]
async fn a_second_post_of_the_same_ids_changes_their_rows_and_adds_none() {
    let (rig, token) = shop(Rig::new().await).await;
    turned_on(&rig).await;
    round(&rig, &token, "traces", &spans(&[(1, "GET /items/1"), (2, "GET /items/2")])).await;
    let run = round(
        &rig,
        &token,
        "traces",
        &spans(&[(1, "GET /items/one"), (2, "GET /items/2"), (3, "GET /cart")]),
    )
    .await;
    let outputs = &run["outputs"];
    assert_eq!((&outputs["added"], &outputs["changed"]), (&json!(1), &json!(1)), "{run}");
    let mut names: Vec<String> =
        rows(&rig, "spans").await.iter().filter_map(|row| row["name"].as_str().map(str::to_string)).collect();
    names.sort();
    assert_eq!(names, ["GET /cart", "GET /items/2", "GET /items/one"]);
    // The same again changes nothing, and writes nothing.
    let before = rig.count_of("project.fill.items").await;
    let run = round(&rig, &token, "traces", &spans(&[(1, "GET /items/one")])).await;
    assert_eq!((&run["outputs"]["added"], &run["outputs"]["changed"]), (&json!(0), &json!(0)), "{run}");
    assert_eq!(
        rig.count_of("project.fill.items").await,
        before,
        "a round that changes nothing writes nothing"
    );
}

#[tokio::test]
async fn items_past_the_most_one_event_carries_are_refused_and_counted_however_the_event_came() {
    let (rig, token) = shop(Rig::new().await).await;
    turned_on(&rig).await;
    let most = typed::contract::MOST_ITEMS;
    let items: Vec<Value> = (0..most + 3)
        .map(|nth| json!({ "id": format!("item-{nth:05}"), "name": format!("span {nth}") }))
        .collect();
    // Said through `/api/emit`, which holds it to no count of items: the pipeline holds it where it writes.
    let mark = rig.mark();
    let (status, answer) = rig
        .call(
            Method::POST,
            "/api/emit/otel.spans.shop?from=exporter",
            Some(&token),
            Some(json!({ "project": "shop", "items": items, "part": 1, "of": 1 })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let run = round_after(&rig, mark).await;
    assert_eq!(run["status"], "ok", "{run}");
    let outputs = &run["outputs"];
    assert_eq!(
        (&outputs["added"], &outputs["over"], &outputs["items"]),
        (&json!(most), &json!(3), &json!(most + 3)),
        "{outputs}"
    );
    let kept = rig.read("/api/collections/shop/spans/records?limit=5000").await;
    assert_eq!(kept["records"].as_array().map(Vec::len), Some(most), "the first {most}, and none past them");
    // Written as one: one write said what it laid.
    assert_eq!(rig.count_of("project.fill.items").await, 1);
}

#[tokio::test]
async fn a_round_taken_up_after_a_stop_writes_nothing_twice() {
    let (mut rig, token) = shop(Rig::new().await).await;
    turned_on(&rig).await;
    round(&rig, &token, "traces", &spans(&[(1, "GET /items/1")])).await;
    // The daemon stops as the next round's step that writes begins, and is started again.
    let answer = rig.send("/api/system/stop", json!({ "at": "items", "of": "std/fill" })).await;
    assert_eq!(answer["stopping"], false, "{answer}");
    let stopped = {
        let app = rig.node().app.clone();
        tokio::spawn(async move { app.stop.notified().await })
    };
    tokio::task::yield_now().await;
    let mark = rig.mark();
    assert_eq!(
        sent(&rig, &token, "traces", &spans(&[(1, "GET /items/one"), (2, "GET /items/2")])).await,
        StatusCode::OK
    );
    crate::soon("the daemon to be told to stop", async { stopped.await.unwrap() }).await;
    rig.restart().await;
    // Its step that writes is taken up where it was cut off.
    let items = |event: &kernel::Event| event.source.step.as_deref() == Some("items");
    rig.event("step.started", |event| items(event) && event.data["resumed"] == true).await;
    let run = round_after(&rig, mark).await;
    assert_eq!(run["status"], "ok", "{run}");
    assert_eq!((&run["outputs"]["added"], &run["outputs"]["changed"]), (&json!(1), &json!(1)), "{run}");
    let spans = rows(&rig, "spans").await;
    let names: Vec<&str> = spans.iter().filter_map(|row| row["name"].as_str()).collect();
    assert_eq!(names.len(), 2, "{spans:?}");
    assert!(names.contains(&"GET /items/one") && names.contains(&"GET /items/2"), "{names:?}");
    assert_eq!(rig.count_of("project.fill.items").await, 2, "each round wrote once");
}

#[tokio::test]
async fn nothing_is_made_for_a_project_whose_telemetry_is_off() {
    let (rig, token) = shop(Rig::new().await).await;
    let mark = rig.mark();
    assert_eq!(sent(&rig, &token, "traces", &spans(&[(1, "GET /items/1")])).await, StatusCode::OK);
    // Received and said as its event, and nothing more.
    rig.event("otel.spans.shop", |event| event.seq > mark).await;
    assert_eq!(rig.read("/api/fills?project=shop").await["pipelines"], json!([]));
    for table in ["spans", "metrics", "logs"] {
        let (status, _) = rig
            .call(Method::GET, &format!("/api/collections/shop/{table}/records"), Some(&rig.token), None)
            .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{table}");
    }
    let listed = rig.read("/api/processes?project=shop&limit=1000").await;
    let fills = listed["instances"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| kernel::worded::bare(one["blueprint"].as_str().unwrap_or_default()) == "std/fill");
    assert_eq!(fills.count(), 0, "{listed}");
}
