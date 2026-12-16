//! What a project's telemetry receives is redacted before anything is kept (card 1122, O8): the project's own
//! secrets and known patterns (bearer tokens, `Authorization` and `Cookie` headers, private key blocks, card numbers,
//! emails) masked wherever they appear in a value; the attribute keys a project names kept and the rest dropped; the
//! keys it groups by hashed with a key of the project's; each round's counts said by rule, never what. And the
//! planted values are nowhere on disk once the node has stopped: not in a journal, a run, a row or the search index.

use std::path::Path;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::key;
use crate::telemetried::{round, rows, sent, shop, turned_on};

pub(crate) const SECRET: &str = "sk_live_PLANTED_51Hx9Q";
pub(crate) const BEARER: &str = "eyJhbGciOiJIUzI1NiJ9.plantedPayload.plantedSig";
pub(crate) const CARD: &str = "4111 1111 1111 1111";
pub(crate) const CARD_PLAIN: &str = "4111111111111111";
pub(crate) const EMAIL: &str = "ada.planted@example.com";
pub(crate) const COOKIE: &str = "session=plantedCookie77";
pub(crate) const KEY_BODY: &str = "MIIEplantedKEYbody";

/// Every text planted, as the scan of the disk looks for it.
pub(crate) const PLANTED: [&str; 7] =
    ["PLANTED_51Hx9Q", "plantedPayload", CARD, CARD_PLAIN, "ada.planted@", "plantedCookie77", KEY_BODY];

fn resource() -> Value {
    json!({ "attributes": [
        { "key": "service.name", "value": { "stringValue": "shop" } },
        { "key": "service.instance.id", "value": { "stringValue": "web-1" } },
    ] })
}

pub(crate) fn text(key: &str, value: &str) -> Value {
    json!({ "key": key, "value": { "stringValue": value } })
}

/// Log records at ERROR, one for each body.
pub(crate) fn logs(bodies: &[String]) -> Value {
    let records: Vec<Value> = bodies
        .iter()
        .map(|body| json!({ "timeUnixNano": "1700000000000000000", "severityNumber": 17, "body": { "stringValue": body } }))
        .collect();
    json!({ "resourceLogs": [{ "resource": resource(), "scopeLogs": [{ "scope": { "name": "app" }, "logRecords": records }] }] })
}

/// Gauge points, each with its attributes, a minute apart.
pub(crate) fn points(each: &[Vec<Value>]) -> Value {
    let points: Vec<Value> = each
        .iter()
        .enumerate()
        .map(|(nth, attrs)| {
            let time = 1_700_000_000_000_000_000u64 + nth as u64 * 60_000_000_000;
            json!({ "timeUnixNano": time.to_string(), "asInt": "3", "attributes": attrs })
        })
        .collect();
    let metric = json!({ "name": "checkout.tries", "unit": "1", "gauge": { "dataPoints": points } });
    json!({ "resourceMetrics": [{ "resource": resource(), "scopeMetrics": [{ "scope": { "name": "q" }, "metrics": [metric] }] }] })
}

