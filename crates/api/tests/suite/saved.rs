//! A project's saved requests of the API (`requests`), through the daemon:
//! saved in a folder, filled from an environment as each is sent, a
//! secret filled and never kept, answered or said, each answer kept, and
//! an agent sending one within what it holds, credited to it.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::held::said;

const BASE: &str = "/api/projects/shop/requests";

/// Shop, with a board, its first card, and the environment `dev` whose
/// `card` is that card.
async fn shop(rig: &Rig) -> String {
    rig.send("/api/projects", json!({ "name": "Shop" })).await;
    rig.board("shop").await;
    let card = rig.send("/api/board/shop/items", json!({ "title": "Pack an order" })).await;
    let card = card["id"].as_str().unwrap().to_string();
    rig.send("/api/projects/shop/environments", json!({ "name": "dev" })).await;
    let path = "/api/projects/shop/environments/dev/vars/card";
    let (status, set) = rig.call(Method::PUT, path, Some(&rig.token), Some(json!({ "value": card }))).await;
    assert_eq!(status, StatusCode::OK, "{set}");
    card
}

/// Sends a saved request with `token`: how it was answered.
async fn run(rig: &Rig, token: &str, request: &str, body: Value) -> (StatusCode, Value) {
    rig.call(Method::POST, &format!("{BASE}/{request}/run"), Some(token), Some(body)).await
}

/// A key of the owner's holding `scopes`: its token and its id.
async fn key(rig: &Rig, scopes: &[&str]) -> (String, String) {
    let made = rig.send("/api/credentials", json!({ "name": "narrow", "scopes": scopes })).await;
    (made["token"].as_str().unwrap().to_string(), made["id"].as_str().unwrap().to_string())
}

