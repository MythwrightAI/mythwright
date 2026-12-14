//! A saved request's checks, a collection of them run as a pipeline's
//! step, and a request to an address outside the factory (`requests`):
//! each check kept with the answer it was run on, a collection measured
//! and said, and nothing sent off the factory but by somebody, or
//! something, holding `http:send`.
//!
//! What is outside is a stand-in listening on this machine's loopback, on
//! a port of the test's own: nothing here is sent anywhere else, and the
//! `offline` gate counts what would be.

use std::sync::{Arc, Mutex};

use axum::Router;
use axum::http::HeaderMap;
use axum::routing::{get, post};
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::held::{key, said};

const BASE: &str = "/api/projects/shop/requests";

/// A service outside the factory, on loopback: what it was asked, a line
/// each (`GET /health`, with what said who it was from), and where it is.
struct Outside {
    url: String,
    asked: Arc<Mutex<Vec<String>>>,
    serving: tokio::task::JoinHandle<()>,
    _port: crate::ports::Port,
}

impl Drop for Outside {
    fn drop(&mut self) {
        self.serving.abort();
    }
}

impl Outside {
    async fn start() -> Outside {
        let port = crate::ports::free();
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", port.number())).await.unwrap();
        let asked: Arc<Mutex<Vec<String>>> = Arc::default();
        let (health, echo) = (asked.clone(), asked.clone());
        let router = Router::new()
            .route(
                "/health",
                get(move |headers: HeaderMap| async move {
                    let from = headers.get("authorization").and_then(|from| from.to_str().ok()).unwrap_or("");
                    health.lock().unwrap().push(format!("GET /health {from}").trim().to_string());
                    axum::Json(json!({ "ok": true, "service": { "name": "stock", "version": 3 } }))
                }),
            )
            .route(
                "/echo",
                post(move |body: String| async move {
                    echo.lock().unwrap().push(format!("POST /echo {body}"));
                    (StatusCode::CREATED, body)
                }),
            );
        let serving = tokio::spawn(async move {
            let _ = axum::serve(listener, router).await;
        });
        Outside { url: format!("http://127.0.0.1:{}", port.number()), asked, serving, _port: port }
    }

    fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}

async fn shop(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
}

