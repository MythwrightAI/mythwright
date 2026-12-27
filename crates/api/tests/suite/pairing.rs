//! A local place never authenticates at another door.
use crate::Rig;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

const ASK: &str = "/api/agent/local";
const REVIEW: &str = "/api/agent/review";
const PLACE: &str = "/api/agent/place";

async fn shop() -> Rig {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({"name":"Shop","set_up":false})).await;
    rig.board("shop").await;
    for name in ["shop", "side"] {
        rig.send("/api/channels", json!({"name":name,"project":"shop"})).await;
    }
    rig
}
async fn public(rig: &Rig, path: &str, body: Value) -> Value {
    let (status, value) = rig.call(Method::POST, path, None, Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{value}");
    value
}
async fn reserve(rig: &Rig, name: &str, channel: Option<&str>, card: Option<&str>) -> Value {
    let asked = public(
        rig,
        ASK,
        json!({"name":name,"program":"Tool","project":"shop","channel":channel,"card":card}),
    )
    .await;
    let pending = rig.send(REVIEW, json!({})).await;
    let line = &pending["pending"][0];
    assert_eq!(line["code"], asked["code"]);
    assert_eq!(line["code"].as_str().unwrap().len(), 4);
    assert!(line["proof"].is_null());
    let mut choice = json!({"action":"preview","code":line["code"],"asked":line["asked"]});
    let shown = rig.send(REVIEW, choice.clone()).await;
    choice["action"] = json!("allow");
    choice["place"] = shown["place"].clone();
    assert_eq!(rig.send(REVIEW, choice).await["status"], "reserved");
    assert!(rig.read("/api/agents").await["agents"].as_array().unwrap().iter().all(|a| a["name"] != name));
    asked["proof"].clone()
}
async fn claim(rig: &Rig, key: &Value) -> Value {
    public(rig, ASK, json!({"proof":key})).await
}
#[tokio::test]
async fn the_first_channel_key_leaves_root_vacant_and_opens_no_other_door() {
    let rig = shop().await;
    let key = reserve(&rig, "fern", Some("side"), None).await;
    let joined = claim(&rig, &key).await;
    assert_eq!(joined["place"]["root"], false, "{joined}");
    assert!(rig.send(REVIEW, json!({"action":"team","project":"shop"})).await["team"]["root"].is_null());
    for path in ["/api/me", "/api/channels", "/api/board/shop", "/api/agent/waiting", "/api/events"] {
        assert_eq!(
            rig.call(Method::GET, path, key.as_str(), None).await.0,
            StatusCode::UNAUTHORIZED,
            "{path}"
        );
    }
    public(&rig, PLACE, json!({"key":key,"action":"post","body":"hello"})).await;
    let lines = public(&rig, PLACE, json!({"key":key,"action":"messages"})).await;
    assert_eq!(lines["messages"][0]["body"], "hello");
    assert_eq!(
        rig.call(Method::POST, PLACE, None, Some(json!({"key":key,"action":"read_file","path":"notes"})))
            .await
            .0,
        StatusCode::FORBIDDEN
    );
}
#[tokio::test]
async fn the_first_card_opens_only_that_card() {
    let rig = shop().await;
    let card = rig.send("/api/board/shop/items", json!({"title":"One"})).await;
    let key = reserve(&rig, "fern", None, card["id"].as_str()).await;
    assert_eq!(claim(&rig, &key).await["place"]["root"], false);
    let got = public(&rig, PLACE, json!({"key":key,"action":"card"})).await;
    assert_eq!(got["id"], card["id"]);
    assert_eq!(
        rig.call(Method::POST, PLACE, None, Some(json!({"key":key,"action":"messages"}))).await.0,
        StatusCode::FORBIDDEN
    );
}
#[tokio::test]
async fn concurrent_claims_need_fresh_consent_and_only_a_person_can_promote() {
    let rig = shop().await;
    let first = reserve(&rig, "fern", None, None).await;
    let second = reserve(&rig, "moss", None, None).await;
    assert_eq!(claim(&rig, &first).await["place"]["root"], true);
    assert_eq!(claim(&rig, &second).await["status"], "waiting");
    let pending = rig.send(REVIEW, json!({})).await;
    let line = &pending["pending"][0];
    let mut choice = json!({"action":"preview","code":line["code"],"asked":line["asked"]});
    choice["place"] = rig.send(REVIEW, choice.clone()).await["place"].clone();
    choice["action"] = json!("allow");
    rig.send(REVIEW, choice).await;
    assert_eq!(claim(&rig, &second).await["place"]["root"], false);
    let team = rig.send(REVIEW, json!({"action":"team","project":"shop"})).await;
    let change = json!({"action":"promote","name":"moss","project":"shop","revision":team["team"]["revision"],"scopes":team["root_scopes"]});
    let ordinary = crate::held::key(&rig, &["agents", "projects", "channels", "board"]).await;
    assert_eq!(
        rig.call(Method::POST, REVIEW, Some(&ordinary), Some(change.clone())).await.0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(rig.send(REVIEW, change).await["root"], "moss");
    assert_eq!(public(&rig, PLACE, json!({"key":first,"action":"status"})).await["root"], false);
    public(&rig, PLACE, json!({"key":second,"action":"write_file","path":"notes.txt","content":"ok"})).await;
    public(&rig, PLACE, json!({"key":second,"action":"leave"})).await;
    assert!(rig.send(REVIEW, json!({"action":"team","project":"shop"})).await["team"]["root"].is_null());
}

#[tokio::test]
async fn declined_and_unknown_requests_wait_out_the_same_bounded_window() {
    let clock = kernel::ManualClock::new();
    let other = clock.clone();
    let rig =
        Rig::owned(Rig::with("local", |cfg, _| cfg.clock = Some(std::sync::Arc::new(other))).await).await;
    let body = json!({"name":"fern","program":"new\nline","channel":"unknown"});
    let asked = public(&rig, ASK, body.clone()).await;
    let list = rig.send(REVIEW, json!({})).await;
    let first = &list["pending"][0];
    assert_eq!(first["reported"]["program"], "newline");
    rig.send(REVIEW, json!({"action":"deny","asked":first["asked"],"code":first["code"]})).await;
    assert_eq!(claim(&rig, &asked["proof"]).await["status"], "waiting");
    let mut codes = vec![asked["code"].clone()];
    for _ in 1..8 {
        let new = public(&rig, ASK, body.clone()).await;
        assert!(!codes.contains(&new["code"]));
        codes.push(new["code"].clone());
    }
    assert_eq!(rig.call(Method::POST, ASK, None, Some(body)).await.0, StatusCode::CONFLICT);
    clock.advance(std::time::Duration::from_secs(181));
    assert_eq!(claim(&rig, &asked["proof"]).await["status"], "expired");
    assert_eq!(rig.send(REVIEW, json!({})).await["pending"], json!([]));
}

#[tokio::test]
async fn the_root_receives_unaddressed_work_in_its_own_inbox() {
    let rig = shop().await;
    let proof = reserve(&rig, "fern", None, None).await;
    let joined = claim(&rig, &proof).await;
    assert_eq!(claim(&rig, &proof).await, joined);
    let mut follow = rig.follow_after(rig.mark(), "inbox.told");
    let msg = rig.send("/api/channels/shop/messages", json!({"body":"What comes next?"})).await;
    crate::soon("the root's inbox", async {
        loop {
            let event = follow.next().await.unwrap();
            if event.data["owner"] == "agent:fern" && event.data["about"] == msg["id"] {
                break;
            }
        }
    })
    .await;
    let lines = public(&rig, PLACE, json!({"action":"inbox","key":proof})).await;
    assert_eq!(lines["messages"][0]["id"], msg["id"]);
}

#[tokio::test]
async fn a_forwarded_request_is_refused_and_restart_loses_only_unclaimed_reservations() {
    let mut rig = shop().await;
    let response = rig
        .client
        .post(format!("{}{ASK}", rig.url))
        .header("x-forwarded-for", "192.0.2.1")
        .json(&json!({"name":"fern","program":"tool"}))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let first = reserve(&rig, "fern", Some("side"), None).await;
    assert_eq!(claim(&rig, &first).await["status"], "joined");
    let other = reserve(&rig, "moss", Some("shop"), None).await;
    rig.restart().await;
    assert_eq!(claim(&rig, &other).await["status"], "expired");
    assert_eq!(public(&rig, PLACE, json!({"action":"status","key":first})).await["name"], "fern");
    let wrong = json!({"action":"post","key":first,"channel":"shop","body":"wrong destination"});
    assert_eq!(rig.call(Method::POST, PLACE, None, Some(wrong)).await.0, StatusCode::FORBIDDEN);
    let same = public(&rig, ASK, json!({"name":"fe-rn","program":"tool"})).await;
    let list = rig.send(REVIEW, json!({})).await;
    assert!(list["pending"][0]["refused"].is_string());
    assert_eq!(claim(&rig, &same["proof"]).await["status"], "waiting");
}