/// `walls`, an agent invited to Shop holding `scopes`, joined: its token.
async fn agent(rig: &Rig, scopes: &[&str]) -> String {
    let asked = json!({ "name": "walls", "project": "shop", "scopes": scopes });
    let (status, invited) = rig.call(Method::POST, "/api/agent/invite", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{invited}");
    let asked = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    joined["token"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn a_request_is_saved_in_its_folder_and_one_that_would_leave_the_api_or_carry_a_token_is_refused() {
    let rig = Rig::new().await;
    shop(&rig).await;
    assert_eq!(rig.read(BASE).await["requests"], json!([]), "none until one is saved, and no tables made");
    let saved = rig
        .send(BASE, json!({ "method": "get", "path": "/api/records/{{card}}", "folder": "Cards/One" }))
        .await;
    assert_eq!(saved["id"], "shop-requests-1", "{saved}");
    assert_eq!(saved["collection"], "requests");
    let data = &saved["data"];
    assert_eq!((&data["method"], &data["title"]), (&json!("GET"), &json!("GET /api/records/{{card}}")));
    assert_eq!(data["folder"], "Cards/One");
    let listed = rig.read(BASE).await;
    assert_eq!(listed["requests"].as_array().unwrap().len(), 1, "{listed}");
    // Found by its title as well as its id, whatever its capitals.
    assert_eq!(
        rig.read(&format!("{BASE}/get%20%2Fapi%2Frecords%2F%7B%7Bcard%7D%7D")).await["request"]["id"],
        "shop-requests-1"
    );

    let (_, other) = key(&rig, &["records"]).await;
    for (asked, says) in [
        (
            json!({ "method": "GET", "path": "https://elsewhere.example/api/meta" }),
            "is not a path of the API",
        ),
        (
            json!({ "method": "GET", "path": "/api/meta", "headers": "Authorization: Bearer key_x" }),
            "never with a token",
        ),
        (json!({ "method": "POST", "path": "/api/meta", "body": "{title" }), "is not JSON"),
        (json!({ "method": "FETCH", "path": "/api/meta" }), "no method the API answers"),
        (
            json!({ "method": "GET", "path": "/api/meta", "colour": "red" }),
            "not something a saved request says",
        ),
        (json!({ "method": "GET", "path": "/api/meta", "as": "key-nobody" }), "no key `key-nobody` of yours"),
    ] {
        let (status, refused) = rig.post(BASE, asked.clone()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{asked}: {refused}");
        assert!(said(&refused).contains(says), "{asked}: {refused}");
    }
    // A key of one's own is who it may be sent as, by the key's id.
    let mine = rig.send(BASE, json!({ "method": "GET", "path": "/api/me", "as": other })).await;
    assert_eq!(mine["data"]["as"], json!(other));
}

#[tokio::test]
async fn a_request_is_filled_from_its_environment_as_it_is_sent_and_each_answer_is_kept_on_it() {
    let rig = Rig::new().await;
    let card = shop(&rig).await;
    rig.send(BASE, json!({ "method": "GET", "path": "/api/records/{{card}}", "title": "The card" })).await;
    // Under no environment, what it says cannot be filled, and it says so.
    let (status, refused) = run(&rig, &rig.token, "the card", json!({})).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(said(&refused).contains("`{{card}}`") && said(&refused).contains("choose one"), "{refused}");
    let (status, refused) = run(&rig, &rig.token, "the card", json!({ "environment": "nowhere" })).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");

    let (status, first) = run(&rig, &rig.token, "the card", json!({ "environment": "dev" })).await;
    assert_eq!(status, StatusCode::OK, "{first}");
    let answer = &first["answer"];
    assert_eq!(answer["status"], 200, "{first}");
    let read: Value = serde_json::from_str(answer["text"].as_str().unwrap()).unwrap();
    assert_eq!(read["data"]["title"], "Pack an order", "{read}");
    assert_eq!(answer["sent"], json!(format!("GET /api/records/{card}")));
    let kept = &first["response"];
    assert_eq!(kept["collection"], "responses");
    assert_eq!(
        (
            &kept["data"]["status"],
            &kept["data"]["request"],
            &kept["data"]["title"],
            &kept["data"]["environment"]
        ),
        (&json!(200), &json!("shop-requests-1"), &json!("200 OK"), &json!("dev"))
    );
    assert!(kept["data"]["size"].as_u64().unwrap() > 0 && kept["data"]["ms"].is_u64(), "{kept}");
    assert_eq!(kept["data"]["body"], answer["text"], "a small answer is kept whole");

    // The environment kept on it is the one it is sent under next.
    rig.call(
        Method::PATCH,
        &format!("{BASE}/shop-requests-1"),
        Some(&rig.token),
        Some(json!({ "environment": "dev" })),
    )
    .await;
    let (status, second) = run(&rig, &rig.token, "shop-requests-1", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{second}");
    let one = rig.read(&format!("{BASE}/shop-requests-1")).await;
    let answers: Vec<&Value> =
        one["answers"].as_array().unwrap().iter().map(|answer| &answer["id"]).collect();
    assert_eq!(answers, [&second["response"]["id"], &kept["id"]], "the newest first");
    let told =
        rig.event("request.answered", |event| event.data["response"] == second["response"]["id"]).await;
    assert_eq!(
        (told.data["record"].as_str(), told.data["status"].as_u64()),
        (Some("shop-requests-1"), Some(200))
    );
}

#[tokio::test]
async fn a_secret_is_filled_as_it_is_sent_and_is_never_kept_answered_or_said() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let value = "s3cret-value-of-dev";
    let path = "/api/projects/shop/environments/dev/secrets/token";
    let (status, set) = rig.call(Method::PUT, path, Some(&rig.token), Some(json!({ "value": value }))).await;
    assert_eq!(status, StatusCode::OK, "{set}");
    let mark = rig.mark();
    // What it adds says the secret, and the card it answers with says it again.
    let body = r#"{"title": "Made with {{token}}"}"#;
    let asked =
        json!({ "method": "POST", "path": "/api/board/shop/items", "body": body, "environment": "dev" });
    rig.send(BASE, asked).await;
    let (status, sent) = run(&rig, &rig.token, "shop-requests-1", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{sent}");
    let text = sent.to_string();
    assert!(!text.contains(value), "the secret is not answered: {text}");
    let read: Value = serde_json::from_str(sent["answer"]["text"].as_str().unwrap()).unwrap();
    assert_eq!(read["title"], "Made with {{token}}", "what came back is shown with the secret as its name");
    // It was sent: the card itself says it.
    let card = rig.read(&format!("/api/records/{}", read["id"].as_str().unwrap())).await;
    assert_eq!(card["data"]["title"], json!(format!("Made with {value}")));
    let kept = rig.read(&format!("{BASE}/shop-requests-1")).await;
    assert!(!kept.to_string().contains(value), "{kept}");
    let query =
        journal::EventQuery { topics: "request.*,record.*".into(), limit: 1000, ..Default::default() };
    for event in rig.said(query).await.into_iter().filter(|event| event.seq > mark) {
        let said = event.data.to_string();
        let ours = event.data["collection"] == "requests" || event.data["collection"] == "responses";
        assert!(!ours || !said.contains(value), "{} says the secret: {said}", event.topic);
    }

    // Whoever may not use secrets is refused filling one in.
    let (narrow, _) = key(&rig, &["records", "projects", "board"]).await;
    let (status, refused) = run(&rig, &narrow, "shop-requests-1", json!({})).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("takes `secrets:use`"), "{refused}");
}

#[tokio::test]
async fn a_request_saved_as_a_key_is_sent_as_that_key_by_its_maker_and_as_themselves_when_asked() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let (_, reader) = key(&rig, &["board:read"]).await;
    let asked = json!({ "method": "POST", "path": "/api/board/shop/items", "body": "{\"title\": \"No\"}", "as": reader });
    rig.send(BASE, asked).await;
    let (status, sent) = run(&rig, &rig.token, "shop-requests-1", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{sent}");
    assert_eq!(sent["answer"]["status"], 403, "refused as the key is: {sent}");
    assert!(sent["answer"]["text"].as_str().unwrap().contains("board:write"), "{sent}");
    assert_eq!(sent["response"]["data"]["as"], json!(format!("key:{reader}")));
    let (_, mine) = run(&rig, &rig.token, "shop-requests-1", json!({ "as": "me" })).await;
    assert_eq!(mine["answer"]["status"], 200, "{mine}");
}

#[tokio::test]
async fn an_agent_sends_a_saved_request_within_what_it_holds_credited_to_it_and_is_refused_beyond() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let (_, mine) = key(&rig, &["board", "records", "projects"]).await;
    let asked = json!({ "method": "GET", "path": "/api/records/{{card}}", "environment": "dev", "as": mine });
    rig.send(BASE, asked).await;
    rig.send(BASE, json!({ "method": "GET", "path": "/api/accounts", "title": "Accounts" })).await;
    let walls = agent(&rig, kernel::principal::AGENT_SCOPES).await;
    let (status, listed) = rig.get(BASE).await;
    assert_eq!(status, StatusCode::OK, "{listed}");

    // `card` is no variable it is handed until it is marked for agents.
    let (status, refused) = run(&rig, &walls, "shop-requests-1", json!({})).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(said(&refused).contains("may be handed to whoever sends it"), "{refused}");
    let path = "/api/projects/shop/environments/dev/vars/card";
    let card = rig.read("/api/projects/shop/environments/dev").await["vars"]["card"]["value"].clone();
    rig.call(Method::PUT, path, Some(&rig.token), Some(json!({ "value": card, "agents": true }))).await;

    // Sent as the agent, whatever key of the owner's it was saved as, and credited to it.
    let (status, sent) = run(&rig, &walls, "shop-requests-1", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{sent}");
    assert_eq!(sent["answer"]["status"], 200, "{sent}");
    assert_eq!(sent["response"]["data"]["as"], "agent:walls");
    assert_eq!(sent["response"]["created_by"], "agent:walls");
    let (status, read) = rig.call(Method::GET, &format!("{BASE}/shop-requests-1"), Some(&walls), None).await;
    assert_eq!((status, read["answers"].as_array().map(Vec::len)), (StatusCode::OK, Some(1)), "{read}");

    // Beyond what it holds, the route refuses it as it refuses the agent, and that is kept too.
    let (_, beyond) = run(&rig, &walls, "accounts", json!({})).await;
    assert_eq!(beyond["answer"]["status"], 403, "{beyond}");
    assert_eq!(beyond["response"]["data"]["status"], 403);

    // An agent that may not write records keeps no answer, and so sends none.
    let reads = {
        let asked =
            json!({ "name": "reads", "project": "shop", "scopes": ["records:read", "projects", "board"] });
        let (_, invited) = rig.call(Method::POST, "/api/agent/invite", Some(&rig.token), Some(asked)).await;
        let asked = json!({ "invitation": invited["invitation"] });
        rig.call(Method::POST, "/api/agent/join", None, Some(asked)).await.1["token"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let (status, refused) = run(&rig, &reads, "shop-requests-1", json!({})).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("records:write"), "{refused}");
}

#[tokio::test]
async fn a_saved_request_that_sends_a_saved_request_is_refused_and_goes_on_no_longer() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let asked =
        json!({ "method": "POST", "path": "/api/projects/shop/requests/shop-requests-1/run", "body": "{}" });
    rig.send(BASE, asked).await;
    let (status, sent) = run(&rig, &rig.token, "shop-requests-1", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{sent}");
    assert_eq!(sent["answer"]["status"], 400, "{sent}");
    assert!(sent["answer"]["text"].as_str().unwrap().contains("does not send a saved request"), "{sent}");
}