/// Applies `source` in Shop under `dev` with `token` and waits: how its run ended, and why.
async fn applied(rig: &Rig, token: &str, source: &str) -> (String, String) {
    let asked = json!({ "source": source, "project": "shop", "environment": "dev", "wait": true });
    let (status, answer) = rig.call(Method::POST, "/api/apply", Some(token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let finished = &answer["finished"];
    let why = finished["steps"][0]["error"].as_str().or(finished["error"].as_str()).unwrap_or_default();
    (finished["status"].as_str().unwrap_or_default().to_string(), why.to_string())
}

/// Sends a saved request with `token`.
async fn run(rig: &Rig, token: &str, request: &str) -> (StatusCode, Value) {
    rig.call(Method::POST, &format!("{BASE}/{request}/run"), Some(token), Some(json!({}))).await
}

#[tokio::test]
async fn a_check_that_holds_passes_one_that_does_not_fails_and_what_came_of_each_is_kept_with_its_answer() {
    let rig = Rig::new().await;
    shop(&rig).await;
    // A check that is none is refused as the request is kept, saying what one is.
    let asked =
        json!({ "method": "GET", "path": "/api/meta", "checks": "status is 200\nthe answer is good" });
    let (status, refused) = rig.post(BASE, asked).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(said(&refused).contains("`the answer is good` is no check"), "{refused}");

    let checks = "status is 200\nstatus is 2xx\n$.version exists\nwithin 60000 ms";
    let saved = rig
        .send(BASE, json!({ "method": "GET", "path": "/api/meta", "title": "Meta", "checks": checks }))
        .await;
    assert_eq!(saved["data"]["checks"], checks);
    let (status, sent) = run(&rig, &rig.token, "meta").await;
    assert_eq!(status, StatusCode::OK, "{sent}");
    assert_eq!(sent["answer"]["passed"], true, "{sent}");
    let kept = &sent["response"]["data"];
    assert_eq!(kept["passed"], true, "{kept}");
    assert_eq!(
        kept["checks"],
        json!([
            "passed: status is 200",
            "passed: status is 2xx",
            "passed: $.version exists",
            "passed: within 60000 ms"
        ])
    );

    let failing = json!({ "checks": "status is 404\n$.version equals \"none\"\n$.nothing exists" });
    let (status, _) = rig.call(Method::PATCH, &format!("{BASE}/meta"), Some(&rig.token), Some(failing)).await;
    assert_eq!(status, StatusCode::OK);
    let mark = rig.mark();
    let (status, sent) = run(&rig, &rig.token, "meta").await;
    assert_eq!(
        status,
        StatusCode::OK,
        "a request that was answered is sent, whatever its checks came to: {sent}"
    );
    let kept = &sent["response"]["data"];
    assert_eq!(kept["passed"], false, "{kept}");
    let lines: Vec<&str> = kept["checks"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert_eq!(lines[0], "failed: status is 404: it was 200");
    assert!(lines[1].starts_with("failed: $.version equals \"none\": it was \""), "{lines:?}");
    assert_eq!(lines[2], "failed: $.nothing exists: nothing is at `$.nothing`");
    let answered = rig.event("request.answered", |event| event.seq > mark).await;
    assert_eq!(answered.data["passed"], false);

    // Both answers are kept on it, each with what came of its checks then.
    let read = rig.read(&format!("{BASE}/meta")).await;
    let passed: Vec<&Value> =
        read["answers"].as_array().unwrap().iter().map(|one| &one["data"]["passed"]).collect();
    assert_eq!(passed, [&json!(false), &json!(true)], "the newest first: {read}");
    // And a request that checks nothing says nothing of passing.
    rig.send(BASE, json!({ "method": "GET", "path": "/api/me", "title": "Me" })).await;
    let (_, sent) = run(&rig, &rig.token, "me").await;
    assert!(sent["response"]["data"]["passed"].is_null() && sent["answer"]["passed"].is_null(), "{sent}");
}

#[tokio::test]
async fn sending_to_an_address_outside_the_factory_takes_http_send_and_nothing_is_sent_without_it() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let outside = Outside::start().await;
    rig.send("/api/projects/shop/environments", json!({ "name": "dev" })).await;
    let base = "/api/projects/shop/environments/dev/vars/base";
    let (status, set) =
        rig.call(Method::PUT, base, Some(&rig.token), Some(json!({ "value": outside.url }))).await;
    assert_eq!(status, StatusCode::OK, "{set}");
    let asked = json!({
        "method": "GET", "path": "{{base}}/health", "title": "Health", "environment": "dev",
        "headers": "Authorization: Bearer stock-token",
        "checks": "status is 200\n$.service.name equals \"stock\"\n$.service.version equals 3.0",
    });
    rig.send(BASE, asked).await;

    // A key holding everything a member holds, and not the scope: refused by name, and nothing is sent.
    let member = key(&rig, kernel::principal::MEMBER_SCOPES).await;
    let (status, refused) = run(&rig, &member, "health").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let why = said(&refused);
    assert!(why.contains("an address outside the factory, takes `http:send`"), "{why}");
    assert!(why.contains("give <email> http:send") && why.contains("--scope http:send"), "{why}");
    assert!(outside.asked().is_empty(), "{:?}", outside.asked());

    // The owner holds it, and the daemon sends it, as it says.
    let (status, sent) = run(&rig, &rig.token, "health").await;
    assert_eq!(status, StatusCode::OK, "{sent}");
    assert_eq!((&sent["answer"]["status"], &sent["answer"]["passed"]), (&json!(200), &json!(true)), "{sent}");
    assert_eq!(sent["answer"]["sent"], json!(format!("GET {}/health", outside.url)));
    assert_eq!(outside.asked(), ["GET /health Bearer stock-token"]);
    // So does a key given it.
    let given = key(&rig, &["records", "projects", "http:send"]).await;
    let (status, sent) = run(&rig, &given, "health").await;
    assert_eq!(status, StatusCode::OK, "{sent}");
    assert_eq!(outside.asked().len(), 2);

    // A blueprint's `http.request` is the same: done for whoever applied it where they hold the scope.
    let probe = format!(
        "blueprint: probe\npermissions: [http:send]\nsteps:\n  send:\n    do: http.request\n    with: {{ url: \"{}/echo\", \
         method: POST, body: \"{{\\\"n\\\": 1}}\", checks: \"status is 201\" }}\n",
        outside.url
    );
    let (status, why) = applied(&rig, &rig.token, &probe).await;
    assert_eq!((status.as_str(), why.as_str()), ("ok", ""));
    assert_eq!(outside.asked().last().unwrap(), "POST /echo {\"n\": 1}");
    let (status, why) = applied(&rig, &member, &probe).await;
    assert_eq!(status, "failed");
    assert!(why.contains("`http:send`"), "{why}");
    assert_eq!(outside.asked().len(), 3, "nothing more was sent");
    rig.node().app.journal.flush_metrics().await.unwrap();
    let measured = rig.read("/api/metrics?name=http.request").await;
    assert_eq!(measured["series"][0]["total"]["count"], 1, "{measured}");
}

#[tokio::test]
async fn an_agent_is_refused_an_address_outside_the_factory_until_it_is_given_http_send() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let outside = Outside::start().await;
    let path = format!("{}/health", outside.url);
    rig.send(BASE, json!({ "method": "GET", "path": path, "title": "Health" })).await;
    let agent = async |name: &str, scopes: &[&str]| {
        let asked = json!({ "name": name, "project": "shop", "scopes": scopes });
        let (status, invited) =
            rig.call(Method::POST, "/api/agent/invite", Some(&rig.token), Some(asked)).await;
        assert_eq!(status, StatusCode::OK, "{invited}");
        let asked = json!({ "invitation": invited["invitation"] });
        let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(asked)).await;
        assert_eq!(status, StatusCode::OK, "{joined}");
        joined["token"].as_str().unwrap().to_string()
    };
    // What an agent holds unless it is told more: not the scope.
    let usual = agent("usual", kernel::principal::AGENT_SCOPES).await;
    let (status, refused) = run(&rig, &usual, "health").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("takes `http:send`, which usual does not hold"), "{refused}");
    assert!(outside.asked().is_empty());

    let given = agent("prober", &["records", "projects", "http:send"]).await;
    let (status, sent) = run(&rig, &given, "health").await;
    assert_eq!(status, StatusCode::OK, "{sent}");
    assert_eq!(sent["response"]["data"]["as"], "agent:prober", "credited to the agent: {sent}");
    assert_eq!(outside.asked(), ["GET /health"]);
}

