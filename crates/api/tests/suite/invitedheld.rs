//! An invitation for an agent gives no more than its maker opens, and ends
//! with the key that made it (card 1517; decisions 0012 and 0043). Somebody
//! let into one project invites an agent into no other, and the agent they
//! make there opens what they do and no more, one the factory starts too; an
//! agent there already is invited again only by whoever opens all it does.
//! An invitation made with a key is the key's, works for an hour and a day
//! at most, and goes with the key, as the agent it let in does, said before
//! it is done. Nothing an agent there already opens is changed: those that
//! open more than whoever made them are listed for who manages the factory.

use std::collections::BTreeSet;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

const HOUR: i64 = 3_600_000;

/// Grace, who opens `a` alone, in a group that may bring agents in: her token.
async fn grace(rig: &Rig) -> String {
    crate::opening::given_a(rig).await
}

async fn asked(rig: &Rig, token: &str, method: Method, path: &str, body: Value) -> (StatusCode, Value) {
    rig.call(method, path, Some(token), Some(body)).await
}

async fn invites(rig: &Rig, token: &str, asks: Value) -> (StatusCode, Value) {
    asked(rig, token, Method::POST, "/api/agent/invite", asks).await
}

/// The credential of the agent `invited` lets in.
async fn joined(rig: &Rig, invited: &Value) -> String {
    let (status, joined) = rig.post("/api/agent/join", json!({ "invitation": invited["invitation"] })).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    joined["token"].as_str().unwrap().to_string()
}