/// A rig with `shop`, its telemetry's pipelines set, a key for its signals, and the secret `stripe` of its environment
/// `prod` kept.
pub(crate) async fn planted() -> (Rig, String) {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let (rig, token) = shop(rig).await;
    rig.send("/api/projects/shop/environments", json!({ "name": "prod" })).await;
    let (status, set) = rig
        .call(
            Method::PUT,
            "/api/projects/shop/environments/prod/secrets/stripe",
            Some(&rig.token),
            Some(json!({ "value": SECRET })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{set}");
    turned_on(&rig).await;
    (rig, token)
}

/// The first event said on `topic`.
async fn first(rig: &Rig, topic: &str) -> Value {
    let query = journal::EventQuery { topics: topic.into(), limit: 10, ..Default::default() };
    rig.said(query).await.into_iter().next().map(|event| event.data).unwrap_or(Value::Null)
}

/// Every file under `dir` holding one of `planted`, with which, a gzip file read inflated too (a project's captured
/// exports, O6): but the program, which the node keeps a copy of for its agents (`bin/`), and which holds this suite's
/// texts.
pub(crate) fn found_in(dir: &Path, planted: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    let mut left = vec![dir.to_path_buf()];
    while let Some(at) = left.pop() {
        for entry in std::fs::read_dir(&at).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                if !path.ends_with("bin") {
                    left.push(path);
                }
                continue;
            }
            let mut bytes = std::fs::read(&path).unwrap_or_default();
            if path.extension().is_some_and(|ending| ending == "gz") {
                let mut inflated = Vec::new();
                let _ = std::io::Read::read_to_end(
                    &mut flate2::read::MultiGzDecoder::new(&bytes[..]),
                    &mut inflated,
                );
                bytes.extend(inflated);
            }
            for one in planted {
                if bytes.windows(one.len()).any(|window| window == one.as_bytes()) {
                    found.push(format!("{} holds {one}", path.display()));
                }
            }
        }
    }
    found
}

#[tokio::test]
async fn a_projects_secrets_and_known_patterns_are_masked_before_anything_is_kept_and_are_nowhere_on_disk() {
    let (mut rig, token) = planted().await;
    let bodies = [
        format!("charge failed for {SECRET} twice"),
        format!("Authorization: Bearer {BEARER}"),
        format!("card {CARD} declined"),
        format!("mail to {EMAIL} bounced"),
        format!("loaded -----BEGIN PRIVATE KEY-----\n{KEY_BODY}\n-----END PRIVATE KEY----- from disk"),
        "order 1700000000000 shipped".to_string(),
    ];
    round(&rig, &token, "logs", &logs(&bodies)).await;
    let mut kept: Vec<String> =
        rows(&rig, "logs").await.iter().filter_map(|row| row["body"].as_str().map(str::to_string)).collect();
    kept.sort();
    let mut masked = vec![
        "charge failed for ‹secret› twice",
        "Authorization: ‹bearer›",
        "card ‹card› declined",
        "mail to ‹email› bounced",
        "loaded ‹private key› from disk",
        "order 1700000000000 shipped",
    ];
    masked.sort();
    assert_eq!(kept, masked);

    let span = json!({
        "traceId": "01".repeat(16), "spanId": "01".repeat(8), "name": "POST /pay", "kind": 2,
        "startTimeUnixNano": "1700000000000000000", "endTimeUnixNano": "1700000000250000000",
        "attributes": [
            text("http.route", &format!("/pay/{SECRET}")),
            { "key": "http.request.header.authorization", "value": { "arrayValue": { "values": [{ "stringValue": format!("Bearer {BEARER}") }] } } },
        ],
        "status": { "code": 2, "message": format!("{EMAIL} refused") },
    });
    let traces = json!({ "resourceSpans": [{ "resource": resource(), "scopeSpans": [{ "scope": { "name": "web" }, "spans": [span] }] }] });
    round(&rig, &token, "traces", &traces).await;
    let spans = rows(&rig, "spans").await;
    assert_eq!(
        (&spans[0]["route"], &spans[0]["error"]),
        (&json!("/pay/‹secret›"), &json!("‹email› refused"))
    );

    let attrs = vec![
        text("http.request.header.cookie", COOKIE),
        text("payment.card", CARD_PLAIN),
        text("customer", EMAIL),
        // A secret and an address in names, not in values (card 1542).
        text(&format!("tries.{SECRET}"), "2"),
        text(EMAIL, "3"),
    ];
    round(&rig, &token, "metrics", &points(&[attrs])).await;
    let point = &rows(&rig, "metrics").await[0];
    let attrs: Value = serde_json::from_str(point["attrs"].as_str().unwrap()).unwrap();
    assert_eq!(
        attrs,
        json!({
            "customer": "‹email›", "http.request.header.cookie": "‹header›", "payment.card": "‹card›",
            "tries.‹secret›": "2", "‹email›": "3",
        })
    );

    // Each round says how many values each rule masked, and never what.
    let said = first(&rig, "otel.logs.shop").await;
    assert_eq!(
        said["redacted"],
        json!({
            "masked": { "secrets": 1, "bearer": 1, "headers": 0, "private_keys": 1, "cards": 1, "emails": 1 },
            "dropped": 0, "hashed": 0,
        }),
        "{said}"
    );
    let said = first(&rig, "otel.spans.shop").await;
    assert_eq!(said["redacted"]["masked"]["headers"], 1, "{said}");
    // And the last round of each signal is read with the project's setting.
    let setting = rig.read("/api/otlp/shop").await;
    assert_eq!(setting["redacted"]["metrics"]["counts"]["masked"]["cards"], 1, "{setting}");
    assert_eq!(setting["redacted"]["logs"]["counts"]["masked"]["secrets"], 1, "{setting}");
    assert!(setting["redacted"]["logs"]["at"].as_i64().is_some_and(|at| at > 0), "{setting}");
    let keys = setting["redacted"]["metrics"]["keys"].to_string();
    assert!(
        keys.contains("tries.‹secret›") && !keys.contains("PLANTED"),
        "the names a table is offered: {keys}"
    );

    // Not one of them is anywhere the factory keeps anything, once its databases are put away.
    let dir = rig.dir.clone();
    rig.stop().await;
    let found = found_in(&dir, &PLANTED);
    assert!(found.is_empty(), "kept unredacted:\n{}", found.join("\n"));
}

