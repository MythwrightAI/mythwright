//! Grants (decision 0029): a person gives an agent leave to post words in
//! one channel, addressed to one member there, for them. Given only by a
//! person signed in themselves who may write there, said in the channel,
//! heard by the giver, the agent and whoever manages the factory alone,
//! withdrawn by the giver or by whoever manages the factory, and ended
//! where it is read once its date has come, latched.

use std::sync::Arc;
use std::time::Duration;

use kernel::ManualClock;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{key, person};

/// A node with its owner, Ada, a channel `general` with two agents in it,
/// `helper` and `reviewer`, and `helper`'s credential.
pub(crate) async fn general(rig: Rig) -> (Rig, String) {
    // Others are invited to try what they may do.
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    rig.send("/api/channels", json!({ "name": "general" })).await;
    rig.send("/api/channels/general/agents", json!({ "name": "helper" })).await;
    rig.send("/api/channels/general/agents", json!({ "name": "reviewer" })).await;
    let token = std::fs::read_to_string(rig.dir.join("data/slots/helper/token")).unwrap();
    (rig, token.trim().to_string())
}

/// A grant to `helper` to address `reviewer` in `general`, with `more` beside.
pub(crate) fn asked(more: Value) -> Value {
    let mut asked =
        json!({ "agent": "helper", "channel": "general", "to": "@reviewer", "why": "ask it for me" });
    for (field, value) in more.as_object().unwrap() {
        asked[field] = value.clone();
    }
    asked
}

