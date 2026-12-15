//! A project removed whole (card 1463): what goes is said first; on yes what runs for it is stopped, its agents are
//! taken away, its channels are archived and the project goes into the Trash, from where it is given back as one,
//! its channel back and its fleet started again. It takes `projects:remove`, which the owner holds and may give.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// What runs for `project`, but what the factory runs for every project, by blueprint without its version.
async fn running(rig: &Rig, project: &str) -> Vec<String> {
    let live = rig.read(&format!("/api/processes?live=true&project={project}")).await;
    let mut names: Vec<String> = crate::but_conductors(&live["instances"])
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["parent"].is_null())
        .map(|one| kernel::text::unversioned(one["blueprint"].as_str().unwrap()).to_string())
        .collect();
    names.sort();
    names
}

/// The agents of `project`, by name.
async fn agents(rig: &Rig, project: &str) -> Vec<String> {
    let slots = rig.read("/api/agents").await;
    let mut names: Vec<String> = slots["agents"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["project"] == project)
        .map(|one| one["name"].as_str().unwrap().to_string())
        .collect();
    names.sort();
    names
}

/// Whether the channel `name` is archived, and whether it is there at all.
async fn archived(rig: &Rig, name: &str) -> Option<bool> {
    let listed = rig.read("/api/channels").await;
    let all = listed["channels"].as_array().cloned().unwrap_or_default();
    all.iter().find(|one| one["name"] == name).map(|one| !one["archived"].is_null())
}

#[tokio::test]
async fn a_project_removed_whole_stops_what_it_runs_takes_its_agents_and_archives_its_channel_and_comes_back_as_one()
 {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": true })).await;
    assert_eq!(running(&rig, "shop").await, ["std/board", "std/docs", "std/fleet"]);
    let agents_before = agents(&rig, "shop").await;
    assert!(!agents_before.is_empty());

    // What goes is said first, and nothing goes for saying it.
    let going = rig.read("/api/projects/shop/remove").await;
    let said = |key: &str, field: &str| -> Vec<String> {
        let mut all: Vec<String> = going[key]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|one| one.as_str().or(one[field].as_str()).map(str::to_string))
            .collect();
        all.sort();
        all
    };
    assert_eq!(said("agents", ""), agents_before, "{going}");
    assert_eq!(said("channels", "name"), ["shop"], "{going}");
    assert!(said("tables", "").contains(&"board".to_string()), "{going}");
    assert_eq!(running(&rig, "shop").await.len(), 3);

    let removed = rig.send("/api/projects/shop/remove", json!({})).await;
    let trash = removed["trash"].as_str().unwrap_or_else(|| panic!("into the Trash: {removed}")).to_string();
    assert!(removed["removed"]["left"].as_array().is_some_and(Vec::is_empty), "{removed}");
    let listed = rig.read("/api/projects").await;
    assert!(listed["projects"].as_array().unwrap().iter().all(|one| one["id"] != "shop"), "{listed}");
    let live = rig.read("/api/processes?live=true&project=shop").await;
    assert_eq!(crate::but_conductors(&live["instances"]), json!([]), "nothing of it runs");
    assert_eq!(agents(&rig, "shop").await, Vec::<String>::new());
    assert_eq!(archived(&rig, "shop").await, Some(true));

    // Given back as one: the project, its board and its channel, and its fleet started again with its agents.
    let back = rig.send(&format!("/api/trash/{trash}/restore"), json!({})).await;
    assert!(back["left"].is_null(), "{back}");
    assert_eq!(rig.read("/api/projects/shop").await["id"], "shop");
    assert_eq!(archived(&rig, "shop").await, Some(false));
    assert_eq!(running(&rig, "shop").await, ["std/board", "std/docs", "std/fleet"]);
    let up = rig.read("/api/board/shop").await;
    assert!(up["columns"].is_array(), "{up}");
    crate::soon("its fleet to bring its agents up again", async {
        loop {
            let mark = rig.mark();
            if agents(&rig, "shop").await == agents_before {
                return;
            }
            rig.event("agent.slot.*", |event| event.seq > mark).await;
        }
    })
    .await;
}

#[tokio::test]
async fn removing_a_project_takes_projects_remove_which_a_key_may_be_given() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Yard", "set_up": false })).await;
    let without = crate::kept::key(&rig, &rig.token, &["projects:write", "projects:read"]).await;
    let (status, refused) =
        rig.call(Method::POST, "/api/projects/yard/remove", Some(&without), Some(json!({}))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(refused.to_string().contains("projects:remove"), "{refused}");
    let with = crate::kept::key(&rig, &rig.token, &["projects:remove", "projects:read"]).await;
    let (status, removed) =
        rig.call(Method::POST, "/api/projects/yard/remove", Some(&with), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{removed}");
    let listed: Value = rig.read("/api/projects").await;
    assert!(listed["projects"].as_array().unwrap().iter().all(|one| one["id"] != "yard"), "{listed}");
}
