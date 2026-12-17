//! A new project's first steps (card 1422, spec @-topics-1377): six narrow
//! actions under `projects:begin`, each done by the runner as whoever asks,
//! the same at the API's door (`/api/begin/<step>`), the bot's in a channel
//! and a blueprint's step, and each said with who asked. A project begun from
//! a brief has its board, library, channel and brief and no fleet; a team
//! proposed changes nothing until it is applied; building moves only the
//! cards that wait on nothing still open; and a key without the scope is
//! refused each in a sentence.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::rig;
use crate::held::key;

/// Asks the first step `name` with `body`, as `token`.
async fn step(rig: &Rig, token: &str, name: &str, body: Value) -> (StatusCode, Value) {
    rig.call(Method::POST, &format!("/api/begin/{name}"), Some(token), Some(body)).await
}

/// The same as the owner, which is to go well: what it came to.
async fn done(rig: &Rig, name: &str, body: Value) -> Value {
    let (status, came) = step(rig, &rig.token, name, body).await;
    assert_eq!(status, StatusCode::OK, "{name}: {came}");
    came
}

/// `Shop`, begun from a brief by the owner.
async fn briefed(rig: &Rig) -> Value {
    done(rig, "project.brief", json!({ "name": "Shop", "brief": "# Shop\n\nA shop that sells shelves." }))
        .await
}

/// The names of `shop`'s tables.
async fn tables(rig: &Rig) -> Vec<String> {
    let found = rig.read("/api/collections?project=shop").await;
    found["collections"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|one| one["name"].as_str().map(String::from))
        .collect()
}

/// What the latest step done of `action` said of itself.
async fn said_of(rig: &Rig, action: &'static str) -> Value {
    rig.event("project.begin.step", move |event| event.data["action"] == action).await.data.clone()
}

/// Says `words` in `channel` as the owner: what the bot answered, as `bot`.
async fn told(rig: &Rig, channel: &str, bot: &'static str, words: &str) -> String {
    let body = Some(json!({ "body": words }));
    let path = format!("/api/channels/{channel}/messages");
    let (status, message) = rig.call(Method::POST, &path, Some(&rig.token), body).await;
    assert_eq!(status, StatusCode::OK, "{message}");
    let id = message["id"].as_str().unwrap().to_string();
    let answer = rig
        .event("channel.message", move |event| {
            event.data["reply_to"] == id.as_str() && event.data["author"] == bot
        })
        .await;
    answer.data["body"].as_str().unwrap().to_string()
}

/// The owner, as an event names them.
async fn actor(rig: &Rig) -> Value {
    json!(format!("user:{}", rig.read("/api/me").await["account"]["id"].as_str().unwrap()))
}

/// Writes `content` at `path` of shop.
async fn write(rig: &Rig, path: &str, content: &str) {
    let asked = json!({ "path": path, "content": content });
    let (status, came) =
        rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(asked)).await;
    assert!(status.is_success(), "{came}");
}

#[tokio::test]
async fn a_project_begun_from_a_brief_has_its_board_library_channel_and_brief_and_no_fleet_and_says_who_asked()
 {
    let (rig, _) = rig().await;
    let begun = briefed(&rig).await;
    assert_eq!((begun["id"].clone(), begun["channel"].as_str().is_some()), (json!("shop"), true), "{begun}");
    let page = begun["page"].as_str().unwrap_or_else(|| panic!("the brief is its page: {begun}"));
    let read = rig.read(&format!("/api/pages/{page}")).await;
    assert!(read.to_string().contains("A shop that sells shelves."), "{read}");
    let tables = tables(&rig).await;
    assert!(tables.iter().any(|one| one == "board"), "it has a board: {tables:?}");
    assert!(!tables.iter().any(|one| one == "agents" || one == "stages"), "and no fleet: {tables:?}");
    let said = said_of(&rig, "project.brief").await;
    assert_eq!((said["project"].clone(), said["by"].clone()), (json!("shop"), actor(&rig).await), "{said}");
}

#[tokio::test]
async fn a_team_proposed_changes_nothing_until_it_is_applied_and_is_then_the_projects_team() {
    let (rig, _) = rig().await;
    briefed(&rig).await;
    let team = "kind = \"team\"\nname = \"shop\"\n\n[[agents]]\ntitle = \"builder\"\nadapter = \"writer\"\ncount = 2\nrole = \"worker\"\n";
    write(&rig, "team.toml", team).await;
    let proposed = done(&rig, "team.propose", json!({ "project": "shop", "file": "team.toml" })).await;
    assert_eq!(proposed["agents"], 1, "{proposed}");
    let draft = proposed["draft"].as_str().unwrap().to_string();
    assert!(draft.contains("/drafts/"), "a draft, apart from the settings it would change: {draft}");
    assert!(!tables(&rig).await.iter().any(|one| one == "agents"), "a proposal changes nothing");
    let applied = done(&rig, "team.apply", json!({ "project": "shop" })).await;
    assert!(applied["given"].is_object(), "a project with no fleet is given one first: {applied}");
    let rows = rig.read("/api/collections/shop/agents/records").await;
    let titles: Vec<&str> =
        rows["records"].as_array().unwrap().iter().filter_map(|row| row["data"]["title"].as_str()).collect();
    assert_eq!(titles, ["builder"], "the team is what was proposed: {rows}");
    assert_eq!(said_of(&rig, "team.apply").await["project"], "shop");
}

