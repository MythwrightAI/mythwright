//! Where a project is drawn in the side panel (card 1476: `POST
//! /api/projects/{id}/place`, `projects::under`): under another project,
//! in a group with a name, or at the top, for everybody, with its folder
//! where it was. Never under itself or under one under it; forgotten, what
//! was under it is at the top; given another id, what was under it follows.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// Asks for `project` to be drawn as `body` says: what came back, and how.
async fn place(rig: &Rig, project: &str, body: Value) -> (StatusCode, Value) {
    rig.call(Method::POST, &format!("/api/projects/{project}/place"), Some(&rig.token), Some(body)).await
}

/// Each project as it is listed: its id, the project it is under and the group it is in.
async fn drawn(rig: &Rig) -> Vec<(String, String, String)> {
    let listed = rig.read("/api/projects").await;
    let text = |one: &Value, key: &str| one[key].as_str().unwrap_or_default().to_string();
    listed["projects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (text(one, "id"), text(one, "under"), text(one, "group")))
        .collect()
}

fn of(listed: &[(String, String, String)], id: &str) -> (String, String) {
    let one =
        listed.iter().find(|one| one.0 == id).unwrap_or_else(|| panic!("{id} is not listed: {listed:?}"));
    (one.1.clone(), one.2.clone())
}

async fn three(label: &str) -> Rig {
    let rig = Rig::owned(Rig::with(label, |_, _| {}).await).await;
    for name in ["Research", "Arena", "Replay"] {
        rig.send("/api/projects", json!({ "name": name, "set_up": false })).await;
    }
    rig
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_project_put_under_another_is_drawn_under_it_for_everybody_and_its_folder_stays_where_it_was() {
    let rig = three("placed-under").await;
    let path = rig.read("/api/projects/arena").await["path"].clone();

    let (status, placed) = place(&rig, "arena", json!({ "under": "research" })).await;
    assert_eq!(status, StatusCode::OK, "{placed}");
    assert_eq!(
        (placed["under"].clone(), placed["group"].clone()),
        (json!("research"), json!("")),
        "{placed}"
    );
    assert_eq!(placed["path"], path, "its folder has not moved");
    let said = rig.event("project.drawn", |event| event.data["project"] == "arena").await;
    assert_eq!((said.data["was"].clone(), said.data["to"].clone()), (json!("top"), json!("under")));
    assert!(
        !said.data.to_string().contains("research"),
        "whoever opens arena alone may hear it: {}",
        said.data
    );
    assert_eq!(of(&drawn(&rig).await, "arena"), ("research".into(), String::new()));
    assert_eq!(
        rig.read("/api/projects/arena").await["under"],
        "research",
        "one project read alone says it too"
    );

    // Put where it is already, it says nothing more; in a group, it is no longer under the project.
    let mark = rig.node().app.journal.now();
    place(&rig, "arena", json!({ "under": "research" })).await;
    place(&rig, "replay", json!({ "group": "  Games  " })).await;
    let after = rig.node().app.journal.read_after(&mark, "project.drawn", 10).await.unwrap().0;
    let placed: Vec<_> = after.iter().map(|event| event.data["project"].clone()).collect();
    assert_eq!(placed, vec![json!("replay")], "a place it already has is no write");
    assert_eq!(
        of(&drawn(&rig).await, "replay"),
        (String::new(), "Games".into()),
        "the group's name is trimmed"
    );
    place(&rig, "replay", json!({ "under": "research" })).await;
    assert_eq!(
        of(&drawn(&rig).await, "replay"),
        ("research".into(), String::new()),
        "under a project, in no group"
    );

    // And at the top again.
    let (status, top) = place(&rig, "arena", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{top}");
    assert_eq!(of(&drawn(&rig).await, "arena"), (String::new(), String::new()));
    assert_eq!(rig.read("/api/projects/arena").await["path"], path);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_project_is_never_under_itself_or_under_one_under_it_and_a_group_is_called_something() {
    let rig = three("placed-refused").await;
    place(&rig, "arena", json!({ "under": "research" })).await;
    place(&rig, "replay", json!({ "under": "arena" })).await;
    let refused = [
        ("research", json!({ "under": "research" }), "cannot be under itself"),
        ("research", json!({ "under": "replay" }), "`replay` is under `research`"),
        ("research", json!({ "under": "nowhere" }), "there is no project `nowhere`"),
        ("research", json!({ "group": " " }), "a group is called something"),
        ("research", json!({ "group": "a/b" }), "no `/` in it"),
        ("research", json!({ "group": "x".repeat(81) }), "80 letters at most"),
        ("research", json!({ "under": "arena", "group": "Games" }), "not both"),
        ("nowhere", json!({}), "there is no project `nowhere`"),
    ];
    for (project, body, words) in refused {
        let (status, said) = place(&rig, project, body.clone()).await;
        assert!(status.is_client_error(), "{project} {body}: {status} {said}");
        assert!(said.to_string().contains(words), "{project} {body}: {said}");
    }
    let listed = drawn(&rig).await;
    assert_eq!(of(&listed, "research"), (String::new(), String::new()), "nothing refused was kept");
    assert_eq!(of(&listed, "replay"), ("arena".into(), String::new()));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_was_under_a_project_forgotten_is_at_the_top_and_stays_there_when_it_is_given_back() {
    let rig = three("placed-forgotten").await;
    place(&rig, "arena", json!({ "under": "research" })).await;
    place(&rig, "replay", json!({ "group": "Games" })).await;
    let (status, forgot) = rig.call(Method::DELETE, "/api/projects/research", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{forgot}");
    let listed = drawn(&rig).await;
    assert_eq!(of(&listed, "arena"), (String::new(), String::new()), "at the top: {listed:?}");
    assert_eq!(of(&listed, "replay"), (String::new(), "Games".into()), "a group is nobody's to take with it");
    let kept = rig.read("/api/trash").await;
    let entry = kept["trash"].as_array().unwrap().iter().find(|one| one["thing"] == "research").unwrap();
    rig.send(&format!("/api/trash/{}/restore", entry["id"].as_str().unwrap()), json!({})).await;
    let listed = drawn(&rig).await;
    assert_eq!(of(&listed, "research"), (String::new(), String::new()), "{listed:?}");
    assert_eq!(
        of(&listed, "arena"),
        (String::new(), String::new()),
        "where somebody reads it now: {listed:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_was_under_a_project_given_another_id_is_under_it_by_its_new_id() {
    let mut rig = three("placed-reid").await;
    place(&rig, "arena", json!({ "under": "research" })).await;
    place(&rig, "research", json!({ "group": "Labs" })).await;
    let (status, asked) = rig
        .call(Method::PATCH, "/api/projects/research", Some(&rig.token), Some(json!({ "id": "randd" })))
        .await;
    assert_eq!(status, StatusCode::OK, "{asked}");
    rig.restart().await;
    rig.event("project.id.changed", |event| event.data["was"] == "research").await;
    let listed = drawn(&rig).await;
    assert_eq!(of(&listed, "arena"), ("randd".into(), String::new()), "{listed:?}");
    assert_eq!(of(&listed, "randd"), (String::new(), "Labs".into()), "its own place goes with it");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_reader_who_does_not_open_the_project_one_is_under_is_not_told_there_is_such_a_project() {
    let rig = three("placed-read").await;
    place(&rig, "arena", json!({ "under": "research" })).await;
    let (me, theirs) = crate::members::grace(&rig).await;
    let home = rig.read("/api/workspaces").await["usual"].as_str().unwrap().to_string();
    for (path, body) in [
        (format!("/api/workspaces/{home}/members/{me}"), Some(json!({ "reach": "named" }))),
        (format!("/api/projects/arena/members/{me}"), None),
    ] {
        let (status, said) = rig.call(Method::PUT, &path, Some(&rig.token), body).await;
        assert_eq!(status, StatusCode::OK, "{path}: {said}");
    }
    let (_, listed) = rig.call(Method::GET, "/api/projects", Some(&theirs), None).await;
    assert!(listed.to_string().contains("\"arena\"") && !listed.to_string().contains("research"), "{listed}");
    let (_, read) = rig.call(Method::GET, "/api/projects/arena", Some(&theirs), None).await;
    assert_eq!((read["id"].clone(), read["under"].clone()), (json!("arena"), json!("")), "{read}");
    assert_eq!(of(&drawn(&rig).await, "arena").0, "research", "and its owner reads where it is");
}
