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

#[tokio::test]
async fn applying_a_team_requires_agents_write_before_giving_or_changing_a_fleet() {
    for existing in [false, true] {
        let (rig, _) = rig().await;
        if existing {
            crate::fleets::shop(&rig, json!({})).await;
        } else {
            briefed(&rig).await;
        }
        let narrow = key(&rig, &["projects"]).await;
        let invited = rig.send("/api/agent/invite", json!({"name":"planner","scopes":["projects"]})).await;
        let (_, joined) = rig
            .call(Method::POST, "/api/agent/join", None, Some(json!({"invitation":invited["invitation"]})))
            .await;
        let agent = joined["token"].as_str().unwrap();
        let team = "kind = \"team\"\nname = \"shop\"\n[[agents]]\ntitle = \"builder\"\nadapter = \"writer\"\ncount = 2\nholds = [\"projects\"]\nrole = \"worker\"\n";
        done(&rig, "team.propose", json!({"project":"shop","team":team})).await;
        let before = tables(&rig).await;
        let slots = slots_of(&rig).await;
        let processes = fleet_ids(&rig).await;
        let path = "/api/collections/shop/agents/records";
        let rows = if existing { Some(rig.read(path).await) } else { None };
        for token in [narrow.as_str(), agent] {
            let (status, came) = step(&rig, token, "team.apply", json!({"project":"shop"})).await;
            assert_eq!(
                status,
                StatusCode::FORBIDDEN,
                "{came}, slots after apply: {}",
                rig.read("/api/agents").await["agents"].as_array().unwrap().len()
            );
            assert!(came["error"]["message"].as_str().unwrap().contains("agents:write"), "{came}");
        }
        if !existing {
            let limited = key(&rig, &["projects", "agents:write"]).await;
            let (status, refused) = step(&rig, &limited, "team.apply", json!({"project":"shop"})).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
            let why = crate::held::said(&refused);
            assert!(why.contains("`shell`") && why.contains("`fleet`") && !why.contains(". "), "{why}");
        }
        assert_eq!(tables(&rig).await, before);
        assert_eq!(slots_of(&rig).await, slots);
        assert_eq!(fleet_ids(&rig).await, processes);
        if let Some(rows) = rows {
            assert_eq!(rig.read(path).await, rows);
        } else {
            let mut scopes = kernel::principal::AGENT_SCOPES.to_vec();
            scopes.extend(["blueprints", "agents", "fleet", "shell", "emit", "inbox"]);
            let allowed = key(&rig, &scopes).await;
            let (status, came) = step(&rig, &allowed, "team.apply", json!({"project":"shop"})).await;
            assert_eq!(status, StatusCode::OK, "{came}");
            assert_eq!(rig.read(path).await["records"][0]["data"]["title"], "builder");
        }
    }
}

