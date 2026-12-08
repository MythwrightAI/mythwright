//! Groups chosen at the door (card 1065): an agent added, or a person
//! invited, put in groups as they come in; asked of whoever adds or
//! invites as putting somebody in a group is, before anything is made; and
//! an invitation's groups joined as it is accepted, but for one that holds
//! more by then than whoever invited was asked to hold.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::held::said;
use crate::kept::person;

/// The credential an agent's program reads each time it asks the factory anything.
fn token_of(rig: &Rig, agent: &str) -> String {
    std::fs::read_to_string(rig.dir.join(format!("data/slots/{agent}/token"))).unwrap().trim().to_string()
}

/// What `token` holds as things stand, as the daemon says it.
async fn holds(rig: &Rig, token: &str) -> Vec<String> {
    let (status, me) = rig.call(Method::GET, "/api/me", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{me}");
    me["principal"]["scopes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one.as_str().unwrap().to_string())
        .collect()
}

/// Who is in the group called `name`, as the daemon lists it.
async fn members(rig: &Rig, name: &str) -> Value {
    let listed = rig.read("/api/groups").await;
    let found = listed["groups"].as_array().unwrap().iter().find(|one| one["name"] == name).cloned();
    found.unwrap_or_else(|| panic!("{listed}"))["members"].clone()
}

#[tokio::test]
async fn an_agent_added_in_groups_holds_what_they_give_and_nothing_of_its_own() {
    let rig = Rig::new().await;
    rig.send("/api/groups", json!({ "name": "Reviewers", "holds": ["environments:secrets", "search"] }))
        .await;
    rig.send("/api/groups", json!({ "name": "deploys", "holds": ["environments"] })).await;

    let body = json!({ "name": "checker", "groups": ["reviewers", "deploys", "Reviewers"] });
    let added = rig.send("/api/agents", body).await;
    assert_eq!(added["scopes"], json!([]), "nothing of its own unless more is chosen: {added}");
    assert_eq!(members(&rig, "Reviewers").await, json!(["agent:checker"]));
    assert_eq!(members(&rig, "deploys").await, json!(["agent:checker"]));
    let held = holds(&rig, &token_of(&rig, "checker")).await;
    for scope in ["environments:secrets", "search", "environments"] {
        assert!(held.contains(&scope.to_string()), "{scope}: {held:?}");
    }
    let joined = rig.event("identity.group.joined", |event| event.data["member"] == "agent:checker").await;
    assert!(joined.data["name"] == "Reviewers" || joined.data["name"] == "deploys", "{:?}", joined.data);

    // Beside what is chosen of its own, and said again, it stays in each once.
    let body = json!({ "name": "checker", "scopes": ["board:read"], "groups": ["deploys"] });
    let again = rig.send("/api/agents", body).await;
    assert_eq!(again["scopes"], json!(["board:read"]), "{again}");
    assert_eq!(members(&rig, "deploys").await, json!(["agent:checker"]));

    // A group that is not there is refused, and nothing is made.
    let body = json!({ "name": "nobody-made", "groups": ["no-such-group"] });
    let (status, refused) = rig.call(Method::POST, "/api/agents", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
    let listed = rig.read("/api/agents").await;
    assert!(!listed.to_string().contains("nobody-made"), "{listed}");
}

#[tokio::test]
async fn a_door_refuses_a_group_whoever_asks_does_not_hold_all_of_and_makes_nothing() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    rig.send("/api/groups", json!({ "name": "deploys", "holds": ["environments:secrets"] })).await;
    rig.send("/api/groups", json!({ "name": "readers", "holds": ["search"] })).await;
    // Grace manages the factory, adds agents and hands power on, elevated; she does not hold the secrets.
    let grace = person(&rig, "Grace").await;
    let id = grace.actor.trim_start_matches("user:");
    for scope in ["admin", "agents", "elevated:grant", "search"] {
        let at = format!("/api/accounts/{id}/given/{scope}");
        let (status, given) = rig.call(Method::PUT, &at, Some(&rig.token), None).await;
        assert_eq!(status, StatusCode::OK, "{scope}: {given}");
    }

    // Not elevated, she is asked to confirm it is her first; nothing is made.
    let body = json!({ "name": "helper", "groups": ["readers"] });
    let (status, refused) = rig.call(Method::POST, "/api/agents", Some(&grace.token), Some(body)).await;
    assert_eq!(
        (status, refused["error"]["kind"].as_str()),
        (StatusCode::FORBIDDEN, Some("elevate")),
        "{refused}"
    );
    let password = json!({ "password": "correct horse" });
    let (status, elevated) =
        rig.call(Method::POST, "/api/me/elevate", Some(&grace.token), Some(password)).await;
    assert_eq!(status, StatusCode::OK, "{elevated}");

    // Elevated, a group holding what she does not is refused at either door, naming it, with nothing made.
    let body = json!({ "name": "helper", "groups": ["readers", "deploys"] });
    let (status, refused) = rig.call(Method::POST, "/api/agents", Some(&grace.token), Some(body)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("nobody gives what they do not hold"), "{refused}");
    assert!(said(&refused).contains("environments:secrets"), "{refused}");
    assert!(!rig.read("/api/agents").await.to_string().contains("\"helper\""));
    assert_eq!(members(&rig, "readers").await, json!([]));
    let invite = json!({ "groups": ["deploys"] });
    let (status, refused) = rig.call(Method::POST, "/api/invites", Some(&grace.token), Some(invite)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("nobody gives what they do not hold"), "{refused}");

    // What she holds all of, she puts a new agent in.
    let body = json!({ "name": "helper", "groups": ["readers"] });
    let (status, added) = rig.call(Method::POST, "/api/agents", Some(&grace.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{added}");
    assert_eq!(members(&rig, "readers").await, json!(["agent:helper"]));

    // Somebody who adds agents and does not manage the factory adds one in no group, as before, and in none by name.
    let nell = person(&rig, "Nell").await;
    let nell_id = nell.actor.trim_start_matches("user:");
    rig.call(Method::PUT, &format!("/api/accounts/{nell_id}/given/agents"), Some(&rig.token), None).await;
    let (status, added) =
        rig.call(Method::POST, "/api/agents", Some(&nell.token), Some(json!({ "name": "plain" }))).await;
    assert_eq!(status, StatusCode::OK, "{added}");
    let body = json!({ "name": "grouped", "groups": ["readers"] });
    let (status, refused) = rig.call(Method::POST, "/api/agents", Some(&nell.token), Some(body)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
}

#[tokio::test]
async fn an_invitation_puts_whoever_accepts_it_in_its_groups_but_one_that_holds_more_by_then() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    rig.send("/api/groups", json!({ "name": "deploys", "holds": ["environments:secrets"] })).await;
    rig.send("/api/groups", json!({ "name": "widened", "holds": ["search"] })).await;
    let asked = json!({ "email": "grace@example.com", "groups": ["deploys", "widened"] });
    let made = rig.send("/api/invites", asked).await;
    assert_eq!(made["groups"], json!(["deploys", "widened"]), "{made}");
    let code = made["code"].as_str().unwrap().to_string();
    // Nobody is in either until it is accepted.
    assert_eq!(members(&rig, "deploys").await, json!([]));
    // One comes to hold more than whoever invited was asked to hold.
    let (status, changed) = rig
        .call(
            Method::PATCH,
            "/api/groups/widened",
            Some(&rig.token),
            Some(json!({ "holds": ["search", "shell"] })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{changed}");

    let body =
        json!({ "email": "grace@example.com", "name": "Grace", "password": "correct horse", "invite": code });
    let (status, registered) = rig.call(Method::POST, "/api/auth/register", None, Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{registered}");
    let grace = format!("user:{}", registered["account"]["id"].as_str().unwrap());
    let token = registered["token"].as_str().unwrap().to_string();
    assert_eq!(members(&rig, "deploys").await, json!([grace]));
    assert_eq!(members(&rig, "widened").await, json!([]));
    let held = holds(&rig, &token).await;
    assert!(held.contains(&"environments:secrets".to_string()), "{held:?}");
    assert!(!held.contains(&"shell".to_string()), "{held:?}");
    let passed = rig.event("identity.group.passed", |event| event.data["member"] == grace).await;
    assert_eq!(passed.data["name"], "widened");
    let joined = rig.event("identity.group.joined", |event| event.data["member"] == grace).await;
    assert_eq!(joined.data["name"], "deploys");

    // Listed, what is her own is told apart from what her groups give her.
    let accounts = rig.read("/api/accounts").await;
    let hers = accounts["accounts"].as_array().unwrap().iter().find(|one| one["name"] == "Grace").unwrap();
    assert!(hers["holds"].as_array().unwrap().contains(&json!("environments:secrets")), "{hers}");
    assert!(!hers["own"].as_array().unwrap().contains(&json!("environments:secrets")), "{hers}");
}

#[tokio::test]
async fn a_template_naming_groups_puts_each_agent_made_from_it_in_them_vouched_for_by_whoever_holds_theirs() {
    let mut rig = Rig::with("api-doored-template", |config, _| {
        config.makes_owner = true;
        config.gives_workspace = true;
    })
    .await;
    rig.token = rig.node().made.as_ref().expect("the start made the owner").token.clone();
    rig.send("/api/groups", json!({ "name": "reviewers", "holds": ["search"] })).await;
    let text = "title = \"Checker\"\nproject = \"none\"\ngroups = [\"reviewers\"]\n";
    let saved = rig
        .call(Method::PUT, "/api/agent/templates/checker", Some(&rig.token), Some(json!({ "text": text })))
        .await;
    assert_eq!(saved.0, StatusCode::OK, "{}", saved.1);
    let gives = saved.1.to_string();
    assert!(
        gives.contains("holds nothing of its own") && gives.contains("in the groups reviewers"),
        "{gives}"
    );

    // In place of scopes: it holds nothing of its own, and what the group holds.
    let added = rig.send("/api/agents", json!({ "name": "checker-1", "template": "checker" })).await;
    assert_eq!(added["scopes"], json!([]), "{added}");
    assert_eq!(members(&rig, "reviewers").await, json!(["agent:checker-1"]));
    assert!(holds(&rig, &token_of(&rig, "checker-1")).await.contains(&"search".to_string()));

    // Written another way, it is vouched for only by whoever holds what its groups hold.
    let application = rig.read("/api/parts").await["application"].as_str().unwrap().to_string();
    let changed = format!("{text}says = \"Reads and finds.\"\n");
    let at = format!("/api/projects/{application}/file");
    let body = json!({ "path": "agents/checker.toml", "content": changed });
    let (status, written) = rig.call(Method::PUT, &at, Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{written}");
    let without = crate::held::key(&rig, &["admin", "agents"]).await;
    let (status, refused) =
        rig.call(Method::POST, "/api/agent/templates/checker/vouch", Some(&without), Some(json!({}))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("its group `reviewers` gives `search`"), "{refused}");
    let with = crate::held::key(&rig, &["admin", "agents", "search"]).await;
    let (status, vouched) =
        rig.call(Method::POST, "/api/agent/templates/checker/vouch", Some(&with), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{vouched}");
}
