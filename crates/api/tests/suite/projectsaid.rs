//! A project's making and its going are said in the write of its row
//! (card 861): a daemon stopped as either is written keeps the row and what
//! says it, or neither, so whatever hears projects made and removed (a
//! project's conductor, its repository followed, the search of its files)
//! is never left with one nobody said.

use serde_json::json;

use crate::Rig;

/// Every event on `topic` that names `project`, as the daemon keeps them, in every journal.
async fn said_of(rig: &Rig, topic: &str, project: &str) -> usize {
    let all = journal::EventQuery { topics: topic.into(), limit: 1000, ..Default::default() };
    rig.said(all).await.iter().filter(|event| event.data["project"] == project).count()
}

#[tokio::test]
async fn a_project_made_as_the_daemon_stopped_in_the_write_of_its_row_is_said_to_be_made() {
    let mut rig = Rig::new().await;
    // Stopped as its place is said, in the write of its row: before, it was said to be made only after that
    // write, and a daemon stopped there left a project nobody was told of.
    let journal = rig.node().app.journal.clone();
    journal.shut_after(|event| event.topic == "project.placed" && event.data["project"] == "shop");
    tokio::select! {
        _ = rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })) => {}
        _ = journal.shut() => {}
    }
    rig.shut("as the project is placed").await;
    rig.restart().await;

    let (_, projects) = rig.get("/api/projects").await;
    let listed = projects["projects"].as_array().unwrap().iter().any(|one| one["id"] == "shop");
    assert!(listed, "{projects}");
    assert_eq!(said_of(&rig, "project.created", "shop").await, 1, "made, and said once");
}

#[tokio::test]
async fn a_project_removed_as_the_daemon_stopped_after_the_write_of_its_row_is_said_to_be_removed() {
    let mut rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    // Stopped as it is put in the Trash, which is said once the write that takes its row away is kept: before,
    // it was said to be removed only after more than that, and a daemon stopped there left it gone unsaid.
    let journal = rig.node().app.journal.clone();
    journal.shut_after(|event| event.topic == "trash.put" && event.data["thing"] == "shop");
    tokio::select! {
        _ = rig.call(reqwest::Method::DELETE, "/api/projects/shop", Some(&rig.token), None) => {}
        _ = journal.shut() => {}
    }
    rig.shut("as the project is put in the Trash").await;
    rig.restart().await;

    let (_, projects) = rig.get("/api/projects").await;
    let listed = projects["projects"].as_array().unwrap().iter().any(|one| one["id"] == "shop");
    assert!(!listed, "{projects}");
    assert_eq!(said_of(&rig, "project.removed", "shop").await, 1, "removed, and said once");
}
