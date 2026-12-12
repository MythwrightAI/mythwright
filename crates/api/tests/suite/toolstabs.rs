//! The tabs every channel's Tools panel comes with (`shaped::tooled`, card
//! 1178): `channels/tools.toml` of the application project. It ships, is
//! written there as every part is, is served to whoever reads the client's
//! themes, is said to every page as it is saved, and is passed over for the
//! tabs as they ship where it cannot be read, saying why.

use std::path::PathBuf;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

const TABS: &str = "channels/tools.toml";

/// A new factory that gives its workspace, signed in as its owner.
async fn new_factory() -> Rig {
    let mut rig = Rig::with("api-toolstabs", |config, _| {
        config.makes_owner = true;
        config.gives_workspace = true;
    })
    .await;
    rig.token = rig.node().made.as_ref().expect("the start made the owner").token.clone();
    rig
}

/// The application project's id and folder.
async fn application(rig: &Rig) -> (String, PathBuf) {
    let id =
        rig.read("/api/parts").await["application"].as_str().expect("an application project").to_string();
    let project = rig.read(&format!("/api/projects/{id}")).await;
    (id, PathBuf::from(project["path"].as_str().unwrap()))
}

/// Writes the list's file through the daemon, as an editor in the client does.
async fn save(rig: &Rig, application: &str, text: &str) {
    let body = json!({ "path": TABS, "content": text });
    let at = format!("/api/projects/{application}/file");
    let (status, answer) = rig.call(Method::PUT, &at, Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

fn tabs(shown: &Value) -> Vec<String> {
    shown["tabs"].as_array().unwrap().iter().map(|one| one.as_str().unwrap().to_string()).collect()
}

#[tokio::test]
async fn the_tabs_every_channel_comes_with_ship_as_a_part_and_are_served_as_they_ship() {
    let rig = new_factory().await;
    let (application, folder) = application(&rig).await;
    assert_eq!(std::fs::read_to_string(folder.join(TABS)).unwrap(), shaped::tooled::SHIPPED);
    let shown = rig.read("/api/parts/tools").await;
    assert_eq!(
        (&shown["path"], &shown["project"], &shown["standing"], &shown["why"]),
        (&json!(TABS), &json!(application), &json!("shipped"), &json!(null)),
        "{shown}"
    );
    assert_eq!(tabs(&shown), ["docs", "channel", "board"]);
    let parts = rig.read("/api/parts").await;
    let part = parts["parts"].as_array().unwrap().iter().find(|one| one["path"] == TABS).cloned();
    assert_eq!(part.unwrap_or_else(|| panic!("{parts}"))["kind"], "tools");
    let (status, _) = rig.call(Method::GET, "/api/parts/tools", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "nobody signed in reads it");
}

#[tokio::test]
async fn a_list_saved_is_said_to_every_page_and_one_that_cannot_be_read_is_passed_over_with_why() {
    let rig = new_factory().await;
    let (application, _) = application(&rig).await;
    save(&rig, &application, "tabs = [\"channel\", \"docs\"]\n").await;
    let said = rig.event("part.tools", |event| event.data["standing"] == "own").await;
    let shown = rig.read("/api/parts/tools").await;
    assert_eq!((&shown["standing"], &shown["version"]), (&json!("own"), &said.data["version"]), "{shown}");
    assert_eq!(tabs(&shown), ["channel", "docs"], "Board is no longer every channel's");

    let mut heard = rig.follow_after(rig.mark(), "part.tools");
    save(&rig, &application, "tabs = [\"docs\", \"docs\"]\n").await;
    assert_eq!(heard.next().await.unwrap().data["standing"], "refused");
    let shown = rig.read("/api/parts/tools").await;
    let why = shown["why"].as_str().unwrap();
    assert!(why.contains("names `docs` twice") && why.contains("as they ship"), "{why}");
    assert_eq!(tabs(&shown), ["docs", "channel", "board"], "what ships is used in its place");

    let mut heard = rig.follow_after(rig.mark(), "part.tools");
    save(&rig, &application, "tabs = []\n").await;
    heard.next().await.unwrap();
    assert_eq!(
        tabs(&rig.read("/api/parts/tools").await),
        Vec::<String>::new(),
        "none: every tab is each person's"
    );
}

#[tokio::test]
async fn a_factory_with_no_application_project_has_the_tabs_as_they_ship() {
    let rig = Rig::new().await;
    let shown = rig.read("/api/parts/tools").await;
    assert_eq!((&shown["project"], &shown["standing"]), (&json!(null), &json!("shipped")), "{shown}");
    assert_eq!(tabs(&shown), ["docs", "channel", "board"]);
}
