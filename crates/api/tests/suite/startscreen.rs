//! The start screen (`shaped::started`): what a window of the client shows
//! where no tab is open, `start/screen.toml` of the application project. It
//! ships, is written there as every part is, is served to whoever reads the
//! client's themes, is said to every page as it is saved, is passed over for
//! the one that ships where it cannot be read (and says why), and is carried
//! across an upgrade by the three-way merge as every part is.

use std::path::PathBuf;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

const SCREEN: &str = "start/screen.toml";

/// A new factory that gives its workspace, signed in as its owner.
async fn new_factory() -> Rig {
    let mut rig = Rig::with("api-startscreen", |config, _| {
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

/// Writes the start screen's file through the daemon, as an editor in the client does.
async fn save(rig: &Rig, application: &str, text: &str) {
    let body = json!({ "path": SCREEN, "content": text });
    let at = format!("/api/projects/{application}/file");
    let (status, answer) = rig.call(Method::PUT, &at, Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

fn kinds(shown: &Value) -> Vec<String> {
    let sections = shown["screen"]["sections"].as_array().unwrap();
    sections.iter().map(|one| one["kind"].as_str().unwrap().to_string()).collect()
}

#[tokio::test]
async fn the_start_screen_ships_as_a_part_of_the_application_project_and_is_served_as_it_ships() {
    let rig = new_factory().await;
    let (application, folder) = application(&rig).await;
    let file = std::fs::read_to_string(folder.join(SCREEN)).unwrap();
    assert_eq!(file, shaped::started::SHIPPED);
    let shown = rig.read("/api/parts/start").await;
    assert_eq!(
        (&shown["path"], &shown["project"], &shown["standing"], &shown["why"]),
        (&json!(SCREEN), &json!(application), &json!("shipped"), &json!(null)),
        "{shown}"
    );
    assert_eq!(kinds(&shown), ["buttons", "recent", "pinned", "setup"]);
    let buttons = shown["screen"]["sections"][0]["buttons"].as_array().unwrap();
    assert!(buttons.iter().any(|one| one["command"] == "start.open"), "{shown}");
    // Among the parts, as it ships.
    let parts = rig.read("/api/parts").await;
    let part = parts["parts"].as_array().unwrap().iter().find(|one| one["path"] == SCREEN).cloned();
    assert_eq!(part.unwrap_or_else(|| panic!("{parts}"))["kind"], "start");
    // Nobody signed in reads it.
    let (status, _) = rig.call(Method::GET, "/api/parts/start", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_start_screen_saved_is_said_to_every_page_and_served_as_the_factorys_own() {
    let rig = new_factory().await;
    let (application, _) = application(&rig).await;
    let own = "[header]\ntitle = \"Bench\"\n\n[[section]]\nkind = \"buttons\"\ntitle = \"Go\"\n\
               buttons = [{ command = \"graph.open\", label = \"The graph\" }]\n\n[[section]]\nkind = \"recent\"\ncount = 3\n";
    save(&rig, &application, own).await;
    let said = rig.event("part.start", |event| event.data["standing"] == "own").await;
    assert_eq!(
        (&said.data["standing"], &said.data["path"]),
        (&json!("own"), &json!(SCREEN)),
        "{:?}",
        said.data
    );
    let shown = rig.read("/api/parts/start").await;
    assert_eq!(shown["standing"], "own");
    assert_eq!(shown["version"], said.data["version"]);
    assert_eq!(shown["screen"]["header"], json!({ "mark": true, "title": "Bench", "words": null }));
    assert_eq!(kinds(&shown), ["buttons", "recent"], "the Setup Guide taken out with its section");
    assert_eq!(
        shown["screen"]["sections"][0]["buttons"],
        json!([{ "command": "graph.open", "label": "The graph" }])
    );

    // Put back as it ships, it is as it ships again, and said so.
    let mut heard = rig.follow_after(rig.mark(), "part.start");
    save(&rig, &application, shaped::started::SHIPPED).await;
    let said = heard.next().await.unwrap();
    assert_eq!(said.data["standing"], "shipped", "{:?}", said.data);
    assert_eq!(kinds(&rig.read("/api/parts/start").await), ["buttons", "recent", "pinned", "setup"]);
}

#[tokio::test]
async fn a_start_screen_that_cannot_be_read_is_shown_as_it_ships_with_why_and_its_owner_is_told_once() {
    let rig = new_factory().await;
    let (application, _) = application(&rig).await;
    let refused = rig.follow("part.refused");
    save(&rig, &application, "[[section]]\nkind = \"weather\"\n").await;
    rig.event("part.start", |event| event.data["standing"] == "refused").await;
    let shown = rig.read("/api/parts/start").await;
    assert_eq!(shown["standing"], "refused");
    let why = shown["why"].as_str().unwrap();
    assert!(
        why.contains("section 1 is of the kind `weather`")
            && why.contains("shown as it ships until that is put right"),
        "{why}"
    );
    assert_eq!(kinds(&shown), ["buttons", "recent", "pinned", "setup"], "what ships is shown in its place");
    // Said where the parts are told, once for that text.
    let mut refused = refused;
    let told = refused.next().await.unwrap();
    assert_eq!(told.data["path"], SCREEN);
    let inbox = rig.read("/api/inbox").await.to_string();
    assert!(inbox.contains(SCREEN), "{inbox}");
    assert_eq!(rig.count_of("part.refused").await, 1);

    // One that marks a place both it and a new version changed is not shown either.
    let mut heard = rig.follow_after(rig.mark(), "part.start");
    save(&rig, &application, &format!("{}{}\n", shaped::started::SHIPPED, shaped::merged::MINE)).await;
    heard.next().await.unwrap();
    let shown = rig.read("/api/parts/start").await;
    assert_eq!(shown["standing"], "refused", "{shown}");
}

#[tokio::test]
async fn a_factory_with_no_application_project_shows_the_start_screen_as_it_ships() {
    let rig = Rig::new().await;
    let shown = rig.read("/api/parts/start").await;
    assert_eq!((&shown["project"], &shown["standing"]), (&json!(null), &json!("shipped")), "{shown}");
    assert_eq!(kinds(&shown), ["buttons", "recent", "pinned", "setup"]);
}

#[tokio::test]
async fn an_upgrade_writes_again_a_start_screen_left_as_it_shipped_and_offers_one_changed_as_a_card() {
    let mut rig = new_factory().await;
    let (application, folder) = application(&rig).await;
    let beside = rig.placed(&application).join("shipped");
    // What shipped before had no Pinned section.
    let was = shaped::started::SHIPPED
        .replace("[[section]]\nkind = \"pinned\"\ntitle = \"Pinned\"\ncount = 6\n\n", "");
    assert_ne!(was, shaped::started::SHIPPED);

    // Left as it shipped: written again as it ships now, quietly.
    rig.stop().await;
    std::fs::write(beside.join(SCREEN), &was).unwrap();
    std::fs::write(folder.join(SCREEN), &was).unwrap();
    rig.start().await;
    assert_eq!(std::fs::read_to_string(folder.join(SCREEN)).unwrap(), shaped::started::SHIPPED);
    let updated = rig.event("part.updated", |_| true).await;
    assert!(updated.data["paths"].as_array().unwrap().contains(&json!(SCREEN)), "{:?}", updated.data);

    // Changed here (its header's words) where the new version changed too: left as it is, and a card offers the two put together.
    let theirs = was.replace("words = \"Nothing is open.", "words = \"Our bench. Nothing is open.");
    assert_ne!(theirs, was);
    rig.stop().await;
    std::fs::write(beside.join(SCREEN), &was).unwrap();
    std::fs::write(folder.join(SCREEN), &theirs).unwrap();
    rig.start().await;
    assert_eq!(std::fs::read_to_string(folder.join(SCREEN)).unwrap(), theirs);
    let shown = rig.read("/api/parts/start").await;
    assert_eq!(kinds(&shown), ["buttons", "recent", "setup"]);
    assert!(shown["screen"]["header"]["words"].as_str().unwrap().starts_with("Our bench."), "{shown}");
    let waiting = rig.event("part.waiting", |event| event.data["path"] == SCREEN).await;
    assert_eq!(waiting.data["conflicts"], 0, "{:?}", waiting.data);

    // Taken: both changes, the Pinned section that shipped and the header's words said here.
    let settled = rig.send("/api/parts/settle", json!({ "path": SCREEN, "how": "take" })).await;
    assert_eq!(settled["conflicts"], 0, "{settled}");
    let shown = rig.read("/api/parts/start").await;
    assert_eq!(kinds(&shown), ["buttons", "recent", "pinned", "setup"]);
    assert!(shown["screen"]["header"]["words"].as_str().unwrap().starts_with("Our bench."), "{shown}");
    assert_eq!(shown["standing"], "own");
}