/// What `token` is told of grant events, by topic and grant.
async fn heard(rig: &Rig, token: &str) -> Vec<(String, String)> {
    let (status, read) =
        rig.call(Method::GET, "/api/events/recent?topics=grant.*&limit=50", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{read}");
    let events = read["events"].as_array().unwrap().iter();
    events
        .map(|event| {
            (event["topic"].as_str().unwrap().into(), event["data"]["grant"].as_str().unwrap().into())
        })
        .collect()
}

async fn listed(rig: &Rig, token: &str) -> Vec<Value> {
    let (status, read) = rig.call(Method::GET, "/api/grants", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{read}");
    read["grants"].as_array().unwrap().clone()
}

fn said(body: &Value) -> &str {
    body["error"]["message"].as_str().unwrap_or_default()
}

#[tokio::test]
async fn a_person_gives_an_agent_a_grant_said_in_its_channel_and_heard_by_its_giver_its_agent_and_admin_alone()
 {
    let (rig, helper) = general(Rig::new().await).await;
    let grace = person(&rig, "Grace").await;
    let grant = rig.send("/api/grants", asked(json!({}))).await;
    let id = grant["id"].as_str().unwrap().to_string();
    assert_eq!(
        (grant["agent"].as_str(), grant["naming"].as_str()),
        (Some("helper"), Some("reviewer")),
        "{grant}"
    );
    assert_eq!(grant["giver_name"], "Ada");
    // Seven days, where nothing was said.
    let given = grant["given"].as_i64().unwrap();
    assert_eq!(grant["until"].as_i64(), Some(given + 7 * 24 * 60 * 60 * 1000), "{grant}");

    // Made known in the channel by its speaker.
    let messages = rig.read("/api/channels/general/messages").await;
    let told = messages["messages"].as_array().unwrap().iter().any(|message| {
        let body = message["body"].as_str().unwrap_or_default();
        body.contains("Ada gave helper leave to say things to reviewer here") && body.contains(&id)
    });
    assert!(told, "{messages}");

    // Heard by Ada and by the agent; never by Grace, who neither gave it, holds it nor manages the factory.
    assert_eq!(heard(&rig, &rig.token).await, vec![("grant.given".to_string(), id.clone())]);
    assert_eq!(heard(&rig, &helper).await, vec![("grant.given".to_string(), id.clone())]);
    assert!(heard(&rig, &grace.token).await.is_empty());
    // Listed and read alike.
    assert_eq!(listed(&rig, &rig.token).await.len(), 1);
    assert_eq!(listed(&rig, &helper).await.len(), 1);
    assert!(listed(&rig, &grace.token).await.is_empty());
    let path = format!("/api/grants/{id}");
    let (status, _) = rig.call(Method::GET, &path, Some(&grace.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, read) = rig.call(Method::GET, &path, Some(&helper), None).await;
    assert_eq!((status, read["grant"]["id"].as_str()), (StatusCode::OK, Some(id.as_str())), "{read}");
    assert_eq!(read["uses"], json!([]));
}

#[tokio::test]
async fn a_grant_is_given_only_by_a_person_signed_in_themselves_who_may_write_in_its_channel() {
    let (rig, helper) = general(Rig::new().await).await;
    let refused = |token: String, body: Value| {
        let rig = &rig;
        async move { rig.call(Method::POST, "/api/grants", Some(&token), Some(body)).await }
    };
    // Never with a key, even one holding everything its maker does.
    let (status, body) = refused(key(&rig, &rig.token, &[]).await, asked(json!({}))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert!(said(&body).contains("never with a key"), "{body}");
    // Never by an agent, to itself or to another.
    let (status, body) = refused(helper.clone(), asked(json!({}))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert!(said(&body).contains("never by an agent"), "{body}");
    // Never by a person who may not write in the channel: one kept to its members is not there for Grace.
    let made = json!({ "name": "quiet", "kept": true });
    let (status, body) = rig.call(Method::POST, "/api/channels", Some(&rig.token), Some(made)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let grace = person(&rig, "Grace").await;
    let (status, body) = refused(grace.token.clone(), asked(json!({ "channel": "quiet" }))).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    // Addressed to a member of the channel, and given to an agent that is one.
    let (status, body) = refused(rig.token.clone(), asked(json!({ "to": "@nobody" }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(said(&body).contains("nobody in #general is called `nobody`"), "{body}");
    rig.send("/api/channels", json!({ "name": "elsewhere" })).await;
    let (status, body) = refused(rig.token.clone(), asked(json!({ "channel": "elsewhere" }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(said(&body).contains("helper is not in #elsewhere"), "{body}");
    assert!(listed(&rig, &rig.token).await.is_empty(), "nothing refused was given");
    assert!(heard(&rig, &rig.token).await.is_empty(), "nor said");
}

#[tokio::test]
async fn a_grant_is_withdrawn_by_its_giver_or_whoever_manages_the_factory_and_said_so_once() {
    let (rig, helper) = general(Rig::new().await).await;
    let grace = person(&rig, "Grace").await;
    // Grace may write in the open channel, so she gives one too.
    let (status, theirs) =
        rig.call(Method::POST, "/api/grants", Some(&grace.token), Some(asked(json!({})))).await;
    assert_eq!(status, StatusCode::OK, "{theirs}");
    let id = theirs["id"].as_str().unwrap().to_string();
    let path = format!("/api/grants/{id}/withdraw");
    // The agent it was given to does not withdraw it.
    let (status, body) = rig.call(Method::POST, &path, Some(&helper), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    // Ada manages the factory, and does.
    let withdrawn = rig.send(&path, json!({})).await;
    assert!(withdrawn["withdrawn"].is_i64(), "{withdrawn}");
    let ada = format!("user:{}", rig.read("/api/me").await["account"]["id"].as_str().unwrap());
    assert_eq!(withdrawn["withdrawn_by"].as_str(), Some(ada.as_str()), "{withdrawn}");
    // Withdrawn again, as it was, and said once.
    let again = rig.send(&path, json!({})).await;
    assert_eq!(again["withdrawn"], withdrawn["withdrawn"]);
    let theirs_heard = heard(&rig, &grace.token).await;
    assert_eq!(
        theirs_heard,
        vec![("grant.withdrawn".to_string(), id.clone()), ("grant.given".to_string(), id.clone())]
    );
    // Ada's own, withdrawn by her.
    let own = rig.send("/api/grants", asked(json!({}))).await;
    let own_path = format!("/api/grants/{}/withdraw", own["id"].as_str().unwrap());
    let (status, body) = rig.call(Method::POST, &own_path, Some(&grace.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "Grace reads nothing of a grant not hers: {body}");
    assert!(rig.send(&own_path, json!({})).await["withdrawn"].is_i64());
}

async fn clocked() -> (Rig, ManualClock) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::with("api-granted", |config, _| config.clock = Some(Arc::new(moved))).await;
    (Rig::owned(rig).await, clock)
}

#[tokio::test]
async fn a_grant_ends_at_its_date_where_it_is_read_and_stays_ended_and_one_given_for_ever_never_does() {
    let (rig, clock) = clocked().await;
    let (rig, helper) = general(rig).await;
    let day = rig.send("/api/grants", asked(json!({ "days": 1 }))).await;
    let ever = rig.send("/api/grants", asked(json!({ "forever": true }))).await;
    assert_eq!(ever["until"], Value::Null, "{ever}");
    clock.advance(Duration::from_secs(25 * 60 * 60));
    // Read by its agent, whose credential outlives any session.
    let read = |id: &Value| {
        let (rig, helper, path) = (&rig, &helper, format!("/api/grants/{}", id.as_str().unwrap()));
        async move {
            let (status, read) = rig.call(Method::GET, &path, Some(helper), None).await;
            assert_eq!(status, StatusCode::OK, "{read}");
            read
        }
    };
    let ended = read(&day["id"]).await;
    assert_eq!(ended["grant"]["ended_why"], "its date", "{ended}");
    clock.advance(Duration::from_secs(1000 * 24 * 60 * 60));
    let lasting = read(&ever["id"]).await;
    assert_eq!(lasting["grant"]["ended"], Value::Null, "{lasting}");
    // Read again, it is as it was, and its end was said once.
    assert_eq!(read(&day["id"]).await["grant"]["ended"], ended["grant"]["ended"]);
    listed(&rig, &helper).await;
    let ends = heard(&rig, &helper).await.into_iter().filter(|(topic, _)| topic == "grant.ended").count();
    assert_eq!(ends, 1);
}

#[tokio::test]
async fn how_long_a_grant_lasts_unsaid_is_the_factorys_to_say_and_may_be_for_ever() {
    let (rig, _) = general(Rig::new().await).await;
    let grace = person(&rig, "Grace").await;
    assert_eq!(rig.read("/api/grants/usual").await["days"], 7);
    let (status, body) =
        rig.call(Method::PUT, "/api/grants/usual", Some(&grace.token), Some(json!({ "days": null }))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    let (status, body) =
        rig.call(Method::PUT, "/api/grants/usual", Some(&rig.token), Some(json!({ "days": null }))).await;
    assert_eq!((status, &body["days"]), (StatusCode::OK, &Value::Null), "{body}");
    let given = rig.send("/api/grants", asked(json!({}))).await;
    assert_eq!(given["until"], Value::Null, "{given}");
    // A length said is any length: nothing caps it.
    let long = rig.send("/api/grants", asked(json!({ "days": 3650 }))).await;
    let days = (long["until"].as_i64().unwrap() - long["given"].as_i64().unwrap()) / (24 * 60 * 60 * 1000);
    assert_eq!(days, 3650);
}