/// A pipeline of the project's own that runs its smoke requests.
const SMOKE: &str = "blueprint: pipelines-smoke\ndescription: Run the smoke requests.\npermissions: [records:write]\n\
                     steps:\n  smoke:\n    do: requests.run\n    with: { folder: Smoke }\n";

#[tokio::test]
async fn a_collection_runs_as_a_pipelines_step_and_what_it_came_to_is_measured_and_said() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let outside = Outside::start().await;
    let saved =
        json!({ "path": format!("@blueprints/pipelines/{}", brand::text_file("smoke")), "content": SMOKE });
    let (status, answer) =
        rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(saved)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let applied = json!({ "blueprint": "std/pipeline", "project": "shop", "params": { "project": "shop" }, "wait": true });
    rig.send("/api/apply", applied).await;
    rig.send(
        "/api/collections/shop/triggers/records",
        json!({ "fields": { "pipeline": "pipelines-smoke", "on": "hand" } }),
    )
    .await;
    for asked in [
        json!({ "method": "GET", "path": "/api/meta", "title": "Meta", "folder": "Smoke", "checks": "status is 200" }),
        json!({ "method": "GET", "path": format!("{}/health", outside.url), "title": "Stock", "folder": "Smoke/Stock",
                "checks": "$.ok equals true" }),
        json!({ "method": "GET", "path": "/api/nothing-here", "title": "Elsewhere", "folder": "Later" }),
    ] {
        rig.send(BASE, asked).await;
    }

    let asked = json!({ "project": "shop", "pipeline": "pipelines-smoke" });
    let mark = rig.mark();
    rig.send("/api/emit/pipeline.asked", asked.clone()).await;
    let ran = rig.event("requests.ran", |event| event.seq > mark).await;
    assert_eq!(
        (&ran.data["folder"], &ran.data["passed"], &ran.data["failed"]),
        (&json!("Smoke"), &json!(2), &json!(0))
    );
    assert!(ran.data["ms"].is_u64(), "{}", ran.data);
    assert_eq!(outside.asked(), ["GET /health"], "the folder in it with it, and not the one beside it");

    // One of them failing fails the step, saying which and why.
    let failing = json!({ "checks": "$.ok equals false" });
    rig.call(Method::PATCH, &format!("{BASE}/stock"), Some(&rig.token), Some(failing)).await;
    let mark = rig.mark();
    rig.send("/api/emit/pipeline.asked", asked).await;
    let ran = rig.event("requests.ran", |event| event.seq > mark).await;
    assert_eq!((&ran.data["passed"], &ran.data["failed"]), (&json!(1), &json!(1)));
    let said_so = |event: &kernel::Event| {
        event.data["reason"].as_str().is_some_and(|why| why.contains("of `Smoke` failed"))
    };
    let failed = rig.event("run.failed", |event| event.seq > mark && said_so(event)).await;
    let why = failed.data["reason"].as_str().unwrap_or_default();
    assert!(
        why.contains(
            "1 of the 2 requests of `Smoke` failed: `Stock` (failed: $.ok equals false: it was true)"
        ),
        "{}",
        failed.data
    );

    // Each run, and each request in it, is measured: how long, and whether it held.
    rig.node().app.journal.flush_metrics().await.unwrap();
    let measured = rig.read("/api/metrics?name=requests.ran").await;
    let series = &measured["series"][0];
    assert_eq!((&series["total"]["count"], &series["total"]["errors"]), (&json!(2), &json!(1)), "{measured}");
    let each = &rig.read("/api/metrics?name=request.sent").await["series"][0]["total"];
    assert_eq!((&each["count"], &each["errors"]), (&json!(4), &json!(1)), "{each}");
}