#[tokio::test]
async fn a_project_turns_a_pattern_off_keeps_only_the_keys_it_names_and_hashes_those_it_groups_by() {
    let (mut rig, token) = planted().await;
    let asked = json!({ "redaction": { "patterns": { "emails": false }, "allowed": ["user.id", "region"], "hashed": ["user.id"] } });
    let (status, answer) = rig.call(Method::PUT, "/api/otlp/shop", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let rules = json!({
        "patterns": { "bearer": true, "headers": true, "private_keys": true, "cards": true, "emails": false },
        "allowed": ["user.id", "region"],
        "hashed": ["user.id"],
    });
    assert_eq!(answer["setting"]["redaction"], rules, "{answer}");
    let event = rig.event("otlp.set", |event| event.data["project"] == "shop").await;
    assert_eq!(event.data["setting"]["redaction"], rules);
    assert_eq!(rig.read("/api/otlp/shop").await["setting"]["redaction"], rules);

    let attrs = |region: &str| {
        vec![
            text("user.id", "u-planted-123"),
            text("region", region),
            text("note", "drop-me-planted"),
            text("customer", "grace@example.com"),
        ]
    };
    let run = round(&rig, &token, "metrics", &points(&[attrs("eu"), attrs("us")])).await;
    assert_eq!(run["status"], "ok");
    let kept: Vec<Value> = rows(&rig, "metrics")
        .await
        .iter()
        .map(|row| serde_json::from_str(row["attrs"].as_str().unwrap()).unwrap())
        .collect();
    let hashed = kept[0]["user.id"].as_str().unwrap().to_string();
    assert!(hashed.starts_with("hash:") && hashed.len() == "hash:".len() + 16, "{hashed}");
    let mut regions: Vec<&str> = kept.iter().filter_map(|attrs| attrs["region"].as_str()).collect();
    regions.sort();
    assert_eq!(regions, ["eu", "us"]);
    for attrs in &kept {
        assert_eq!(attrs.as_object().unwrap().len(), 2, "only the keys named: {attrs}");
        assert_eq!(attrs["user.id"], hashed.as_str(), "the same value, the same hash: {attrs}");
    }
    let said = first(&rig, "otel.metrics.shop").await;
    assert_eq!((&said["redacted"]["dropped"], &said["redacted"]["hashed"]), (&json!(4), &json!(2)), "{said}");

    // An email is kept where the project turned emails off; a secret never is.
    round(&rig, &token, "logs", &logs(&[format!("mail to grace@example.com with {SECRET}")])).await;
    assert_eq!(rows(&rig, "logs").await[0]["body"], "mail to grace@example.com with ‹secret›");

    // Another project's key hashes the same value to another text.
    rig.send("/api/projects", json!({ "name": "Depot", "bare": true, "set_up": false })).await;
    let depot = key(&rig, &rig.token, &["emit:otel.metrics.depot"]).await;
    let asked = json!({ "redaction": { "allowed": ["user.id", "region"], "hashed": ["user.id"] } });
    let (status, answer) = rig.call(Method::PUT, "/api/otlp/depot", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let answer = crate::client()
        .post(format!("{}/api/otlp/depot/v1/metrics", rig.url))
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .bearer_auth(&depot)
        .body(serde_json::to_vec(&points(&[attrs("eu")])).unwrap())
        .send()
        .await
        .unwrap();
    assert_eq!(answer.status(), StatusCode::OK);
    let said = first(&rig, "otel.metrics.depot").await;
    let theirs: Value = serde_json::from_str(said["items"][0]["attrs"].as_str().unwrap()).unwrap();
    assert!(
        theirs["user.id"].as_str().is_some_and(|other| other.starts_with("hash:") && other != hashed),
        "{theirs}"
    );

    let dir = rig.dir.clone();
    rig.stop().await;
    let found = found_in(&dir, &["u-planted-123", "drop-me-planted", "PLANTED_51Hx9Q"]);
    assert!(found.is_empty(), "kept unredacted:\n{}", found.join("\n"));
}

#[tokio::test]
async fn a_redaction_setting_that_cannot_be_is_refused_in_a_sentence() {
    let (rig, _) = shop(Rig::new().await).await;
    let cases = [
        (json!({ "patterns": { "phones": true } }), "phones"),
        (json!({ "patterns": { "emails": "no" } }), "emails"),
        (json!({ "allowed": [""] }), "empty"),
        (json!({ "allowed": "user.id" }), "allowed"),
        (json!({ "hashed": [7] }), "hashed"),
        (json!({ "masked": true }), "masked"),
    ];
    for (redaction, words) in cases {
        let asked = json!({ "redaction": redaction });
        let (status, answer) = rig.call(Method::PUT, "/api/otlp/shop", Some(&rig.token), Some(asked)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{redaction}: {answer}");
        assert!(
            answer["error"]["message"].as_str().is_some_and(|said| said.contains(words)),
            "{redaction}: {answer}"
        );
    }
    // Nothing of a refused one was kept: every pattern is on, every key kept, none hashed.
    let setting = rig.read("/api/otlp/shop").await;
    assert_eq!(
        setting["setting"]["redaction"],
        json!({
            "patterns": { "bearer": true, "headers": true, "private_keys": true, "cards": true, "emails": true },
            "allowed": null, "hashed": [],
        })
    );
}

#[tokio::test]
async fn telemetry_said_through_emit_has_the_projects_secrets_and_patterns_masked_as_well() {
    let (rig, token) = planted().await;
    let items = json!([{ "id": "one", "body": format!("token {SECRET} for {EMAIL}") }]);
    let (status, answer) = rig
        .call(
            Method::POST,
            "/api/emit/otel.logs.shop",
            Some(&token),
            Some(json!({ "project": "shop", "items": items, "part": 1, "of": 1 })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let said = first(&rig, "otel.logs.shop").await;
    assert_eq!(said["items"][0]["body"], "token ‹secret› for ‹email›", "{said}");
    assert_eq!(sent(&rig, &token, "logs", &logs(&["fine".to_string()])).await, StatusCode::OK);
}