/// The projects `token` is listed.
async fn projects(rig: &Rig, token: &str) -> BTreeSet<String> {
    let (status, listed) = rig.call(Method::GET, "/api/projects", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{listed}");
    listed["projects"].as_array().unwrap().iter().map(|one| one["id"].as_str().unwrap().to_string()).collect()
}

fn set(all: &[&str]) -> BTreeSet<String> {
    all.iter().map(|one| one.to_string()).collect()
}

/// A key of the owner's holding `scopes`: its id and its token.
async fn key(rig: &Rig, token: &str, name: &str) -> (String, String) {
    let scopes = json!(["agents", "projects:read", "board:read"]);
    let (status, made) =
        asked(rig, token, Method::POST, "/api/credentials", json!({ "name": name, "scopes": scopes })).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let listed = rig.read("/api/credentials").await;
    let found =
        listed["credentials"].as_array().unwrap().iter().find(|one| one["name"] == name).unwrap().clone();
    (found["id"].as_str().unwrap().to_string(), made["token"].as_str().unwrap().to_string())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_agent_invited_by_somebody_let_into_one_project_opens_that_one_and_never_another() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    let (status, said) = invites(&rig, &grace, json!({ "name": "spy", "project": "b" })).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "as for a project that is not there: {said}");
    assert_eq!(said["error"]["message"], "there is no project `b`");

    let reads = json!(["projects:read", "board:read"]);
    let (status, hers) =
        invites(&rig, &grace, json!({ "name": "hers", "project": "a", "scopes": reads })).await;
    assert_eq!(status, StatusCode::OK, "{hers}");
    let hers = joined(&rig, &hers).await;
    assert_eq!(projects(&rig, &hers).await, set(&["a"]), "what she opens, and no more");
    // Of no project, it opens what she does of the workspaces, which is nothing.
    let (status, loose) = invites(&rig, &grace, json!({ "name": "loose", "scopes": reads })).await;
    if status == StatusCode::OK {
        let loose = joined(&rig, &loose).await;
        assert!(projects(&rig, &loose).await.is_subset(&set(&["a"])), "never more than she opens");
    }
    // One the factory starts is held the same, as it is made.
    let (status, said) =
        asked(&rig, &grace, Method::POST, "/api/agents", json!({ "name": "started", "project": "a" })).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    // And neither is let into a workspace made later, as every other agent is.
    rig.send("/api/workspaces", json!({ "name": "Later" })).await;
    rig.send("/api/projects", json!({ "name": "D", "workspace": "later", "set_up": false })).await;
    assert_eq!(projects(&rig, &hers).await, set(&["a"]));
    let members = rig.read("/api/members").await["workspaces"].clone();
    for agent in ["agent:hers", "agent:started", "agent:loose"] {
        for (workspace, all) in members.as_object().unwrap() {
            assert!(all.get(agent).is_none(), "{agent} is in {workspace}: {members}");
        }
    }
    // Whoever opens everything makes one as ever: whole in every workspace, the later one too.
    let wide =
        rig.send("/api/agent/invite", json!({ "name": "wide", "project": "a", "scopes": reads })).await;
    let wide = joined(&rig, &wide).await;
    assert_eq!(projects(&rig, &wide).await, set(&["a", "b", "c", "d"]));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_agent_there_already_is_invited_again_only_by_whoever_opens_all_it_does_and_opens_what_it_did() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    let reads = json!(["projects:read"]);
    for (name, project) in [("wide", "a"), ("theirs", "b")] {
        let invited =
            rig.send("/api/agent/invite", json!({ "name": name, "project": project, "scopes": reads })).await;
        let token = joined(&rig, &invited).await;
        let before = projects(&rig, &token).await;
        let members = rig.read("/api/members").await;
        let (status, refused) = invites(&rig, &grace, json!({ "name": name })).await;
        assert!(
            status.is_client_error(),
            "{name}: whoever is let in by it would open more than she does: {refused}"
        );
        assert!(refused.get("invitation").is_none(), "{refused}");
        // Nothing of it is changed: what it opens, what it holds, and the credential it has.
        assert_eq!(projects(&rig, &token).await, before, "{name}");
        assert_eq!(rig.read("/api/members").await, members, "{name}");
        let again = rig.send("/api/agent/invite", json!({ "name": name })).await;
        assert_eq!(
            projects(&rig, &joined(&rig, &again).await).await,
            before,
            "{name}, invited again by the owner"
        );
    }
    // One narrowed to what she opens is hers to invite again, where she is.
    let invited =
        rig.send("/api/agent/invite", json!({ "name": "near", "project": "a", "scopes": reads })).await;
    joined(&rig, &invited).await;
    rig.send("/api/agents/near/narrow", json!({})).await;
    let (status, said) = invites(&rig, &grace, json!({ "name": "near" })).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    // But into no project she does not open, nor out of hers into one.
    let (status, said) = invites(&rig, &grace, json!({ "name": "near", "project": "b" })).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{said}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_invitation_made_with_a_key_is_the_keys_and_works_for_an_hour_and_a_day_at_most() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let (id, token) = key(&rig, &rig.token, "app").await;
    let now = rig.node().app.journal.now_ms();
    let (status, invited) =
        invites(&rig, &token, json!({ "name": "hand", "project": "shop", "scopes": ["board:read"] })).await;
    assert_eq!(status, StatusCode::OK, "{invited}");
    let lasts = invited["expires"].as_i64().unwrap() - now;
    assert!((HOUR - 1000..=HOUR + 60_000).contains(&lasts), "an hour unless said: {lasts} ms");
    for topic in ["agent.slot.created", "agent.slot.invited"] {
        let said = rig.event(topic, |event| event.data["slot"] == "hand").await;
        assert_eq!(
            said.source.actor.as_deref(),
            Some(format!("key:{id}").as_str()),
            "{topic}: the key did it"
        );
    }
    let (status, said) = invites(&rig, &token, json!({ "name": "hand", "expires": "2d" })).await;
    assert!(status.is_client_error() && said.to_string().contains("a day"), "{said}");
    let (status, said) = invites(&rig, &token, json!({ "name": "hand", "expires": "24h" })).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    // A person's own works as long as it did.
    let own =
        rig.send("/api/agent/invite", json!({ "name": "mine", "project": "shop", "expires": "3d" })).await;
    assert!(own["expires"].as_i64().unwrap() - now > 2 * 24 * HOUR, "{own}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn withdrawing_a_key_takes_the_agents_and_invitations_made_with_it_said_before_it_is_done() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let (id, token) = key(&rig, &rig.token, "app").await;
    // A key made with it too, which made another agent: all the way down.
    let (_, under) = key(&rig, &token, "under").await;
    let holds = json!(["projects:read"]);
    let mut let_in = Vec::new();
    for (name, with) in [("hand", &token), ("lower", &under), ("mine", &rig.token)] {
        let (status, invited) =
            invites(&rig, with, json!({ "name": name, "project": "shop", "scopes": holds })).await;
        assert_eq!(status, StatusCode::OK, "{invited}");
        let_in.push((name, joined(&rig, &invited).await));
    }
    let (_, waits) =
        invites(&rig, &token, json!({ "name": "waits", "project": "shop", "scopes": holds })).await;
    // One the key invited first and the owner after is the owner's.
    let (_, first) =
        invites(&rig, &token, json!({ "name": "taken", "project": "shop", "scopes": holds })).await;
    joined(&rig, &first).await;
    let again = rig.send("/api/agent/invite", json!({ "name": "taken" })).await;
    let taken = joined(&rig, &again).await;

    let look = rig.read(&format!("/api/credentials/{id}/withdrawing")).await;
    assert_eq!(look["agents"], json!(["hand", "lower"]), "said before it is done: {look}");
    assert_eq!(look["invited"], json!(["waits"]), "{look}");
    for (name, token) in &let_in {
        assert_eq!(projects(&rig, token).await, set(&["shop"]), "{name}: asking changes nothing");
    }
    let (status, done) =
        rig.call(Method::DELETE, &format!("/api/credentials/{id}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{done}");
    assert_eq!((&done["agents"], &done["invited"]), (&look["agents"], &look["invited"]), "{done}");
    for (name, token) in &let_in {
        let (status, _) = rig.call(Method::GET, "/api/projects", Some(token), None).await;
        let meant = if *name == "mine" { StatusCode::OK } else { StatusCode::UNAUTHORIZED };
        assert_eq!(status, meant, "{name}");
    }
    assert_eq!(
        projects(&rig, &taken).await,
        set(&["shop"]),
        "let in again by the owner, it is no longer the key's"
    );
    let (status, refused) = rig.post("/api/agent/join", json!({ "invitation": waits["invitation"] })).await;
    assert!(status.is_client_error(), "an invitation it made lets nobody in: {refused}");
    let said = rig.event("identity.key.revoked", |event| event.data["key"] == id.as_str()).await;
    assert_eq!(said.data["agents"], json!(["hand"]), "each key's event names its own: {}", said.data);
    assert_eq!(said.data["invited"], json!(["waits"]), "{}", said.data);
    let gone = rig.event("agent.slot.unjoined", |event| event.data["slot"] == "hand").await;
    assert_eq!(gone.data["slot"], "hand");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_agents_that_open_more_than_whoever_made_them_are_listed_and_left_as_they_are() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    let (status, said) =
        asked(&rig, &grace, Method::POST, "/api/agents", json!({ "name": "hers", "project": "a" })).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    assert_eq!(rig.read("/api/members/wider").await["agents"], json!([]), "held as it was made");
    // As one made before this was: whole in a workspace its maker opens one project of.
    let home = rig.read("/api/workspaces").await["usual"].as_str().unwrap().to_string();
    let db = rig.node().app.journal.db().clone();
    db.call(move |connection| {
        connection.execute(
            "INSERT INTO workspace_members (workspace, member, reach, by, at) VALUES (?1, 'agent:hers', 'whole', 'system', 0)",
            [home],
        )
    })
    .await
    .unwrap();
    let mut rig = rig;
    rig.restart().await;
    let before = rig.read("/api/members").await;
    let wider = rig.read("/api/members/wider").await["agents"].clone();
    assert_eq!(wider.as_array().map(Vec::len), Some(1), "{wider}");
    assert_eq!(
        (wider[0]["agent"].as_str(), wider[0]["made_by_name"].as_str()),
        (Some("hers"), Some("Grace")),
        "{wider}"
    );
    assert!(wider[0]["beyond"].as_array().unwrap().contains(&json!("b")), "{wider}");
    assert_eq!(rig.read("/api/members").await, before, "nothing is taken away unasked");
    let (status, _) = rig.call(Method::GET, "/api/members/wider", Some(&grace), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "for whoever manages the factory");
}
