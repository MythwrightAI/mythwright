//! A project and its setting up are one durable step (card 1416): what a
//! project added is to be given is written with its row, and a daemon
//! stopped before `std/project` was begun for it begins it as it starts,
//! as whoever added the project. A project set up whole is not set up
//! again by a start.

use reqwest::Method;
use serde_json::{Value, json};

use crate::Rig;

/// The shop's instances of `name`, live or not.
async fn of(rig: &Rig, name: &str) -> Vec<Value> {
    let all = rig.read("/api/processes?project=shop&live=false").await;
    let at = format!("{name}@");
    all["instances"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["blueprint"].as_str().is_some_and(|named| named.starts_with(&at)))
        .cloned()
        .collect()
}

/// Waits for the shop's setting up to have finished, and says how.
async fn set_up(rig: &Rig) -> Value {
    let event = rig
        .event("run.finished", |event| {
            event.data["blueprint"].as_str().is_some_and(|named| named.starts_with("std/project@"))
        })
        .await;
    event.data.clone()
}

#[tokio::test]
async fn a_project_whose_daemon_stopped_as_it_was_added_is_set_up_as_it_starts_as_whoever_added_it() {
    let mut rig = Rig::new().await;
    // Stopped as the project is said to be made, before anything sets it up.
    let journal = rig.node().app.journal.clone();
    journal.shut_after(|event| event.topic == "project.created" && event.data["project"] == "shop");
    let asked = json!({ "name": "Shop" });
    tokio::select! {
        _ = rig.call(Method::POST, "/api/projects", Some(&rig.token), Some(asked)) => {}
        () = journal.shut() => {}
    }
    rig.shut("as the project is said to be made").await;
    rig.restart().await;

    // Set up as it would have been, as Ada: its board, its fleet, its library.
    let finished = set_up(&rig).await;
    assert_eq!(finished["status"], "ok", "{finished}");
    let begun = of(&rig, "std/project").await;
    assert_eq!(begun.len(), 1, "{begun:?}");
    for name in ["std/board", "std/fleet", "std/docs"] {
        assert_eq!(of(&rig, name).await.len(), 1, "{name}");
    }
    let board = rig.read("/api/board/shop").await;
    assert!(board["columns"].as_array().is_some_and(|columns| !columns.is_empty()), "{board}");
    // Owed no more: started again, nothing is set up twice.
    rig.restart().await;
    assert_eq!(of(&rig, "std/project").await.len(), 1);
}

#[tokio::test]
async fn a_project_set_up_whole_or_asked_for_nothing_is_not_set_up_again_by_a_start() {
    let mut rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop" })).await;
    rig.send("/api/projects", json!({ "name": "Till", "set_up": false })).await;
    rig.restart().await;
    assert_eq!(of(&rig, "std/project").await.len(), 1);
    let till = rig.read("/api/processes?project=till&live=false").await;
    assert!(!till.to_string().contains("std/project@"), "{till}");
}
