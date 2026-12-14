//! Which kinds of line of its inbox an external agent is delivered (`hears`, card 1155, E3 of
//! `docs/design/external-agents.md`): a setting of its slot, set by whoever may change agents and never by the agent
//! itself, of an external agent alone, refused for a kind that is none; asked of each line as what follows its box
//! hands it on (`/api/inbox?heard=true`), while the box keeps every line. A slot from before hears every kind, which
//! the upgrade suite's factory plays (`upgraded.rs`).

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::held::{key, said};

/// A `shop` project with a board, and an open channel `yard`: its id.
async fn shop(rig: &Rig) -> String {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
    rig.send("/api/channels", json!({ "name": "yard" })).await["id"].as_str().unwrap().to_string()
}

/// `walls`, invited by the owner with `scopes`, listed with `shop`, and joined: its token.
async fn joined(rig: &Rig, scopes: &[&str]) -> String {
    let asked = json!({ "name": "walls", "project": "shop", "scopes": scopes });
    let (status, invited) = rig.call(Method::POST, "/api/agent/invite", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{invited}");
    let handed = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(handed)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    joined["token"].as_str().unwrap().to_string()
}

/// What an external agent here holds: its box, and reading the channels and the board, where its lines are of.
const READS: &[&str] = &["inbox", "channels:read", "board:read"];

/// Says `hears` of `walls` as whoever holds `token`: how that was answered.
async fn hear(rig: &Rig, token: &str, hears: Value) -> (StatusCode, Value) {
    rig.call(Method::PATCH, "/api/agents/walls", Some(token), Some(json!({ "hears": hears }))).await
}

/// What the list of agents says of `name`.
async fn listed(rig: &Rig, name: &str) -> Value {
    let all = rig.read("/api/agents").await;
    let found = all["agents"].as_array().unwrap().iter().find(|agent| agent["name"] == name);
    found.cloned().unwrap_or(Value::Null)
}

/// The kinds of the lines of the box of whoever holds `token`, the latest first: what is delivered to them where
/// `heard`, the whole box otherwise.
async fn kinds(rig: &Rig, token: &str, heard: bool) -> Vec<String> {
    let path = if heard { "/api/inbox?heard=true" } else { "/api/inbox" };
    let (status, found) = rig.call(Method::GET, path, Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{found}");
    found["lines"].as_array().unwrap().iter().map(|line| line["kind"].as_str().unwrap().to_string()).collect()
}

/// Says in `yard`, as the owner, something that names `walls`, and waits until its box is told it.
async fn name_it(rig: &Rig, yard: &str, body: &str) {
    let mark = rig.mark();
    let said = rig.send(&format!("/api/channels/{yard}/messages"), json!({ "body": body })).await;
    told(rig, mark, said["id"].as_str().unwrap()).await;
}

/// Waits for the box of `walls` to be told of `about` after `mark`.
async fn told(rig: &Rig, mark: u64, about: &str) {
    let about = about.to_string();
    let mut follow = rig.follow_after(mark, "inbox.told");
    crate::soon(&format!("walls to be told of {about}"), async {
        loop {
            let event = follow.next().await.unwrap();
            if event.data["owner"] == "agent:walls" && event.data["about"] == about.as_str() {
                return;
            }
        }
    })
    .await;
}

/// Every `agent.slot.updated` there has been that said what `walls` hears: what it said.
async fn said_hears(rig: &Rig) -> Vec<Value> {
    let query =
        journal::EventQuery { topics: "agent.slot.updated".into(), limit: 1000, ..Default::default() };
    let updated = rig.said(query).await;
    updated.iter().filter(|event| event.data.get("hears").is_some()).map(|event| event.data.clone()).collect()
}

fn strings(kinds: &[&str]) -> Vec<String> {
    kinds.iter().map(|kind| kind.to_string()).collect()
}

#[tokio::test]
async fn an_external_agent_is_delivered_only_the_kinds_its_slot_hears_and_its_box_keeps_every_line() {
    let rig = Rig::new().await;
    let yard = shop(&rig).await;
    let walls = joined(&rig, READS).await;
    // Unsaid, it hears every kind: what names it, and a card given to it.
    assert_eq!(listed(&rig, "walls").await["hears"], json!([]));
    name_it(&rig, &yard, "@walls hang the gate").await;
    let card = rig.send("/api/board/shop/items", json!({ "title": "Oil the latch" })).await;
    let card = card["id"].as_str().unwrap().to_string();
    let mark = rig.mark();
    let give = Some(json!({ "assignee": "agent:walls" }));
    let (status, given) =
        rig.call(Method::PATCH, &format!("/api/board/items/{card}"), Some(&rig.token), give).await;
    assert_eq!(status, StatusCode::OK, "{given}");
    told(&rig, mark, &card).await;
    assert_eq!(kinds(&rig, &walls, true).await, strings(&["given", "named"]));

    // Told to hear a card given alone, in one write that says so, it is delivered that alone; its box keeps both.
    let (status, changed) = hear(&rig, &rig.token, json!(["given"])).await;
    assert_eq!((status, &changed["hears"]), (StatusCode::OK, &json!(["given"])), "{changed}");
    assert_eq!(listed(&rig, "walls").await["hears"], json!(["given"]));
    let updated = said_hears(&rig).await;
    assert_eq!(updated.len(), 1, "{updated:?}");
    assert_eq!(
        (&updated[0]["slot"], &updated[0]["hears"], &updated[0]["project"]),
        (&json!("walls"), &json!(["given"]), &json!("shop"))
    );
    assert_eq!(kinds(&rig, &walls, true).await, strings(&["given"]));
    assert_eq!(kinds(&rig, &walls, false).await, strings(&["given", "named"]));
    // From the next line told: what names it now is put in its box, and is not delivered.
    name_it(&rig, &yard, "@walls and the hinge").await;
    assert_eq!(kinds(&rig, &walls, true).await, strings(&["given"]));
    let (status, whole) = rig.call(Method::GET, "/api/inbox", Some(&walls), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!((whole["lines"].as_array().unwrap().len(), &whole["unread"]), (3, &json!(3)), "{whole}");

    // Said in any order and more than once, the kinds are kept once each, in the order the kinds are listed.
    let (status, changed) = hear(&rig, &rig.token, json!(["given", "named", "given"])).await;
    assert_eq!((status, &changed["hears"]), (StatusCode::OK, &json!(["named", "given"])), "{changed}");
    assert_eq!(kinds(&rig, &walls, true).await, strings(&["named", "given", "named"]));
    // And none said is every kind again.
    let (status, changed) = hear(&rig, &rig.token, json!([])).await;
    assert_eq!((status, &changed["hears"]), (StatusCode::OK, &json!([])), "{changed}");
    assert_eq!(kinds(&rig, &walls, true).await, kinds(&rig, &walls, false).await);
    assert_eq!(said_hears(&rig).await.len(), 3);
    // A person's box is delivered whole.
    assert_eq!(kinds(&rig, &rig.token, true).await, kinds(&rig, &rig.token, false).await);
}

#[tokio::test]
async fn an_agent_may_not_change_what_it_hears_and_whoever_may_change_agents_may() {
    let rig = Rig::new().await;
    shop(&rig).await;
    // Even holding what changes agents, it does not change its own slot.
    let walls = joined(&rig, &["inbox", "agents"]).await;
    let (status, refused) = hear(&rig, &walls, json!(["named"])).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("cannot change its own slot"), "{refused}");
    // Nor does whoever may only see agents.
    let reads = key(&rig, &["agents:read"]).await;
    let (status, refused) = hear(&rig, &reads, json!(["named"])).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("needs `agents:write`"), "{refused}");
    assert_eq!(listed(&rig, "walls").await["hears"], json!([]));
    assert!(said_hears(&rig).await.is_empty());

    // Whoever may change agents does, and that is so from then.
    let changes = key(&rig, &["agents"]).await;
    let (status, changed) = hear(&rig, &changes, json!(["named"])).await;
    assert_eq!((status, &changed["hears"]), (StatusCode::OK, &json!(["named"])), "{changed}");
    assert_eq!(listed(&rig, "walls").await["hears"], json!(["named"]));
    // It is the row's alone: what it holds changed, and it invited again, it hears what it heard.
    let more = json!({ "scopes": ["inbox", "agents", "board:read"] });
    let (status, given) = rig.call(Method::PATCH, "/api/agents/walls", Some(&rig.token), Some(more)).await;
    assert_eq!((status, &given["hears"]), (StatusCode::OK, &json!(["named"])), "{given}");
    let again = json!({ "name": "walls" });
    let (status, invited) = rig.call(Method::POST, "/api/agent/invite", Some(&rig.token), Some(again)).await;
    assert_eq!((status, &invited["agent"]["hears"]), (StatusCode::OK, &json!(["named"])), "{invited}");
    assert_eq!(listed(&rig, "walls").await["hears"], json!(["named"]));
}

#[tokio::test]
async fn a_kind_that_is_no_kind_of_line_is_refused_with_the_kinds_there_are() {
    let rig = Rig::new().await;
    shop(&rig).await;
    joined(&rig, READS).await;
    let kinds =
        "The kinds are `named`, `message`, `commented`, `told`, `given`, `decided`, `followed`, `following`";
    for (hears, word) in [(json!(["named", "bell"]), "bell"), (json!(["notice"]), "notice")] {
        let (status, refused) = hear(&rig, &rig.token, hears).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
        let refused = said(&refused);
        assert!(refused.starts_with(&format!("`{word}` is no kind of line an agent is told")), "{refused}");
        assert!(refused.contains(kinds), "{refused}");
    }
    // Nor is anything but a list of kinds taken, and nothing beside what may be changed here.
    let (status, refused) = hear(&rig, &rig.token, json!("named")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(said(&refused).contains(kinds.trim_start_matches("The kinds are ")), "{refused}");
    let beside = Some(json!({ "hears": ["named"], "model": "any" }));
    let (status, refused) = rig.call(Method::PATCH, "/api/agents/walls", Some(&rig.token), beside).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    // Nothing was changed, and nothing said it was.
    assert_eq!(listed(&rig, "walls").await["hears"], json!([]));
    assert!(said_hears(&rig).await.is_empty());
}

#[tokio::test]
async fn hears_is_refused_for_an_agent_the_factory_starts() {
    let rig = Rig::new().await;
    shop(&rig).await;
    rig.send("/api/agents", json!({ "name": "builder", "project": "shop" })).await;
    let builder = listed(&rig, "builder").await;
    let path = "/api/agents/builder";
    let (status, refused) =
        rig.call(Method::PATCH, path, Some(&rig.token), Some(json!({ "hears": ["named"] }))).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(said(&refused).starts_with("`builder` is an agent this factory starts"), "{refused}");
    // Said beside what it holds, nothing of it is changed.
    let both = json!({ "hears": ["named"], "scopes": ["board:read"] });
    let (status, refused) = rig.call(Method::PATCH, path, Some(&rig.token), Some(both)).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    let now = listed(&rig, "builder").await;
    assert_eq!((&now["scopes"], &now["hears"]), (&builder["scopes"], &json!([])), "{now}");
    assert!(said_hears(&rig).await.is_empty());
}
