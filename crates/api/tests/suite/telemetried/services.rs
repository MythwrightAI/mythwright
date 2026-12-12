//! Keys of a project's own for its services (card 1121, O7; `docs/design/otel.md` §6.7): beside the one telemetry key,
//! a key that may send the project's telemetry as one `service.name` and nothing else, shown once, listed in the
//! project's Telemetry with who made it, when and when it was last used, and withdrawn alone. What it sends as another
//! service is refused whole, in a sentence; the project's own key goes on sending as any; withdrawing that key leaves
//! the service keys; switching telemetry off withdraws them all.

use reqwest::header::CONTENT_TYPE;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use super::{round_after, rows};
use crate::Rig;
use crate::kept::key;

const KEYS: &str = "/api/projects/shop/telemetry/keys";

/// Shop, its telemetry switched on by its owner, and the project's key it answered once.
async fn on(rig: &Rig) -> String {
    rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
    let asked = Some(json!({ "on": true }));
    let (status, said) = rig.call(Method::PUT, "/api/projects/shop/telemetry", Some(&rig.token), asked).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    said["token"].as_str().unwrap_or_else(|| panic!("no key answered: {said}")).to_string()
}

/// A key for shop's `service`, made by `token`: how it went and what it answered.
async fn made(rig: &Rig, token: &str, service: &str) -> (StatusCode, Value) {
    rig.call(Method::POST, KEYS, Some(token), Some(json!({ "service": service }))).await
}

/// A key for shop's `service` made by its owner, its token.
async fn service_key(rig: &Rig, service: &str) -> String {
    let (status, said) = made(rig, &rig.token, service).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    said["token"].as_str().unwrap_or_else(|| panic!("no key answered: {said}")).to_string()
}

/// One span for each of `services`, each of its own resource, with ids made of `nth`.
fn spans_of(services: &[&str], nth: u8) -> Value {
    let resources: Vec<Value> = services
        .iter()
        .enumerate()
        .map(|(at, service)| {
            let id = nth.wrapping_add(at as u8);
            let resource =
                json!({ "attributes": [{ "key": "service.name", "value": { "stringValue": service } }] });
            let span = json!({
                "traceId": format!("{id:02x}").repeat(16), "spanId": format!("{id:02x}").repeat(8),
                "name": format!("GET /{service}"), "kind": 2,
                "startTimeUnixNano": "1700000000000000000", "endTimeUnixNano": "1700000000250000000",
            });
            json!({ "resource": resource, "scopeSpans": [{ "scope": { "name": "web" }, "spans": [span] }] })
        })
        .collect();
    json!({ "resourceSpans": resources })
}

/// Sends `body` as shop's spans with `token`: how it went and what was answered.
async fn sent(rig: &Rig, token: &str, body: &Value) -> (StatusCode, String) {
    let answer = crate::client()
        .post(format!("{}/api/otlp/shop/v1/traces", rig.url))
        .header(CONTENT_TYPE, "application/json")
        .bearer_auth(token)
        .body(serde_json::to_vec(body).unwrap())
        .send()
        .await
        .unwrap();
    (answer.status(), answer.text().await.unwrap())
}

/// Sends `body` with `token`, taken, and waits for the round it began.
async fn kept(rig: &Rig, token: &str, body: &Value) {
    let mark = rig.mark();
    let (status, said) = sent(rig, token, body).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    assert_eq!(round_after(rig, mark).await["status"], "ok");
}

/// Shop's service keys as its Telemetry lists them.
async fn listed(rig: &Rig) -> Vec<Value> {
    let said = rig.read("/api/projects/shop/telemetry").await;
    said["services"].as_array().cloned().unwrap_or_else(|| panic!("no services listed: {said}"))
}

/// The services shop's spans are of, each once, in order.
async fn services_kept(rig: &Rig) -> Vec<String> {
    let mut all: Vec<String> = rows(rig, "spans")
        .await
        .iter()
        .filter_map(|row| row["service"].as_str().map(str::to_string))
        .collect();
    all.sort();
    all.dedup();
    all
}

