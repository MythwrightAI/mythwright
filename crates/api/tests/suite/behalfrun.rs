//! Applying on someone's behalf asks each blueprint's own permission too (card 1348, decision 0033): what an
//! action applies for a blueprint (`project.set_up`, `instance.start`, `compare.start`), what a route applies
//! that it chooses (adding a project and setting one up, saving a setup, a conductor applied again, a
//! comparison and what changes one), what an agent added by hand is set up with and activates, and what an
//! agent's row in a fleet activates. Each is tried with a key that may apply blueprints only by their names
//! (`run:<name>`): let do what it names, and refused another in the words applying it is refused in. Offers,
//! a flag's comparison and an environment's builder are tried where those are (`greeted.rs`, `flags.rs`,
//! `deploys.rs`).

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::held::{key, said};

/// A key that holds what a member holds, but applies blueprints only by these names (`run:<name>`): it reads
/// them and may apply no other.
pub(crate) async fn applying_only(rig: &Rig, runs: &[&str]) -> String {
    let member = kernel::principal::MEMBER_SCOPES.iter().copied().filter(|scope| *scope != "blueprints");
    let holds: Vec<&str> = member.chain(["blueprints:read"]).chain(runs.iter().copied()).collect();
    key(rig, &holds).await
}

/// What applying `blueprint` is refused in, for the key [`applying_only`] makes.
fn refused(blueprint: &str) -> String {
    format!(
        "narrow is not allowed to apply `{blueprint}` (needs `run:{blueprint}`, or `blueprints:run`, which is every \
         blueprint's)"
    )
}

/// A blueprint that stands, hearing messages, and does nothing.
fn stands(name: &str) -> String {
    format!(
        r#"var meta = {{
  name: "{name}", ends: ["on"],
  hears: [{{ name: "heard", on: "channel.message" }}],
}};
function next(view) {{ return {{ end: "on" }}; }}
"#
    )
}

/// The same, as an agent's slot activates one: handed `slot`, the agent's name.
fn activated_one(name: &str) -> String {
    stands(name).replace("ends: [\"on\"],", "ends: [\"on\"], takes: [{ name: \"slot\", kind: \"text\" }],")
}

/// A blueprint that starts the blueprint it is told as an instance of its own, and ends once that has.
const STARTER: &str = r#"
var meta = {
  name: "starter", takes: [{ name: "callee", kind: "text" }], does: ["instance.start"], ends: ["started"],
};
function next(view) {
  var done = (view.done || [])[0];
  if (!done) {
    return { do: [{ key: "start", do: "instance.start", with: { blueprint: view.about.callee, wait: false }, must: true }] };
  }
  return { end: "started" };
}
"#;

/// A blueprint that starts a comparison of the blueprint it is told, whose ways the start names.
const COMPARER: &str = r#"
var meta = {
  name: "comparer", takes: [{ name: "of", kind: "text" }], does: ["compare.start"], ends: ["started"],
};
function next(view) {
  var done = (view.done || [])[0];
  if (!done) {
    return { do: [{ key: "compare", do: "compare.start", with: { name: "ways", of: view.about.of, ways: ["first", "second"] }, must: true }] };
  }
  return { end: "started" };
}
"#;

async fn load(rig: &Rig, source: &str) {
    let (status, loaded) =
        rig.call(Method::POST, "/api/blueprints", Some(&rig.token), Some(json!({ "source": source }))).await;
    assert_eq!(status, StatusCode::OK, "{loaded}");
}