#[tokio::test]
async fn building_starts_with_only_the_cards_that_wait_on_nothing_still_open() {
    let (rig, _) = rig().await;
    briefed(&rig).await;
    let rig = &rig;
    let card = |title: &str, after: Vec<String>| {
        let body = json!({ "title": title, "fields": { "after": after } });
        async move { rig.send("/api/board/shop/items", body).await["id"].as_str().unwrap().to_string() }
    };
    let first = card("Shelves", vec![]).await;
    let then = card("Paint", vec![first.clone()]).await;
    let alone = card("Sign", vec![]).await;
    let started = done(rig, "build.start", json!({ "project": "shop" })).await;
    assert_eq!(started["moved"], json!([first, alone]), "{started}");
    assert_eq!(started["waiting"][0]["id"], then, "{started}");
    for (id, column) in [(&first, "ready"), (&alone, "ready")] {
        assert_eq!(rig.read(&format!("/api/board/items/{id}")).await["status"], column);
    }
    assert_ne!(rig.read(&format!("/api/board/items/{then}")).await["status"], "ready");
}

#[tokio::test]
async fn a_key_without_projects_begin_is_refused_each_step_in_a_sentence_and_one_with_it_alone_begins_a_project()
 {
    let (rig, _) = rig().await;
    briefed(&rig).await;
    let narrow = key(&rig, &["projects:read", "records", "board", "channels"]).await;
    for (name, body) in [
        ("project.brief", json!({ "name": "Other" })),
        ("interview.start", json!({ "project": "shop" })),
        ("team.propose", json!({ "project": "shop", "team": "" })),
        ("team.apply", json!({ "project": "shop" })),
        ("workspace.set_up", json!({ "project": "shop" })),
        ("build.start", json!({ "project": "shop" })),
    ] {
        let (status, came) = step(&rig, &narrow, name, body).await;
        let why = came["error"]["message"].as_str().unwrap_or_default();
        assert_eq!(status, StatusCode::FORBIDDEN, "{name}: {came}");
        assert!(why.contains("`projects:begin`") && why.ends_with(')'), "{name}: {why}");
    }
    // Held alone, it begins a project: nothing more of what that takes is given the key.
    let begins = key(&rig, &["projects:begin"]).await;
    let (status, came) = step(&rig, &begins, "project.brief", json!({ "name": "Annex" })).await;
    assert_eq!((status, came["id"].clone()), (StatusCode::OK, json!("annex")), "{came}");
    let (status, _) =
        rig.call(Method::POST, "/api/projects", Some(&begins), Some(json!({ "name": "Other" }))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "and nothing else of a project");
}

#[tokio::test]
async fn each_step_said_to_the_bot_in_a_channel_is_done_as_the_api_does_it_credited_to_whoever_said_it() {
    let (rig, _) = rig().await;
    rig.send("/api/channels", json!({ "name": "lobby" })).await;
    let begun = told(
        &rig,
        "lobby",
        "bot:conductor",
        "@conductor project brief Shop --brief \"A shop that sells shelves.\"",
    )
    .await;
    assert!(begun.starts_with("`shop` is begun from its brief, as you"), "{begun}");
    let me = actor(&rig).await;
    assert_eq!(said_of(&rig, "project.brief").await["by"], me);
    // In the project's own channel, the project is left out, as every command there leaves it.
    rig.send("/api/board/shop/items", json!({ "title": "Shelves" })).await;
    let built = told(&rig, "shop", "conductor:shop", "@conductor project build").await;
    assert!(built.starts_with("Building `shop` is begun: 1 card moved"), "{built}");
    assert_eq!(said_of(&rig, "build.start").await["by"], me);
    // A project is not begun from another's channel.
    let refused = told(&rig, "shop", "conductor:shop", "@conductor project brief Annex").await;
    assert!(refused.contains("no project's"), "{refused}");
}

#[tokio::test]
async fn a_blueprint_asks_a_first_step_the_same_and_the_interview_is_begun_once() {
    let (rig, _) = rig().await;
    briefed(&rig).await;
    let first = done(&rig, "interview.start", json!({ "project": "shop" })).await;
    assert_eq!(
        (first["found"].clone(), first["blueprint"].clone()),
        (json!(false), json!("std/guided")),
        "{first}"
    );
    let again = done(&rig, "interview.start", json!({ "project": "shop" })).await;
    assert_eq!((again["found"].clone(), again["instance"].clone()), (json!(true), first["instance"].clone()));
    // A blueprint of the owner's asks the same step as one of its own.
    let text = r#"
var meta = { name: "starting", version: 1, description: "Starts building.", does: ["build.start"], holds: ["board"], ends: ["done"] };
function next(view) {
  var done = (view.done || []).filter(function (one) { return one.key === "build"; })[0];
  if (!done || done.status !== "ended") return { do: [{ key: "build", must: true, do: "build.start", with: { project: "shop" } }] };
  return { end: "done", said: done.output };
}"#;
    let loaded = rig.send("/api/blueprints", json!({ "source": text, "file": "build.js" })).await;
    let name = format!("starting@{}", loaded["version"].as_str().unwrap());
    rig.send("/api/board/shop/items", json!({ "title": "Shelves" })).await;
    let ran = rig.send("/api/apply", json!({ "blueprint": name, "project": "shop", "wait": true })).await;
    assert_eq!(ran["finished"]["status"], "ok", "{ran}");
    assert_eq!(said_of(&rig, "build.start").await["by"], actor(&rig).await);
}