#[tokio::test]
async fn neither_an_interview_nor_a_setup_can_lend_a_fleet_agents_write() {
    let (rig, _) = rig().await;
    briefed(&rig).await;
    let narrow = key(&rig, &["projects", "blueprints", "records", "channels", "board", "agents:read"]).await;
    let before = tables(&rig).await;
    // The interview accepts a blueprint named by the caller. Ask for
    // one that requires the permission a fleet would need.
    let interview = r#"
var meta = { name: "hiring", ends: ["done"], requires: ["agents:write"],
  takes: [{name:"project",kind:"text"},{name:"channel",kind:"text"},{name:"title",kind:"text"}] };
function next(view) { return { end: "done" }; }
"#;
    rig.send("/api/blueprints", json!({"source": interview})).await;
    for (path, body) in [
        ("/api/projects/shop/fleet", json!({})),
        ("/api/projects/shop/starts", json!({"names":["fleet"]})),
        ("/api/projects/shop/settings/team/apply", json!({"text":"[[agents]]\ntitle = \"builder\""})),
        ("/api/apply", json!({"blueprint":"std/fleet","project":"shop","params":{"project":"shop"}})),
        ("/api/begin/interview.start", json!({"project":"shop","blueprint":"hiring"})),
    ] {
        let (status, refused) = rig.call(Method::POST, path, Some(&narrow), Some(body)).await;
        assert!(status.is_client_error(), "{path}: {refused}");
        assert!(crate::held::said(&refused).contains("agents:write"), "{path}: {refused}");
    }
    let body = json!({"name":"Annex","set_up":["board","fleet"]});
    let (status, made) = rig.call(Method::POST, "/api/projects", Some(&narrow), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    assert!(made["set_up"]["left"][0].as_str().unwrap().contains("agents:write"), "{made}");
    assert_eq!(tables(&rig).await, before);
    assert_eq!(rig.read("/api/agents").await["agents"], json!([]));
    assert!(fleet_ids(&rig).await.is_empty());
}

#[tokio::test]
async fn a_fleet_does_not_adopt_rows_written_without_agents_write() {
    let (rig, _) = rig().await;
    briefed(&rig).await;
    let narrow = key(&rig, &["projects", "records", "blueprints"]).await;
    let declare = "blueprint: mine\nsteps:\n  table: { do: collection.ensure, with: { name: agents, fields: { title: { type: text } } } }\n";
    let (status, why) = crate::held::applied(&rig, &narrow, declare).await;
    assert_eq!(status, "ok", "{why}");
    let path = "/api/collections/shop/agents/records";
    let body = json!({"fields":{"title":"outsider"}});
    let (status, row) = rig.call(Method::POST, path, Some(&narrow), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{row}");
    let (status, refused) = rig.post("/api/projects/shop/fleet", json!({})).await;
    assert!(status.is_client_error(), "{refused}");
    assert!(crate::held::said(&refused).contains("agents:write"), "{refused}");
    assert_eq!(rig.read("/api/agents").await["agents"], json!([]));
    assert!(fleet_ids(&rig).await.is_empty());
}

async fn slots_of(rig: &Rig) -> Value {
    let mut slots = rig.read("/api/agents").await["agents"].take();
    for slot in slots.as_array_mut().unwrap() {
        // Even a refused request marks the external agent as present.
        if slot["name"] == "planner" {
            slot["external"]["working"] = Value::Null;
        }
    }
    slots
}

async fn fleet_ids(rig: &Rig) -> Vec<Value> {
    let all = rig.read("/api/processes?project=shop&limit=500").await;
    all["instances"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| {
            one["blueprint"].as_str().is_some_and(|name| kernel::text::unversioned(name) == "std/fleet")
        })
        .map(|one| one["id"].clone())
        .collect()
}

#[tokio::test]
async fn a_fleet_checks_the_team_writers_key_again_before_starting() {
    let (rig, _) = rig().await;
    briefed(&rig).await;
    let declare = "blueprint: mine\nsteps:\n  table: { do: collection.ensure, with: { name: agents, takes: \"agents:write\", fields: { title: { type: text } } } }\n";
    let (status, why) = crate::held::applied(&rig, &rig.token, declare).await;
    assert_eq!(status, "ok", "{why}");
    let key = rig
        .send("/api/credentials", json!({"name":"planner","scopes":["projects","agents:write","records"]}))
        .await;
    let body = json!({"text":"[[agents]]\ntitle = \"builder\"\n"});
    let (status, answer) = rig
        .call(Method::POST, "/api/projects/shop/settings/team/apply", key["token"].as_str(), Some(body))
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let id = crate::fleets::row(&rig, "agents", "builder").await;
    assert_eq!(
        rig.read(&format!("/api/records/{id}")).await["edited_by"],
        format!("key:{}", key["id"].as_str().unwrap())
    );
    let path = format!("/api/credentials/{}", key["id"].as_str().unwrap());
    let (status, answer) = rig.call(Method::DELETE, &path, Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let (status, refused) = rig.post("/api/projects/shop/fleet", json!({})).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(crate::held::said(&refused).contains("agents:write"), "{refused}");
    assert!(fleet_ids(&rig).await.is_empty());
    assert_eq!(rig.read("/api/agents").await["agents"], json!([]));
}

#[tokio::test]
async fn direct_writes_to_the_team_need_agents_write_and_leave_the_fleet_alone() {
    let (rig, _) = rig().await;
    crate::fleets::shop(&rig, json!({})).await;
    let token = key(&rig, &["projects", "records"]).await;
    let id = crate::fleets::row(&rig, "agents", "worker").await;
    let path = "/api/collections/shop/agents/records";
    let rows = rig.read(path).await;
    let slots = slots_of(&rig).await;
    let fleet = fleet_ids(&rig).await;
    assert_eq!(fleet.len(), 1);
    for (method, url, fields) in [
        (Method::POST, path.to_string(), json!({"title":"builder","count":1})),
        (Method::PATCH, format!("/api/records/{id}"), json!({"count":2})),
    ] {
        let (status, refused) = rig.call(method, &url, Some(&token), Some(json!({"fields":fields}))).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
        assert!(crate::held::said(&refused).contains("agents:write"), "{refused}");
        assert_eq!(rig.read(path).await, rows);
        assert_eq!(slots_of(&rig).await, slots);
        assert_eq!(fleet_ids(&rig).await, fleet);
    }
}

async fn team_with_revoked_writer(rig: &Rig) -> String {
    crate::fleets::shop(rig, json!({})).await;
    let id = crate::fleets::row(rig, "agents", "worker").await;
    let key = rig
        .send("/api/credentials", json!({"name":"editor","scopes":["projects","agents:write","records"]}))
        .await;
    let url = format!("/api/records/{id}");
    let before = rig.mark();
    let (status, answer) = rig
        .call(
            Method::PATCH,
            &url,
            key["token"].as_str(),
            Some(json!({"fields":{"rank":17,"holds":["projects"]}})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    crate::taken::by_fleet(rig, before).await;
    let key_id = key["id"].as_str().unwrap();
    assert_eq!(rig.read(&url).await["edited_by"], format!("key:{key_id}"));
    let path = format!("/api/credentials/{key_id}");
    let (status, answer) = rig.call(Method::DELETE, &path, Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    id
}

#[tokio::test]
async fn reapplying_a_fleet_by_id_checks_the_writer_before_changing_hands() {
    let (rig, _) = rig().await;
    let row = team_with_revoked_writer(&rig).await;
    let fleet = fleet_ids(&rig).await;
    let id = fleet[0].as_str().unwrap();
    let path = format!("/api/processes/{id}");
    let engine = &rig.node.as_ref().unwrap().app.engine;
    let principal = engine.process(id).await.unwrap().principal;
    let versions = rig.read(&format!("{path}/versions")).await;
    let slots = slots_of(&rig).await;
    let token = key(
        &rig,
        &[
            "fleet",
            "channels",
            "board",
            "agents",
            "blueprints",
            "shell",
            "records",
            "projects",
            "inbox",
            "emit",
        ],
    )
    .await;
    let (status, refused) =
        rig.call(Method::POST, &format!("{path}/apply"), Some(&token), Some(json!({"force":true}))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let why = crate::held::said(&refused);
    assert!(why.contains(&row) && why.contains("agents:write"), "{why}");
    assert_eq!(engine.process(id).await.unwrap().principal, principal);
    assert_eq!(rig.read(&format!("{path}/versions")).await, versions);
    assert_eq!(slots_of(&rig).await, slots);
}

#[tokio::test]
async fn a_factory_restarts_with_a_team_edited_by_a_key_since_withdrawn() {
    let (mut rig, _) = rig().await;
    let id = team_with_revoked_writer(&rig).await;
    let url = format!("/api/records/{id}");
    let fleet = fleet_ids(&rig).await;
    assert_eq!(fleet.len(), 1);
    rig.restart().await;
    assert_eq!(fleet_ids(&rig).await, fleet);
    let slots = slots_of(&rig).await;
    let row = rig.read(&url).await;
    let (status, refused) = rig.post("/api/projects/shop/fleet", json!({})).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let why = crate::held::said(&refused);
    let command = format!("{} settings apply shop team", brand::CLI);
    let writer = row["edited_by"].as_str().unwrap();
    assert!(
        why.contains(&id) && why.contains("agents:write") && why.contains(writer) && why.contains(&command),
        "{why}"
    );
    assert_eq!(rig.read(&url).await, row);
    assert_eq!(slots_of(&rig).await, slots);
    assert_eq!(fleet_ids(&rig).await, fleet);
    // A running fleet hears a different row and must check the whole team
    // before starting even the newly requested slot.
    let before = rig.mark();
    rig.send(
        "/api/collections/shop/agents/records",
        json!({"fields":{"title":"planner","role":"planner","adapter":"writer","count":1}}),
    )
    .await;
    let said = rig
        .event("channel.message", |event| {
            event.seq > before
                && event.data["body"].as_str().is_some_and(|body| body.contains("The fleet did not take"))
        })
        .await;
    let body = said.data["body"].as_str().unwrap();
    assert!(body.contains(&id) && body.contains(writer) && body.contains(&command), "{body}");
    assert_eq!(slots_of(&rig).await, slots);
    assert_eq!(fleet_ids(&rig).await, fleet);
    crate::fleets::change(&rig, "agents", "worker", json!({"rank":18})).await;
}

#[tokio::test]
async fn a_team_edit_through_a_step_keeps_the_key_that_applied_it() {
    let (rig, _) = rig().await;
    crate::fleets::shop(&rig, json!({})).await;
    let id = crate::fleets::row(&rig, "agents", "worker").await;
    let key = rig
        .send(
            "/api/credentials",
            json!({"name":"editor","scopes":["projects","blueprints","agents:write","records"]}),
        )
        .await;
    let edit = format!(
        "blueprint: mine\nsteps:\n  edit: {{ do: record.update, with: {{ id: {id}, fields: {{ rank: 17, holds: [projects] }} }} }}\n"
    );
    let (status, why) = crate::held::applied(&rig, key["token"].as_str().unwrap(), &edit).await;
    assert_eq!(status, "ok", "{why}");
    let row = rig.read(&format!("/api/records/{id}")).await;
    assert_eq!(row["edited_by"], format!("key:{}", key["id"].as_str().unwrap()));
}

#[tokio::test]
async fn a_directly_created_team_row_loses_authority_when_its_key_is_revoked() {
    let (rig, _) = rig().await;
    briefed(&rig).await;
    let declare = "blueprint: mine\nsteps:\n  table: { do: collection.ensure, with: { name: agents, takes: \"agents:write\", fields: { title: { type: text } } } }\n";
    let (status, why) = crate::held::applied(&rig, &rig.token, declare).await;
    assert_eq!(status, "ok", "{why}");
    let key = rig
        .send("/api/credentials", json!({"name":"creator","scopes":["projects","agents:write","records"]}))
        .await;
    let (status, row) = rig
        .call(
            Method::POST,
            "/api/collections/shop/agents/records",
            key["token"].as_str(),
            Some(json!({"fields":{"title":"builder"}})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{row}");
    let key_id = key["id"].as_str().unwrap();
    assert_eq!(row["edited_by"], format!("key:{key_id}"));
    let (status, answer) =
        rig.call(Method::DELETE, &format!("/api/credentials/{key_id}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    for (path, body) in [
        ("/api/projects/shop/fleet", json!({})),
        ("/api/apply", json!({"blueprint":"std/fleet","params":{"project":"shop"}})),
    ] {
        let (status, refused) = rig.post(path, body).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
        assert!(crate::held::said(&refused).contains("agents:write"), "{refused}");
        assert!(fleet_ids(&rig).await.is_empty());
        assert_eq!(slots_of(&rig).await, json!([]));
    }
}

#[tokio::test]
async fn comments_neither_vouch_for_a_team_row_nor_spoil_it() {
    for key_wrote in [false, true] {
        let (rig, _) = rig().await;
        crate::fleets::shop(&rig, json!({})).await;
        let id = crate::fleets::row(&rig, "agents", "worker").await;
        let key = rig
            .send("/api/credentials", json!({"name":"editor","scopes":["projects","agents","records"]}))
            .await;
        let token = key["token"].as_str().unwrap();
        let url = format!("/api/records/{id}");
        let before = rig.mark();
        let writer = if key_wrote { token } else { &rig.token };
        let (status, row) = rig
            .call(Method::PATCH, &url, Some(writer), Some(json!({"fields":{"rank":17,"holds":["projects"]}})))
            .await;
        assert_eq!(status, StatusCode::OK, "{row}");
        crate::taken::by_fleet(&rig, before).await;
        let commenter = if key_wrote { &rig.token } else { token };
        let (status, answer) = rig
            .call(Method::POST, &format!("{url}/comments"), Some(commenter), Some(json!({"body":"Reviewed"})))
            .await;
        assert_eq!(status, StatusCode::OK, "{answer}");
        assert_ne!(rig.read(&url).await["edited_by"], row["edited_by"]);
        let path = format!("/api/credentials/{}", key["id"].as_str().unwrap());
        let (status, answer) = rig.call(Method::DELETE, &path, Some(&rig.token), None).await;
        assert_eq!(status, StatusCode::OK, "{answer}");
        let fleet = fleet_ids(&rig).await;
        let slots = slots_of(&rig).await;
        let (status, answer) = rig.post("/api/projects/shop/fleet", json!({})).await;
        assert_eq!(status, if key_wrote { StatusCode::FORBIDDEN } else { StatusCode::OK }, "{answer}");
        assert_eq!(fleet_ids(&rig).await, fleet);
        assert_eq!(slots_of(&rig).await, slots);
    }
}

#[tokio::test]
async fn applying_the_same_team_after_its_writers_key_is_withdrawn_arranges_it_again() {
    let (rig, _) = rig().await;
    let id = team_with_revoked_writer(&rig).await;
    let row = rig.read(&format!("/api/records/{id}")).await;
    let (status, refused) = rig.post("/api/projects/shop/fleet", json!({})).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(crate::held::said(&refused).contains(row["edited_by"].as_str().unwrap()));
    rig.send("/api/projects/shop/settings/team/export", json!({})).await;
    let before = rig.mark();
    let applied = rig.send("/api/projects/shop/settings/team/apply", json!({})).await;
    assert_eq!(applied["changed"], json!([]), "{applied}");
    crate::taken::by_fleet(&rig, before).await;
    assert_eq!(rig.read(&format!("/api/records/{id}")).await["data"], row["data"]);
    rig.send("/api/projects/shop/fleet", json!({})).await;
}

#[tokio::test]
async fn restoring_a_team_row_arranges_the_fleet_on_the_restorers_authority() {
    let (rig, _) = rig().await;
    crate::fleets::shop(&rig, json!({})).await;
    let id = crate::fleets::row(&rig, "agents", "worker").await;
    let mut scopes = kernel::principal::AGENT_SCOPES.to_vec();
    scopes.extend(["agents", "shell"]);
    let key = rig.send("/api/credentials", json!({"name":"restorer","scopes":scopes})).await;
    for token in [rig.token.as_str(), key["token"].as_str().unwrap()] {
        crate::fleets::remove_row(&rig, "agents", "worker").await;
        let trash = rig.read("/api/trash").await;
        let entry = trash["trash"].as_array().unwrap().iter().find(|one| one["thing"] == id).unwrap();
        let path = format!("/api/trash/{}/restore", entry["id"].as_str().unwrap());
        let before = rig.mark();
        let (status, answer) = rig.call(Method::POST, &path, Some(token), Some(json!({}))).await;
        assert_eq!(status, StatusCode::OK, "{answer}");
        crate::taken::by_fleet(&rig, before).await;
        rig.send("/api/projects/shop/fleet", json!({})).await;
    }
    let key_id = key["id"].as_str().unwrap();
    let (status, answer) =
        rig.call(Method::DELETE, &format!("/api/credentials/{key_id}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let (status, refused) = rig.post("/api/projects/shop/fleet", json!({})).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(crate::held::said(&refused).contains(&format!("key:{key_id}")), "{refused}");
}

#[cfg(unix)]
#[tokio::test]
async fn restarting_strips_the_agent_permission_lent_to_an_old_fleet() {
    let (mut rig, _) = rig().await;
    crate::fleets::shop(&rig, json!({})).await;
    let fleet = fleet_ids(&rig).await;
    let id = fleet[0].as_str().unwrap();
    let process = rig.node().app.engine.process(id).await.unwrap();
    let key = rig.send("/api/credentials", json!({"name":"planner","scopes":["projects"]})).await;
    let mut old = process.principal;
    old.key = Some(key["id"].as_str().unwrap().to_string());
    old.scopes =
        ["projects", "projects:write", "blueprints:run", "records", "agents", "channels:write", "board"]
            .into_iter()
            .map(str::to_owned)
            .collect();
    rig.stop().await;
    let text = serde_json::to_string(&old).unwrap().replace('\'', "''");
    assert_eq!(crate::upgraded::left_as(&rig, &process.key, &format!("principal = '{text}'")), 1);
    rig.start().await;
    let held = rig.node().app.engine.process(id).await.unwrap().principal;
    assert_eq!(held.key, old.key);
    assert!(held.can("projects") && held.can("agents:read"));
    assert!(!held.can("agents:write"));
}

/// The board keeps the authority of whoever asked for the brief, even
/// when the owner later applies the team (card 1806).
mod brief_board {
    use super::*;
    use crate::fleets::{card, detailed, given};
    use crate::lanes::{committer, git, move_card, rig_whose_agent};
    use crate::simulation::rested;
    use kernel::text::unversioned;
    use std::collections::BTreeSet;

    // The panel's kept key (KEY_SCOPES). It may
    // announce a fleet arrangement, but none of the board's events.
    const SCOPES: &[&str] = &[
        "projects",
        "projects:stop",
        "projects:start",
        "projects:quiet",
        "channels",
        "board",
        "records",
        "search",
        "inbox",
        "columns",
        "agents:read",
        "agents:write",
        "blueprints:read",
        "fleet:read",
        "emit:fleet.arranged",
        "run:std/project",
        "run:std/agent",
        "run:std/board",
        "run:std/docs",
        "run:std/fleet",
        "run:std/cards",
        "run:std/told",
        "run:std/chain",
        "run:std/arrangement",
        "run:std/role",
        "run:std/agent-reactions",
        "run:std/pool",
        "run:std/working",
        "run:std/reviewing",
        "run:std/table",
    ];

    const EVENTS: &[&str] = &[
        "card.finished",
        "cards.measured",
        "after.again",
        "card.freed",
        "after.clear",
        "card.waiting",
        "card.answered",
    ];

    async fn play(owner: bool, play: Play) {
        let rig = if matches!(play, Play::Answered) {
            rig_whose_agent(&[
                "read",
                "where",
                "Without tax.",
                "(",
                "say",
                "DECISION: done",
                ")",
                "say",
                "Include tax?",
                "say",
                "DECISION: ask",
            ])
            .await
        } else {
            rig().await.0
        };
        // Keep the node alive to read its runs even if a prerequisite
        // fails, for example if the question never reaches the card.
        let rig = std::sync::Arc::new(rig);
        let node = rig.clone();
        let result = tokio::spawn(async move { exercise(&node, owner, play).await }).await;
        let refused = report(&rig).await;
        if let Err(failure) = result {
            std::panic::resume_unwind(failure.into_panic());
        }
        assert!(refused.is_empty(), "std/cards was refused {refused:?}");
    }

    async fn shop(rig: &Rig, owner: bool) {
        if owner {
            briefed(rig).await;
        } else {
            // The brief becomes a page, and a small key may not set a
            // factory's pages up: that is done as its owner makes the first.
            rig.send("/api/pages", json!({ "title": "Handbook" })).await;
            let token = key(rig, SCOPES).await;
            let body = json!({"name":"Shop", "brief":"# Shop\n\nA shop that sells shelves."});
            let (status, begun) = step(rig, &token, "project.brief", body).await;
            assert_eq!(status, StatusCode::OK, "{begun}");
            for project in ["shop", "other"] {
                let data = json!({"project":project, "card":format!("{project}-3")});
                let (status, reply) =
                    rig.call(Method::POST, "/api/emit/after.clear", Some(&token), Some(data)).await;
                assert_eq!(status, StatusCode::FORBIDDEN, "{reply}");
            }
        }
        let project = rig.read("/api/projects/shop").await;
        let dir = std::path::Path::new(project["path"].as_str().unwrap());
        git(dir, &["init", "--quiet", "."]);
        committer(dir);
        git(dir, &["add", "-A"]);
        git(dir, &["commit", "--quiet", "--allow-empty", "-m", "first"]);
        let team = r#"kind = "team"
name = "shop"
[[agents]]
title = "worker"
adapter = "writer"
count = 1
role = "worker"
"#;
        done(rig, "team.propose", json!({"project":"shop","team":team})).await;
        done(rig, "team.apply", json!({"project":"shop"})).await;
        // A stage still making its first pass could take a card a second way.
        rested(rig).await;
    }

    /// Read each part separately so a busy fleet cannot push the first
    /// runs out of the window. A failed run may hide later emits.
    async fn report(rig: &Rig) -> BTreeSet<String> {
        let mut cards = BTreeSet::new();
        let all = rig.read("/api/processes?project=shop&limit=500").await;
        for name in ["std/project", "std/board", "std/docs", "std/cards"] {
            let mut refused = BTreeSet::new();
            let mut count = 0;
            for part in all["instances"].as_array().unwrap() {
                if unversioned(part["blueprint"].as_str().unwrap()) != name {
                    continue;
                }
                let id = part["id"].as_str().unwrap();
                let runs = rig.read(&format!("/api/runs?instance={id}&limit=500")).await;
                for run in runs["runs"].as_array().unwrap() {
                    count += 1;
                    let error = run["error"].as_str().unwrap_or_default();
                    eprintln!(
                        "{name} {} {} {} {} {error}",
                        run["id"], run["flow"], run["event"]["topic"], run["status"]
                    );
                    if let Some((_, rest)) = error.split_once("may not say `")
                        && let Some((topic, _)) = rest.split_once('`')
                    {
                        refused.insert(topic.to_owned());
                    }
                }
            }
            eprintln!("{name} ({count} runs) refused {refused:?}");
            if name == "std/cards" {
                assert!(count > 0, "no runs of std/cards found");
                assert!(
                    refused.iter().all(|topic| EVENTS.contains(&topic.as_str())),
                    "outside the seven: {refused:?}"
                );
                cards = refused;
            }
        }
        cards
    }

    enum Play {
        Finished,
        Cleared,
        Answered,
        Alone,
    }

    async fn exercise(rig: &Rig, owner: bool, play: Play) {
        shop(rig, owner).await;
        let first = detailed(rig, "Lay the floor").await;
        detailed(rig, "Paint the walls").await;
        let waits = matches!(play, Play::Finished | Play::Cleared);
        let after = if waits { vec![&first] } else { vec![] };
        let body = json!({"title":"Add a cart", "body":"Show the total.", "fields":{"after":after}});
        let added = rig.send("/api/board/shop/items", body).await;
        let id = added["id"].as_str().unwrap();
        assert_eq!(id, "shop-3");
        if waits {
            move_card(rig, id, "ready", None).await;
            // The row is written before card.waiting is attempted. Waiting
            // for that event would never reach the manual change on a refusal.
            rested(rig).await;
            let waiting = card(rig, id).await;
            assert_eq!(waiting["status"], "ready", "{waiting}");
            assert!(waiting["more"]["waiting"].as_str().is_some_and(|s| s.contains(&first)), "{waiting}");
            assert!(given(rig, "shop-worker-1").await.is_empty());
        }
        if matches!(play, Play::Answered) {
            move_card(rig, id, "ready", None).await;
            rig.event("board.item.updated", |e| {
                e.data["id"] == id && e.data["changed"] == json!(["question"])
            })
            .await;
            assert_eq!(card(rig, id).await["more"]["question"], "Include tax?");
        }

        let mut events = rig.follow_after(rig.mark(), "run.failed,agent.turn.finished");
        match play {
            Play::Finished => move_card(rig, &first, "done", None).await,
            Play::Cleared => {
                let fields = json!({"fields":{"after":[]}});
                let (status, reply) = rig
                    .call(Method::PATCH, &format!("/api/board/items/{id}"), Some(&rig.token), Some(fields))
                    .await;
                assert_eq!(status, StatusCode::OK, "{reply}");
            }
            Play::Answered => {
                rig.send(&format!("/api/records/{id}/comments"), json!({"body":"Without tax."})).await;
            }
            Play::Alone => move_card(rig, id, "ready", None).await,
        }
        let outcome = tokio::time::timeout(crate::PATIENCE, async {
            loop {
                let event = events.next().await.unwrap();
                if event.topic == "agent.turn.finished" && event.data["slot"] == "shop-worker-1" {
                    return "worker finished";
                }
                if event.data["blueprint"].as_str().is_some_and(|s| unversioned(s) == "std/cards") {
                    rested(rig).await;
                    return "std/cards failed";
                }
            }
        })
        .await;
        // A failure alone does not prove that the worker missed its turn.
        let prompts = given(rig, "shop-worker-1").await;
        let now = card(rig, id).await;
        let expected = if matches!(play, Play::Answered) { 2 } else { 1 };
        assert_eq!(prompts.len(), expected, "{outcome:?}, {now}, {prompts:?}");
        assert!(prompts[0].contains("Card shop-3: Add a cart"), "{prompts:?}");
        if matches!(play, Play::Answered) {
            assert!(prompts[1].contains("The answer:\n\nWithout tax."), "{prompts:?}");
        }
    }

    #[tokio::test]
    async fn finishing_the_first_card_releases_the_third() {
        play(false, Play::Finished).await;
    }

    #[tokio::test]
    async fn clearing_after_releases_the_third_card() {
        play(false, Play::Cleared).await;
    }

    #[tokio::test]
    async fn the_worker_is_told_the_answer_on_its_card() {
        play(false, Play::Answered).await;
    }

    #[tokio::test]
    async fn the_owners_board_releases_the_third_card() {
        play(true, Play::Finished).await;
    }

    #[tokio::test]
    async fn a_card_waiting_on_nothing_is_taken() {
        play(false, Play::Alone).await;
    }
}
