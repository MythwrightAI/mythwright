//! A project added through the API that says nothing of what it starts
//! with (card 1358): set up as `project create` and the client set one up,
//! with the factory's default setup, which its owner changes; and asked
//! for nothing, the project alone. Either way the answer says what it was
//! given.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// The names of what the factory's default starts a project with, where it is on, as `/api/meta` hands them out.
async fn usual(rig: &Rig) -> Vec<String> {
    let starts = rig.read("/api/meta").await["project_starts"].clone();
    starts
        .as_array()
        .unwrap()
        .iter()
        .filter(|start| start["on"] == true)
        .map(|start| start["name"].as_str().unwrap().to_string())
        .collect()
}

/// What an answer says it was given, by name.
fn given(made: &Value) -> Vec<String> {
    let mut names: Vec<String> = made["set_up"]
        .as_object()
        .unwrap_or_else(|| panic!("the answer says what was set up: {made}"))
        .iter()
        .filter(|(_, instance)| instance.is_string())
        .map(|(name, _)| name.clone())
        .collect();
    names.sort();
    names
}

#[tokio::test]
async fn a_project_added_saying_nothing_of_its_setup_starts_as_project_create_starts_one_and_says_what_it_was_given()
 {
    let rig = Rig::new().await;
    let made = rig.send("/api/projects", json!({ "name": "Shop" })).await;
    let mut usual = usual(&rig).await;
    usual.sort();
    assert_eq!(given(&made), usual, "{made}");
    for name in ["board", "fleet", "docs"] {
        assert!(made["set_up"][name].is_string(), "given its {name}: {made}");
    }
    assert!(made["set_up"]["left"].is_null(), "nothing was left out: {made}");
    let board = rig.read("/api/board/shop").await;
    assert!(board["columns"].as_array().is_some_and(|columns| !columns.is_empty()), "{board}");
    // Asked the same as `project create` asks (`true`), it is the same project.
    let asked = rig.send("/api/projects", json!({ "name": "Till", "set_up": true })).await;
    assert_eq!(given(&asked), given(&made), "{asked}");

    // What saying nothing comes to is the factory's default setup, which its owner changes, and no constant.
    let default = json!({ "rows": [{ "name": "board", "blueprint": "std/board" }] });
    let (status, kept) = rig.call(Method::PUT, "/api/setups/default", Some(&rig.token), Some(default)).await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    let made = rig.send("/api/projects", json!({ "name": "Yard", "set_up": null })).await;
    assert_eq!(given(&made), ["board"], "{made}");
}

#[tokio::test]
async fn a_project_added_with_nothing_asked_is_alone_and_says_it_was_given_nothing() {
    let rig = Rig::new().await;
    // An empty list: every row turned down, its first documents too.
    let empty = rig.send("/api/projects", json!({ "name": "Shop", "set_up": [] })).await;
    assert_eq!(empty["set_up"], json!({}), "{empty}");
    // `false`: the project alone, with the two documents a project was always made with.
    let alone = rig.send("/api/projects", json!({ "name": "Depot", "set_up": false })).await;
    assert_eq!(alone["set_up"], json!({}), "{alone}");
    for (project, documents) in [("shop", false), ("depot", true)] {
        let board = rig.get(&format!("/api/board/{project}")).await.1;
        assert!(board["columns"].as_array().is_none_or(Vec::is_empty), "{project} has no board: {board}");
        let tree = rig.read(&format!("/api/projects/{project}/tree")).await;
        let has = tree["entries"].as_array().unwrap().iter().any(|entry| entry["path"] == "docs/overview.md");
        assert_eq!(has, documents, "{project}: {tree}");
    }
    let live = rig.read("/api/processes?live=true&project=shop").await;
    assert_eq!(crate::but_conductors(&live["instances"]), json!([]), "{live}");
}