/// Applies `blueprint` with `token` through the route `mw apply` asks, and waits.
async fn apply(rig: &Rig, token: &str, blueprint: &str, more: Value) -> Value {
    let mut asked = json!({ "blueprint": blueprint, "wait": true });
    asked.as_object_mut().unwrap().extend(more.as_object().cloned().unwrap_or_default());
    let (status, applied) = rig.call(Method::POST, "/api/apply", Some(token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    applied
}

/// How a run that was waited for ended, and the errors of its steps.
fn ended(applied: &Value) -> (String, String) {
    let steps = applied["finished"]["steps"].as_array().cloned().unwrap_or_default();
    let errors: Vec<String> =
        steps.iter().filter_map(|step| step["error"].as_str()).map(str::to_string).collect();
    (applied["finished"]["status"].as_str().unwrap_or_default().to_string(), errors.join(" | "))
}

/// The blueprints of the instances alive in `project`, each once.
async fn alive(rig: &Rig, project: &str) -> Vec<String> {
    let live = rig.read(&format!("/api/processes?project={project}&live=true")).await;
    let mut all: Vec<String> = live["instances"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|one| one["blueprint"].as_str())
        .map(|name| name.split('@').next().unwrap_or(name).to_string())
        .collect();
    all.sort();
    all.dedup();
    all
}

#[tokio::test]
async fn a_project_is_set_up_by_one_who_may_apply_each_blueprint_it_takes_by_name_and_given_nothing_for_one_missing()
 {
    let rig = Rig::new().await;
    // A board starts what keeps its cards: that is applied too.
    let board = applying_only(&rig, &["run:std/project", "run:std/board", "run:std/cards"]).await;
    let asked = json!({ "name": "Shop", "set_up": ["board"] });
    let (status, made) = rig.call(Method::POST, "/api/projects", Some(&board), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    assert!(made["set_up"]["board"].is_string(), "given its board: {made}");
    assert!(made["set_up"]["left"].is_null(), "{made}");

    // Asked for a library too, which it may not apply: the project is added, and given nothing, saying why.
    let asked = json!({ "name": "Lab", "set_up": ["board", "docs"] });
    let (status, made) = rig.call(Method::POST, "/api/projects", Some(&board), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let left = made["set_up"]["left"][0].as_str().unwrap_or_default();
    assert!(left.contains(&refused("std/docs")), "{made}");
    assert!(made["set_up"]["board"].is_null(), "nothing was given: {made}");
    assert!(!alive(&rig, "lab").await.contains(&"std/board".to_string()));

    // Given what it is to start with later, the same: what it names alone, and nothing for one it may not apply.
    let (status, given) = rig
        .call(Method::POST, "/api/projects/lab/starts", Some(&board), Some(json!({ "names": ["board"] })))
        .await;
    assert_eq!(status, StatusCode::OK, "{given}");
    assert!(given["board"].is_string(), "{given}");
    let (status, refusal) = rig
        .call(Method::POST, "/api/projects/lab/starts", Some(&board), Some(json!({ "names": ["docs"] })))
        .await;
    assert_eq!((status, said(&refusal)), (StatusCode::FORBIDDEN, refused("std/docs")), "{refusal}");
    assert!(!alive(&rig, "lab").await.contains(&"std/docs".to_string()));

    // Applied by name with rows of its own, what sets a project up asks each row before giving any.
    let rows = json!([{ "name": "notes", "blueprint": "std/docs" }]);
    let applied =
        apply(&rig, &board, "std/project", json!({ "project": "shop", "params": { "rows": rows } })).await;
    let (status, why) = ended(&applied);
    assert_eq!(status, "failed", "{applied}");
    assert!(why.contains(&refused("std/docs")), "{applied}");
    assert!(!alive(&rig, "shop").await.contains(&"std/docs".to_string()));
}

#[tokio::test]
async fn a_setup_is_saved_and_taken_away_only_by_one_who_may_apply_each_blueprint_it_names() {
    let rig = Rig::new().await;
    let rows = json!({ "rows": [{ "name": "notes", "title": "Notes", "blueprint": "std/docs" }] });
    let board = applying_only(&rig, &["run:std/board"]).await;
    let (status, refusal) =
        rig.call(Method::PUT, "/api/setups/notes", Some(&board), Some(rows.clone())).await;
    assert_eq!((status, said(&refusal)), (StatusCode::FORBIDDEN, refused("std/docs")), "{refusal}");
    assert_eq!(rig.read("/api/setups").await["setups"], json!([]));

    let docs = applying_only(&rig, &["run:std/docs"]).await;
    let (status, saved) = rig.call(Method::PUT, "/api/setups/notes", Some(&docs), Some(rows)).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let (status, refusal) = rig.call(Method::DELETE, "/api/setups/notes", Some(&board), None).await;
    assert_eq!((status, said(&refusal)), (StatusCode::FORBIDDEN, refused("std/docs")), "{refusal}");
    let (status, removed) = rig.call(Method::DELETE, "/api/setups/notes", Some(&docs), None).await;
    assert_eq!(status, StatusCode::OK, "{removed}");
}

#[tokio::test]
async fn a_conductor_is_applied_again_by_one_who_may_apply_what_conducts_by_its_name() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let conductor =
        crate::conductors::conducted(&rig, "shop").await["process"]["id"].as_str().unwrap().to_string();
    let other = applying_only(&rig, &["run:std/board"]).await;
    let (status, refusal) =
        rig.call(Method::POST, "/api/conductors/shop/apply", Some(&other), Some(json!({}))).await;
    assert_eq!((status, said(&refusal)), (StatusCode::FORBIDDEN, refused("std/conductor")), "{refusal}");
    let conducts = applying_only(&rig, &["run:std/conductor"]).await;
    let (status, again) =
        rig.call(Method::POST, "/api/conductors/shop/apply", Some(&conducts), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{again}");
    assert_eq!(again["process"].as_str(), Some(conductor.as_str()), "{again}");
}

#[tokio::test]
async fn a_comparison_is_started_and_changed_only_by_one_who_may_apply_each_blueprint_it_starts() {
    let rig = Rig::new().await;
    for name in ["gamma", "delta"] {
        load(&rig, &stands(name)).await;
    }
    let gamma = applying_only(&rig, &["run:gamma"]).await;
    let ways =
        |second: Value| json!({ "name": "ways", "of": "gamma", "ways": [{ "name": "first" }, second] });
    for asked in [
        json!({ "name": "ways", "of": "delta", "ways": [{ "name": "first" }] }),
        // What a way starts in the place of the one it is of is started as much.
        ways(json!({ "name": "second", "blueprint": "delta" })),
    ] {
        let (status, refusal) = rig.call(Method::POST, "/api/comparisons", Some(&gamma), Some(asked)).await;
        assert_eq!((status, said(&refusal)), (StatusCode::FORBIDDEN, refused("delta")), "{refusal}");
    }
    assert_eq!(rig.read("/api/comparisons").await["comparisons"], json!([]));
    let (status, started) = rig
        .call(Method::POST, "/api/comparisons", Some(&gamma), Some(ways(json!({ "name": "second" }))))
        .await;
    assert_eq!(status, StatusCode::OK, "{started}");

    // Its shares, its rule and its end change how it starts what it starts: asked of each by its name.
    let delta = applying_only(&rig, &["run:delta"]).await;
    let shares = json!({ "shares": { "first": 2 } });
    for (method, path, body) in [
        (Method::POST, "/api/comparisons/ways/shares", shares.clone()),
        (Method::PUT, "/api/comparisons/ways/rule", json!({ "rule": null })),
        (Method::POST, "/api/comparisons/ways/end", json!({})),
    ] {
        let (status, refusal) = rig.call(method, path, Some(&delta), Some(body)).await;
        assert_eq!((status, said(&refusal)), (StatusCode::FORBIDDEN, refused("gamma")), "{path}: {refusal}");
    }
    let (status, shared) =
        rig.call(Method::POST, "/api/comparisons/ways/shares", Some(&gamma), Some(shares)).await;
    assert_eq!(status, StatusCode::OK, "{shared}");
    let (status, over) =
        rig.call(Method::POST, "/api/comparisons/ways/end", Some(&gamma), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{over}");
    assert!(over["ended"].is_number(), "{over}");
}

#[tokio::test]
async fn an_action_that_applies_for_a_blueprint_asks_each_it_applies_by_its_name() {
    let rig = Rig::new().await;
    for source in [STARTER, COMPARER, &stands("gamma"), &stands("delta")] {
        load(&rig, source).await;
    }
    // `instance.start`: what it starts, by its name.
    let starts = applying_only(&rig, &["run:starter", "run:gamma"]).await;
    let applied = apply(&rig, &starts, "starter", json!({ "params": { "callee": "gamma" } })).await;
    assert_eq!(ended(&applied).0, "ok", "{applied}");
    let applied = apply(&rig, &starts, "starter", json!({ "params": { "callee": "delta" } })).await;
    let (status, why) = ended(&applied);
    assert_eq!(status, "failed", "{applied}");
    assert!(why.contains(&refused("delta")), "{applied}");

    // `compare.start`: what it compares, by its name.
    let compares = applying_only(&rig, &["run:comparer", "run:gamma"]).await;
    let applied = apply(&rig, &compares, "comparer", json!({ "params": { "of": "delta" } })).await;
    let (status, why) = ended(&applied);
    assert_eq!(status, "failed", "{applied}");
    assert!(why.contains(&refused("delta")), "{applied}");
    assert_eq!(rig.read("/api/comparisons").await["comparisons"], json!([]));
    let applied = apply(&rig, &compares, "comparer", json!({ "params": { "of": "gamma" } })).await;
    assert_eq!(ended(&applied).0, "ok", "{applied}");
    assert_eq!(rig.read("/api/comparisons/ways").await["comparison"]["of"], "gamma");
}

#[tokio::test]
async fn an_agent_added_by_hand_asks_what_sets_it_up_and_what_it_activates_each_by_its_name() {
    let rig = Rig::new().await;
    let asked = json!({ "name": "helper", "instructions": "Be brief.", "role": "scout" });
    // It activates what ships for every agent, applied as whoever adds it: asked before anything is applied.
    let agent = applying_only(&rig, &["run:std/agent"]).await;
    let (status, refusal) = rig.call(Method::POST, "/api/agents", Some(&agent), Some(asked.clone())).await;
    assert_eq!(
        (status, said(&refusal)),
        (StatusCode::FORBIDDEN, refused("std/agent-reactions")),
        "{refusal}"
    );
    let listed = rig.read("/api/agents").await;
    assert!(!listed["agents"].as_array().unwrap().iter().any(|one| one["name"] == "helper"), "{listed}");
    let reacts = applying_only(&rig, &["run:std/agent-reactions"]).await;
    let (status, refusal) = rig.call(Method::POST, "/api/agents", Some(&reacts), Some(asked.clone())).await;
    assert_eq!((status, said(&refusal)), (StatusCode::FORBIDDEN, refused("std/agent")), "{refusal}");
    let both = applying_only(&rig, &["run:std/agent", "run:std/agent-reactions"]).await;
    let (status, added) = rig.call(Method::POST, "/api/agents", Some(&both), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{added}");
}

/// The blueprints running for the agent `name` that its slot activates, by name.
async fn activated(rig: &Rig, name: &str) -> Vec<String> {
    let all = rig.read("/api/agents").await;
    let found = all["agents"].as_array().unwrap().iter().find(|agent| agent["name"] == name).cloned();
    let running = found.unwrap_or_else(|| panic!("no agent {name}: {all}"))["activates"]["running"].clone();
    let names = running.as_array().cloned().unwrap_or_default();
    names.iter().filter_map(|one| one["blueprint"].as_str()).map(str::to_string).collect()
}

#[tokio::test]
async fn what_a_fleets_row_activates_is_written_by_one_who_may_apply_each_blueprint_it_names() {
    let (rig, _) = crate::fleets::rig().await;
    for name in ["noted", "other"] {
        load(&rig, &activated_one(name)).await;
    }
    let project = rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let dir = std::path::PathBuf::from(project["path"].as_str().unwrap());
    for args in [
        &["init", "--quiet", "."][..],
        &["config", "user.name", "Ada"],
        &["config", "user.email", "ada@example.com"],
        &["add", "-A"],
        &["commit", "--quiet", "-m", "first"],
    ] {
        crate::lanes::git(&dir, args);
    }
    let board = json!({ "project": "shop", "params": { "columns": ["ready", "doing", "review", "done"] } });
    assert_eq!(ended(&apply(&rig, &rig.token, "std/board", board).await).0, "ok");
    let agents =
        json!([{ "title": "worker", "role": "worker", "adapter": "writer", "activates": ["noted"] }]);
    let params = crate::fleets::params(json!({ "agents": agents, "stages": [] }));
    let fleet = apply(&rig, &rig.token, "std/fleet", json!({ "project": "shop", "params": params })).await;
    assert_eq!(ended(&fleet).0, "ok", "{fleet}");
    assert_eq!(activated(&rig, "shop-worker-1").await, ["noted"]);
    let row = crate::fleets::row(&rig, "agents", "worker").await;
    let change = |token: String, fields: Value| {
        let (rig, row) = (&rig, &row);
        async move {
            let body = json!({ "fields": fields });
            rig.call(Method::PATCH, &format!("/api/records/{row}"), Some(&token), Some(body)).await
        }
    };

    // One that may apply what the row names changes it, and is refused naming another, in applying's words.
    let noted = applying_only(&rig, &["run:noted"]).await;
    let (status, changed) = change(noted.clone(), json!({ "rank": 2 })).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    let (status, refusal) = change(noted.clone(), json!({ "activates": ["noted", "other"] })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refusal}");
    assert_eq!(said(&refusal), format!("writing `other` into `activates` of `agents`: {}", refused("other")));
    // What ships for every agent is a blueprint like any other: `none` stops it, `usual` starts it.
    let (status, refusal) = change(noted.clone(), json!({ "activates": ["none"] })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refusal}");
    assert!(said(&refusal).contains(&refused("std/agent-reactions")), "{refusal}");
    let (status, refusal) = change(noted.clone(), json!({ "activates": [] })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refusal}");
    assert_eq!(
        said(&refusal),
        format!(
            "leaving `activates` of `agents` empty, which stands for `usual`: {}",
            refused("std/agent-reactions")
        )
    );

    // While the row names it, changing anything of the row takes it.
    let other = applying_only(&rig, &["run:other"]).await;
    let (status, refusal) = change(other, json!({ "rank": 3 })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refusal}");
    assert!(said(&refusal).contains("is changed only by whoever holds `run:noted`"), "{refusal}");

    let both = applying_only(&rig, &["run:noted", "run:other", "run:std/agent-reactions"]).await;
    let (status, changed) = change(both, json!({ "activates": ["usual", "other"] })).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    // Brought to the row as the fleet hears it changed, as whoever applied the fleet.
    rig.event("instance.started", |event| {
        event.data["blueprint"].as_str().is_some_and(|name| name.split('@').next() == Some("other"))
    })
    .await;
    assert!(activated(&rig, "shop-worker-1").await.contains(&"other".to_string()));
}
