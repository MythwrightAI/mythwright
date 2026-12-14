//! A message posted under a grant (decision 0029): the request is the agent's own, carrying the grant's id in
//! `x-grant`, which one layer in front of every route reads and only the message route takes. The message is the
//! agent's, said for the person who gave the grant, named on it and its event beside the agent; anything else asked
//! with the header, by anybody else, or beyond what the grant says, is refused before anything is written, and
//! written down under the grant without being counted.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{Person, key, person};

/// Shop, its channel `shop` with its agent `helper` and Grace in it, a grant Ada gave `helper` to say things to
/// Grace there (with `more` said of it), `helper`'s credential, and Grace.
async fn shop(more: Value) -> (Rig, String, String, Person) {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
    let asked = json!({ "name": "helper", "project": "shop", "channel": "shop", "scopes": ["channels", "projects:read"] });
    let (status, made) = rig.call(Method::POST, "/api/agents", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let grace = person(&rig, "Grace").await;
    let hello = json!({ "body": "hello, all" });
    let (status, said) =
        rig.call(Method::POST, "/api/channels/shop/messages", Some(&grace.token), Some(hello)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let mut asked =
        json!({ "agent": "helper", "channel": "shop", "to": "@grace", "why": "ask Grace for me" });
    for (field, value) in more.as_object().unwrap() {
        asked[field] = value.clone();
    }
    let grant = rig.send("/api/grants", asked).await["id"].as_str().unwrap().to_string();
    let token = std::fs::read_to_string(rig.dir.join("data/slots/helper/token")).unwrap().trim().to_string();
    (rig, token, grant, grace)
}

/// What `token` is answered, sending `x-grant: grant` and the headers `more` to `path`.
async fn under(
    rig: &Rig,
    token: &str,
    grant: &str,
    (method, path): (Method, &str),
    body: Option<Value>,
    more: &[(&str, &str)],
) -> (StatusCode, Value) {
    let mut asked =
        rig.client.request(method, format!("{}{path}", rig.url)).bearer_auth(token).header("x-grant", grant);
    for (name, value) in more {
        asked = asked.header(*name, *value);
    }
    if let Some(body) = body {
        asked = asked.json(&body);
    }
    let answer = asked.send().await.unwrap();
    let status = answer.status();
    let text = answer.text().await.unwrap();
    (status, serde_json::from_str(&text).unwrap_or(Value::String(text)))
}

/// A message posted in `shop` under `grant` by `token`.
async fn said(rig: &Rig, token: &str, grant: &str, body: Value) -> (StatusCode, Value) {
    under(rig, token, grant, (Method::POST, "/api/channels/shop/messages"), Some(body), &[]).await
}

fn told(body: &Value) -> &str {
    body["error"]["message"].as_str().unwrap_or_default()
}

/// The grant as its giver reads it, with its uses.
async fn read(rig: &Rig, grant: &str) -> Value {
    rig.read(&format!("/api/grants/{grant}")).await
}

async fn messages(rig: &Rig) -> Vec<Value> {
    rig.read("/api/channels/shop/messages").await["messages"].as_array().unwrap().clone()
}

// §12, the second assumption, first: a layer beside the elevation layer reads the bearer itself and refuses before
// any route, those made by `route_service` and `nest_service` among them, and what is no route of the API.
#[tokio::test]
async fn x_grant_is_refused_before_any_route_but_the_message_post_and_from_anybody_but_its_agent() {
    let (rig, helper, grant, grace) = shop(json!({})).await;
    let space = rig.read("/api/workspaces").await["workspaces"][0]["id"].as_str().unwrap().to_string();
    let tree = format!("/api/workspaces/{space}/tree");
    for (method, path) in [
        (Method::GET, "/api/me"),
        (Method::GET, "/api/channels/shop/messages"),
        (Method::POST, "/api/channels/shop/messages/again"),
        (Method::POST, "/api/grants"),
        (Method::GET, tree.as_str()),
        (Method::GET, "/api/resources/project:shop"),
        (Method::GET, "/"),
    ] {
        let (status, body) = under(&rig, &helper, &grant, (method.clone(), path), Some(json!({})), &[]).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{method} {path}: {body}");
        assert!(told(&body).contains("`x-grant` is taken by one route alone"), "{method} {path}: {body}");
    }
    // From a person's session, a key, or with `x-elevate`: refused, even on the message route.
    let body = Some(json!({ "body": "@grace hi" }));
    let post = (Method::POST, "/api/channels/shop/messages");
    for token in [rig.token.clone(), grace.token.clone(), key(&rig, &rig.token, &[]).await] {
        let (status, refused) = under(&rig, &token, &grant, post.clone(), body.clone(), &[]).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
        assert!(told(&refused).contains("used by the agent it was given to"), "{refused}");
    }
    let elevated = [("x-elevate", "nonce.proof")];
    // The layer that elevates a request is in front of this one, and refuses what it cannot prove first.
    let (status, refused) = under(&rig, &helper, &grant, post.clone(), body.clone(), &elevated).await;
    assert!(status.is_client_error(), "{refused}");
    // A grant that is not there, or not its own, is as one that is not there.
    let (status, refused) = under(&rig, &helper, "grt_nothing", post.clone(), body.clone(), &[]).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");

    // A saved request is sent by the daemon to its own routes for whoever runs it (`Within`): it carries no grant.
    let saved = json!({ "method": "POST", "path": "/api/channels/shop/messages", "headers": format!("x-grant: {grant}"),
        "body": "{\"body\": \"@grace hi\"}", "title": "granted" });
    rig.send("/api/projects/shop/requests", saved).await;
    let ran = rig.send("/api/projects/shop/requests/granted/run", json!({})).await;
    assert_eq!(ran["answer"]["status"], 403, "{ran}");
    assert!(ran["answer"]["text"].as_str().unwrap().contains("carries no grant"), "{ran}");
    // Nothing was said, and nothing counted.
    assert!(messages(&rig).await.iter().all(|message| message["grant"].is_null()));
    assert_eq!(read(&rig, &grant).await["grant"]["used"], 0);
}

// §12, the first assumption: the message post writes the message and its event in one write, after the opt-in.
#[tokio::test]
async fn a_message_under_a_grant_is_the_agents_said_for_its_giver_and_written_with_its_event_after_the_opt_in()
 {
    let (rig, helper, grant, _) = shop(json!({})).await;
    let mark = rig.mark();
    let (status, message) =
        said(&rig, &helper, &grant, json!({ "body": "@grace could you look at the mugs?" })).await;
    assert_eq!(status, StatusCode::OK, "{message}");
    let id = message["id"].as_str().unwrap();
    // The agent's act, for Ada, under the grant.
    assert_eq!(
        (message["author"].as_str(), message["author_name"].as_str()),
        (Some("agent:helper"), Some("helper"))
    );
    let ada = format!("user:{}", rig.read("/api/me").await["account"]["id"].as_str().unwrap());
    assert_eq!(message["for"].as_str(), Some(ada.as_str()), "{message}");
    assert_eq!(
        (message["for_name"].as_str(), message["grant"].as_str()),
        (Some("Ada"), Some(grant.as_str()))
    );
    // Its event, said with it: the agent as its actor, `for`, `grant` and `naming` beside.
    let event = rig.event("channel.message", |event| event.data["id"] == id).await;
    assert_eq!(event.source.actor.as_deref(), Some("agent:helper"));
    assert_eq!((&event.data["author_kind"], &event.data["for"]), (&json!("agent"), &json!(ada)));
    assert_eq!((&event.data["grant"], &event.data["naming"]), (&json!(grant), &json!("grace")));
    // Counted, with the message it made, and said.
    let read = read(&rig, &grant).await;
    assert_eq!(read["grant"]["used"], 1, "{read}");
    assert_eq!((&read["uses"][0]["status"], &read["uses"][0]["message"]), (&json!("made"), &json!(id)));
    rig.event("grant.used", |event| event.data["grant"] == grant.as_str()).await;

    // Refused by the opt-in, nothing is written: no message, no event, nothing counted; the refusal written down.
    for (body, says) in [
        (json!({ "body": "@grace and @helper, look" }), "addresses @grace and nobody else"),
        (json!({ "body": "@conductor status" }), "addresses @grace and nobody else"),
        (json!({ "body": "nobody named" }), "addresses @grace and nobody else"),
        (json!({ "body": "@grace look", "reply_to": id }), "words alone"),
    ] {
        let (status, refused) = said(&rig, &helper, &grant, body.clone()).await;
        assert!(status.is_client_error(), "{body}: {refused}");
        assert!(told(&refused).contains(says), "{body}: {refused}");
    }
    let theirs = messages(&rig).await.into_iter().filter(|one| one["grant"] == grant.as_str()).count();
    assert_eq!(theirs, 1, "one message was said under the grant");
    let events =
        rig.said(journal::EventQuery { topics: "channel.message".into(), ..Default::default() }).await;
    let since: Vec<_> =
        events.iter().filter(|event| event.seq > mark && event.data["grant"].is_string()).collect();
    assert_eq!(since.len(), 1, "one message said under the grant");
    let read = rig.read(&format!("/api/grants/{grant}")).await;
    assert_eq!(read["grant"]["used"], 1, "{read}");
    let refused = read["uses"].as_array().unwrap().iter().filter(|one| one["status"] == "refused").count();
    assert_eq!(refused, 4, "{read}");
}

#[tokio::test]
async fn a_grant_withdrawn_or_out_of_uses_refuses_the_next_message_and_never_gives_a_use_back() {
    let (rig, helper, grant, _) = shop(json!({ "uses": 1 })).await;
    let (status, first) = said(&rig, &helper, &grant, json!({ "body": "@grace one" })).await;
    assert_eq!(status, StatusCode::OK, "{first}");
    let (status, refused) = said(&rig, &helper, &grant, json!({ "body": "@grace two" })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(told(&refused).contains("ended by its uses"), "{refused}");
    let read = read(&rig, &grant).await;
    assert_eq!(
        (&read["grant"]["used"], &read["grant"]["ended_why"]),
        (&json!(1), &json!("its uses")),
        "{read}"
    );

    // Withdrawn by its giver: the next is refused.
    let other = rig.send("/api/grants", json!({ "agent": "helper", "channel": "shop", "to": "grace" })).await;
    let other = other["id"].as_str().unwrap();
    rig.send(&format!("/api/grants/{other}/withdraw"), json!({})).await;
    let (status, refused) = said(&rig, &helper, other, json!({ "body": "@grace three" })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(told(&refused).contains("withdrawn"), "{refused}");
}

#[tokio::test]
async fn a_message_under_a_grant_is_refused_once_its_giver_may_no_longer_write_in_the_channel() {
    let (rig, helper, _, grace) = shop(json!({})).await;
    // An agent is given no leave to address itself.
    let asked = json!({ "agent": "helper", "channel": "shop", "to": "@helper" });
    let (status, body) = rig.call(Method::POST, "/api/grants", Some(&grace.token), Some(asked)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    // Grace gives helper leave to address Ada, then is kept to the projects she is named on, which are none.
    let asked = json!({ "agent": "helper", "channel": "shop", "to": "@ada" });
    let (status, given) = rig.call(Method::POST, "/api/grants", Some(&grace.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{given}");
    let theirs = given["id"].as_str().unwrap();
    let (status, ok) =
        rig.call(Method::POST, "/api/agents/helper/narrow", Some(&rig.token), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{ok}");
    let space = rig.read("/api/workspaces").await["workspaces"][0]["id"].as_str().unwrap().to_string();
    let path = format!("/api/workspaces/{space}/members/{}", grace.actor);
    let (status, ok) =
        rig.call(Method::PUT, &path, Some(&rig.token), Some(json!({ "reach": "named" }))).await;
    assert_eq!(status, StatusCode::OK, "{ok}");
    let (status, refused) = said(&rig, &helper, theirs, json!({ "body": "@ada look" })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(told(&refused).contains("Grace may not write in #shop now"), "{refused}");
    assert_eq!(read(&rig, theirs).await["grant"]["used"], 0, "nothing counted");
}

#[tokio::test]
async fn a_grant_that_ends_when_a_card_is_done_ends_as_it_is_done_and_stays_ended_when_it_goes_back() {
    let (rig, helper, _, _) = shop(json!({})).await;
    rig.board("shop").await;
    let card = rig.send("/api/board/shop/items", json!({ "title": "Glaze the mugs" })).await;
    let card = card["id"].as_str().unwrap().to_string();
    // Said of a field the card has not got, it is refused.
    let wrong = json!({ "agent": "helper", "channel": "shop", "to": "grace",
        "ends_when": { "record": card, "field": "nothing", "value": "done" } });
    let (status, refused) = rig.call(Method::POST, "/api/grants", Some(&rig.token), Some(wrong)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let asked = json!({ "agent": "helper", "channel": "shop", "to": "grace",
        "ends_when": { "record": card, "field": "status", "value": "done" } });
    let grant = rig.send("/api/grants", asked).await["id"].as_str().unwrap().to_string();
    let (status, first) = said(&rig, &helper, &grant, json!({ "body": "@grace is it glazed?" })).await;
    assert_eq!(status, StatusCode::OK, "{first}");

    crate::lanes::move_card(&rig, &card, "done", None).await;
    let ended = rig.event("grant.ended", |event| event.data["grant"] == grant.as_str()).await;
    assert_eq!(ended.data["why"], "its condition");
    // Back from done, it stays ended.
    crate::lanes::move_card(&rig, &card, "doing", None).await;
    let read = read(&rig, &grant).await;
    assert_eq!(read["grant"]["ended_why"], "its condition", "{read}");
    let (status, refused) = said(&rig, &helper, &grant, json!({ "body": "@grace and now?" })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    // The agent is told it ended by its condition, and nothing of what the condition was.
    assert!(
        told(&refused).contains("ended by its condition") && !told(&refused).contains("status"),
        "{refused}"
    );
}