#[tokio::test]
async fn a_service_key_sends_as_its_service_and_what_it_sends_as_another_is_refused_in_a_sentence() {
    let rig = Rig::new().await;
    let project_key = on(&rig).await;
    let (status, answered) = made(&rig, &rig.token, "checkout").await;
    assert_eq!(status, StatusCode::OK, "{answered}");
    let checkout = answered["token"].as_str().unwrap().to_string();
    assert_eq!(answered["name"], "otel-shop/checkout", "{answered}");
    let scopes =
        ["emit:otel.spans.shop/checkout", "emit:otel.metrics.shop/checkout", "emit:otel.logs.shop/checkout"];
    assert_eq!(answered["scopes"], json!(scopes), "{answered}");
    // Listed, and never shown again.
    let list = listed(&rig).await;
    assert_eq!(list.len(), 1, "{list:?}");
    let one = &list[0];
    assert_eq!(
        (&one["service"], &one["name"], &one["used"]),
        (&json!("checkout"), &json!("otel-shop/checkout"), &Value::Null)
    );
    assert!(one["made"].as_i64().is_some() && one["by"].as_str().is_some(), "{one}");
    assert!(!rig.read("/api/projects/shop/telemetry").await.to_string().contains(&checkout));
    // As its own service, kept, and said as last used.
    kept(&rig, &checkout, &spans_of(&["checkout"], 1)).await;
    assert_eq!(services_kept(&rig).await, ["checkout"]);
    assert!(listed(&rig).await[0]["used"].as_i64().is_some(), "last used is said once it sent");
    // As another, refused whole, in the shape the per-minute limit's refusal is said in.
    let (status, said) = sent(&rig, &checkout, &spans_of(&["payments"], 2)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{said}");
    assert!(
        said.contains(
            "shop's spans may be sent as `checkout` with this key, and this request sends as `payments`"
        ),
        "{said}"
    );
    assert!(said.contains("help otlp"), "{said}");
    // A request of its own service and another is refused whole: nothing of either is written.
    let (status, said) = sent(&rig, &checkout, &spans_of(&["checkout", "payments"], 3)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{said}");
    // A span whose resource names no service is no service's.
    let (status, said) = sent(&rig, &checkout, &json!({ "resourceSpans": [{ "resource": {}, "scopeSpans": [{
        "spans": [{ "traceId": "04".repeat(16), "spanId": "04".repeat(8), "name": "GET /", "kind": 2,
                    "startTimeUnixNano": "1700000000000000000", "endTimeUnixNano": "1700000000250000000" }] }] }] })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{said}");
    assert!(said.contains("names no service"), "{said}");
    // Nor may it say the project's topic another way.
    let (status, said) =
        rig.call(Method::POST, "/api/emit/otel.spans.shop", Some(&checkout), Some(json!({}))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{said}");
    // The project's own key sends as any service, as before.
    kept(&rig, &project_key, &spans_of(&["checkout", "payments"], 5)).await;
    assert_eq!(services_kept(&rig).await, ["checkout", "payments"]);
}

#[tokio::test]
async fn a_service_key_withdrawn_alone_is_refused_and_the_projects_key_and_other_service_keys_go_on() {
    let rig = Rig::new().await;
    let project_key = on(&rig).await;
    let checkout = service_key(&rig, "checkout").await;
    let payments = service_key(&rig, "payments").await;
    // One a service: a second is refused, saying how to have a new one.
    let (status, said) = made(&rig, &rig.token, "checkout").await;
    assert_eq!(status, StatusCode::CONFLICT, "{said}");
    assert!(said.to_string().contains("key roll"), "{said}");
    let (status, said) = rig.call(Method::DELETE, &format!("{KEYS}/checkout"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    assert_eq!(sent(&rig, &checkout, &spans_of(&["checkout"], 1)).await.0, StatusCode::UNAUTHORIZED);
    let services: Vec<Value> = listed(&rig).await.iter().map(|one| one["service"].clone()).collect();
    assert_eq!(services, [json!("payments")]);
    kept(&rig, &payments, &spans_of(&["payments"], 2)).await;
    kept(&rig, &project_key, &spans_of(&["checkout"], 3)).await;
    // One there is not.
    let (status, said) = rig.call(Method::DELETE, &format!("{KEYS}/checkout"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{said}");
    // The project's key withdrawn as any key is leaves the service keys sending.
    let all = rig.read("/api/credentials").await;
    let id = all["credentials"]
        .as_array()
        .and_then(|keys| keys.iter().find(|one| one["name"] == "otel-shop" && one["revoked"].is_null()))
        .and_then(|one| one["id"].as_str())
        .unwrap_or_else(|| panic!("no project key in {all}"))
        .to_string();
    let (status, said) =
        rig.call(Method::DELETE, &format!("/api/credentials/{id}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    assert_eq!(sent(&rig, &project_key, &spans_of(&["checkout"], 4)).await.0, StatusCode::UNAUTHORIZED);
    kept(&rig, &payments, &spans_of(&["payments"], 5)).await;
}

#[tokio::test]
async fn switching_telemetry_off_withdraws_every_service_key_and_none_is_made_while_it_is_off() {
    let rig = Rig::new().await;
    let project_key = on(&rig).await;
    let checkout = service_key(&rig, "checkout").await;
    let payments = service_key(&rig, "payments").await;
    let asked = Some(json!({ "on": false }));
    let (status, said) = rig.call(Method::PUT, "/api/projects/shop/telemetry", Some(&rig.token), asked).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    for token in [&project_key, &checkout, &payments] {
        assert_eq!(sent(&rig, token, &spans_of(&["payments"], 1)).await.0, StatusCode::UNAUTHORIZED);
    }
    assert_eq!(listed(&rig).await, Vec::<Value>::new());
    let (status, said) = made(&rig, &rig.token, "checkout").await;
    assert_eq!(status, StatusCode::CONFLICT, "{said}");
    assert!(said.to_string().contains("telemetry is off"), "{said}");
}

#[tokio::test]
async fn only_a_person_who_holds_the_projects_signals_makes_a_service_key_named_as_a_service_is() {
    let rig = Rig::new().await;
    on(&rig).await;
    // An agent makes no key.
    let asked = json!({ "name": "helper", "project": "shop", "scopes": ["blueprints", "records", "emit"] });
    let (status, invited) = rig.call(Method::POST, "/api/agent/invite", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{invited}");
    let invitation = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(invitation)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    let (status, said) = made(&rig, joined["token"].as_str().unwrap(), "checkout").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{said}");
    assert!(said.to_string().contains("only a signed-in person can make a key"), "{said}");
    // A key holds no more than whoever makes it: one that says the spans alone makes none that says all three.
    let spans_only = key(&rig, &rig.token, &["projects:read", "emit:otel.spans.shop"]).await;
    let (status, said) = made(&rig, &spans_only, "checkout").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{said}");
    assert!(said.to_string().contains("emit:otel.metrics.shop"), "{said}");
    // One that says all three of the project's signals may make the narrower one.
    let signals =
        key(&rig, &rig.token, &["emit:otel.spans.shop", "emit:otel.metrics.shop", "emit:otel.logs.shop"])
            .await;
    let (status, said) = made(&rig, &signals, "checkout").await;
    assert_eq!(status, StatusCode::OK, "{said}");
    // A service is named as a scope can say it.
    for wrong in ["", "check out", "unknown_service:java", &"a".repeat(101)] {
        let (status, said) = made(&rig, &rig.token, wrong).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{wrong:?}: {said}");
    }
    assert_eq!(listed(&rig).await.len(), 1);
}
