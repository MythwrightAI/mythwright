//! Which blueprints an agent's slot activates, set and seen wherever an
//! agent is set up (card 1204, decision 0026): by hand at
//! `POST /api/agents`, in a fleet's row of `agents` (which `std/role`
//! hands to `std/agent`), and listed with each agent, with what that comes
//! to and what of it runs now. What it may name is held where it is said.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{change, rig as fleet_rig, row, shop};
use crate::held::{key, said};

const USUAL: &str = "std/agent-reactions";

/// A blueprint of the owner's that an agent may activate: it hears its agent's turns begin, and does nothing.
const NOTED: &str = r#"
var meta = {
  name: "noted", takes: [{ name: "slot", kind: "text" }], ends: ["on"],
  hears: [{ name: "begun", on: "agent.turn.started", scope: "fleet", where: { slot: "${params.slot}" } }],
  cases: [{ name: "it waits", view: { about: { slot: "maker" }, done: [] }, answer: { end: "on" } }],
};
function next(view) { return { end: "on" }; }
"#;

/// What `name` activates as the list of agents says it.
async fn activates(rig: &Rig, name: &str) -> Value {
    let all = rig.read("/api/agents").await;
    let found = all["agents"].as_array().unwrap().iter().find(|agent| agent["name"] == name);
    found.unwrap_or_else(|| panic!("no agent {name}: {all}"))["activates"].clone()
}

/// The blueprints running for `name` now, by name, sorted.
fn running(activates: &Value) -> Vec<String> {
    let all = activates["running"].as_array().unwrap_or_else(|| panic!("{activates}")).iter();
    let mut names: Vec<String> = all.map(|one| one["blueprint"].as_str().unwrap().to_string()).collect();
    names.sort();
    names
}

/// `maker`, added or said again with `activates`: how it went.
async fn maker(rig: &Rig, activates: Value) -> (StatusCode, Value) {
    let asked = json!({ "name": "maker", "adapter": "builtin", "params": { "activates": activates } });
    rig.call(Method::POST, "/api/agents", Some(&rig.token), Some(asked)).await
}

#[tokio::test]
async fn what_an_agent_added_by_hand_activates_is_said_as_it_is_added_and_changed_and_listed_with_what_runs()
{
    let rig = Rig::new().await;
    let (status, loaded) = rig
        .call(
            Method::POST,
            "/api/blueprints",
            Some(&rig.token),
            Some(json!({ "source": NOTED, "file": "noted.js" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{loaded}");
    // Nothing: said so, and nothing runs for it.
    let (status, made) = maker(&rig, json!(["none"])).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    assert_eq!(made["activates"], json!({ "said": ["none"], "blueprints": [], "running": [] }), "{made}");
    assert_eq!(activates(&rig, "maker").await["blueprints"], json!([]));
    // What `usual` is, each with what it is for.
    let all = rig.read("/api/agents").await;
    assert_eq!(all["activates_usual"][0]["name"], USUAL, "{all}");
    assert!(all["activates_usual"][0]["description"].as_str().unwrap().contains("reactions"), "{all}");

    // The usual and one of the owner's beside it, then that one in the usual's place.
    let (status, made) = maker(&rig, json!(["usual", "noted"])).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    assert_eq!(made["activates"]["blueprints"], json!([USUAL, "noted"]), "{made}");
    assert_eq!(running(&activates(&rig, "maker").await), ["noted", USUAL]);
    let (status, made) = maker(&rig, json!(["noted"])).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    assert_eq!(running(&made["activates"]), ["noted"]);
    // Said as nothing, it is the usual.
    let (status, made) = maker(&rig, json!([])).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    assert_eq!(
        (&made["activates"]["said"], running(&made["activates"])),
        (&json!([]), vec![USUAL.to_string()])
    );

    // What could not be activated is refused before anything of the agent changes.
    for (asked, why) in [
        (json!(["none", "usual"]), "say `none` alone for nothing"),
        (json!(["nothing-such"]), "`activates` names `nothing-such`, which is no blueprint here"),
    ] {
        let (status, refused) = maker(&rig, asked).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
        assert!(said(&refused).contains(why), "{refused}");
    }
    assert_eq!(running(&activates(&rig, "maker").await), [USUAL]);
}

#[tokio::test]
async fn a_fleets_row_says_what_its_agents_activate_and_naming_any_takes_applying_blueprints() {
    let (rig, _) = fleet_rig().await;
    let agents = json!([
        { "title": "worker", "role": "worker", "adapter": "writer", "activates": ["none"] },
        { "title": "reviewer", "role": "reviewer", "adapter": "critic", "permission": "read" },
    ]);
    shop(&rig, json!({ "agents": agents })).await;
    // Handed by its role to each agent it brings up.
    let worker = activates(&rig, "shop-worker-1").await;
    assert_eq!((&worker["said"], running(&worker)), (&json!(["none"]), Vec::<String>::new()), "{worker}");
    assert_eq!(running(&activates(&rig, "shop-reviewer-1").await), [USUAL]);
    // Changed in its row while the fleet runs.
    change(&rig, "agents", "worker", json!({ "activates": [] })).await;
    assert_eq!(running(&activates(&rig, "shop-worker-1").await), [USUAL]);
    change(&rig, "agents", "worker", json!({ "activates": ["none"] })).await;
    assert_eq!(running(&activates(&rig, "shop-worker-1").await), Vec::<String>::new());

    // Not by hand: the row says it.
    let asked = json!({ "name": "shop-worker-1", "params": { "activates": ["usual"] } });
    let (status, refused) = rig.call(Method::POST, "/api/agents", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(said(&refused).contains("in `activates` of its project's `agents` table"), "{refused}");

    // Whoever may change the team and may not apply blueprints names none there: the fleet would apply it as its owner.
    let holds: Vec<&str> = kernel::principal::AGENT_SCOPES.iter().copied().chain(["agents"]).collect();
    let narrow = key(&rig, &holds).await;
    let worker_row = row(&rig, "agents", "worker").await;
    let body = json!({ "fields": { "activates": ["usual"] } });
    let (status, refused) =
        rig.call(Method::PATCH, &format!("/api/records/{worker_row}"), Some(&narrow), Some(body)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(
        said(&refused).contains(
            "writing `usual` into `activates` of `agents`: narrow is not allowed to do this (needs \
             `blueprints:run`)"
        ),
        "{refused}"
    );
}
