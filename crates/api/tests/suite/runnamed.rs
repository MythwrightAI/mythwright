//! Permission to apply one blueprint by its name (`run:<name>`), beside
//! permission to apply any (`blueprints:run`), and what a blueprint says
//! whoever applies it holds (`requires`), held at every way one is applied
//! (card 282): the route `mw apply` asks, applying an instance again, a
//! step that calls one, an instance taken up after a restart, and what a
//! fleet's rows start. Each tried with a key that holds less.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::held::{key, said};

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

/// A blueprint that ends as soon as it is begun.
fn ends(name: &str) -> String {
    format!(
        "var meta = {{ name: \"{name}\", ends: [\"done\"] }};\nfunction next(view) {{ return {{ end: \"done\" }}; }}\n"
    )
}

/// A blueprint that needs more than its steps show: whoever applies it holds `http:send`.
const GUARDED: &str = r#"
var meta = { name: "guarded", ends: ["done"], requires: ["http:send"] };
function next(view) { return { end: "done" }; }
"#;

/// A blueprint that calls the blueprint it is told, and ends once that has.
const CALLER: &str = r#"
var meta = { name: "caller", takes: [{ name: "callee", kind: "text" }], ends: ["called"] };
function next(view) {
  var done = (view.done || [])[0];
  if (!done) return { do: [{ key: "callee", do: "call", with: { blueprint: view.about.callee }, must: true }] };
  return { end: "called" };
}
"#;

async fn load(rig: &Rig, source: &str) {
    let (status, loaded) =
        rig.call(Method::POST, "/api/blueprints", Some(&rig.token), Some(json!({ "source": source }))).await;
    assert_eq!(status, StatusCode::OK, "{loaded}");
}

/// Applies `blueprint` with `token` through the route `mw apply` asks.
async fn apply(rig: &Rig, token: &str, blueprint: &str, params: Value) -> (StatusCode, Value) {
    let asked = json!({ "blueprint": blueprint, "params": params, "wait": true });
    rig.call(Method::POST, "/api/apply", Some(token), Some(asked)).await
}

/// Applies the instance `id` again as it is, with `token`.
async fn again(rig: &Rig, token: &str, id: &str) -> (StatusCode, Value) {
    rig.call(Method::POST, &format!("/api/processes/{id}/apply"), Some(token), Some(json!({}))).await
}

#[tokio::test]
async fn a_key_that_may_run_one_blueprint_applies_it_and_applies_it_again_and_no_other() {
    let rig = Rig::new().await;
    for name in ["alpha", "beta"] {
        load(&rig, &stands(name)).await;
    }
    let alpha = key(&rig, &["run:alpha"]).await;
    let (status, applied) = apply(&rig, &alpha, "alpha", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    let instance = applied["instance"].as_str().unwrap().to_string();
    let shown = rig.read(&format!("/api/processes/{instance}")).await;
    assert_eq!(shown["instance"]["status"], "active", "{shown}");
    let (status, again_applied) = again(&rig, &alpha, &instance).await;
    assert_eq!(status, StatusCode::OK, "{again_applied}");

    // Another blueprint is refused, saying the scope it takes, and nothing of it is started.
    let (status, refused) = apply(&rig, &alpha, "beta", json!({})).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert_eq!(
        said(&refused),
        "narrow is not allowed to apply `beta` (needs `run:beta`, or `blueprints:run`, which is every blueprint's)"
    );
    let beta = rig.send("/api/apply", json!({ "blueprint": "beta" })).await["instance"]
        .as_str()
        .unwrap()
        .to_string();
    let (status, refused) = again(&rig, &alpha, &beta).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("(needs `run:beta`"), "{refused}");

    // A key that may run none is told what applying takes, as it always was.
    let none = key(&rig, &["blueprints:read"]).await;
    let (status, refused) = apply(&rig, &none, "alpha", json!({})).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert_eq!(said(&refused), "narrow is not allowed to do this (needs `blueprints:run`)");

    // Whoever may apply every blueprint holds each one's, and so makes a key of it.
    let (status, made) = rig
        .call(
            Method::POST,
            "/api/credentials",
            Some(&alpha),
            Some(json!({ "name": "more", "scopes": ["run:beta"] })),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "a key holds no more than its maker: {made}");
    let applies = key(&rig, &["blueprints:run"]).await;
    let (status, made) = rig
        .call(
            Method::POST,
            "/api/credentials",
            Some(&applies),
            Some(json!({ "name": "one", "scopes": ["run:beta"] })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    // A blueprint is named whole: no pattern stands in for several.
    let (status, refused) = rig
        .call(
            Method::POST,
            "/api/credentials",
            Some(&rig.token),
            Some(json!({ "name": "many", "scopes": ["run:std/*"] })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(said(&refused).contains("`run:std/*` names no blueprint"), "{refused}");
}

#[tokio::test]
async fn a_blueprint_that_requires_more_than_its_steps_show_is_refused_to_whoever_lacks_it_however_they_may_apply()
 {
    let rig = Rig::new().await;
    load(&rig, GUARDED).await;
    let applies = key(&rig, &["blueprints:run"]).await;
    let (status, refused) = apply(&rig, &applies, "guarded", json!({})).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(
        said(&refused)
            .contains("is not allowed to apply `guarded`: it requires `http:send` of whoever applies it"),
        "{refused}"
    );
    let listed = rig.read("/api/processes").await;
    let all = listed["instances"].as_array().or(listed.as_array()).cloned().unwrap_or_default();
    assert!(
        !all.iter().any(|one| one["blueprint"] == "guarded" || one["behaviour"] == "guarded"),
        "{listed}"
    );

    let named = key(&rig, &["run:guarded", "http:send"]).await;
    let (status, applied) = apply(&rig, &named, "guarded", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");

    // Said of a scope nobody can be asked for, it is refused as it is loaded.
    for (requires, why) in [
        ("secrets:write", "which is not a scope this factory checks"),
        ("elevated:erase", "which is held only by a person for a few minutes"),
    ] {
        let wrong = GUARDED.replace("http:send", requires);
        let (status, refused) = rig
            .call(Method::POST, "/api/blueprints", Some(&rig.token), Some(json!({ "source": wrong })))
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
        assert!(said(&refused).contains(why), "{refused}");
    }
}

#[tokio::test]
async fn a_step_that_calls_a_blueprint_is_held_to_what_its_applier_may_run_by_name_and_to_what_that_requires()
{
    let rig = Rig::new().await;
    for source in [CALLER, &ends("gamma"), &ends("delta"), GUARDED] {
        load(&rig, source).await;
    }
    let caller = key(&rig, &["run:caller", "run:gamma"]).await;
    let (status, applied) = apply(&rig, &caller, "caller", json!({ "callee": "gamma" })).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");

    let failed = |applied: &Value| {
        let steps = applied["finished"]["steps"].as_array().cloned().unwrap_or_default();
        let errors: Vec<String> =
            steps.iter().filter_map(|step| step["error"].as_str()).map(str::to_string).collect();
        (applied["finished"]["status"].as_str().unwrap_or_default().to_string(), errors.join(" | "))
    };
    let (status, applied) = apply(&rig, &caller, "caller", json!({ "callee": "delta" })).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    let (ended, why) = failed(&applied);
    assert_eq!(ended, "failed", "{applied}");
    assert!(why.contains("is not allowed to apply `delta` (needs `run:delta`"), "{applied}");

    // Whoever may apply any blueprint and lacks what the one called requires: the step is refused.
    let applies = key(&rig, &["blueprints:run"]).await;
    let (status, applied) = apply(&rig, &applies, "caller", json!({ "callee": "guarded" })).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    let (ended, why) = failed(&applied);
    assert_eq!(ended, "failed", "{applied}");
    assert!(why.contains("it requires `http:send` of whoever applies it"), "{applied}");
}

#[tokio::test]
async fn an_instance_applied_with_one_blueprints_permission_is_taken_up_after_a_restart_and_held_to_it() {
    let mut rig = Rig::new().await;
    load(&rig, &stands("alpha")).await;
    let alpha = key(&rig, &["run:alpha"]).await;
    let other = key(&rig, &["run:beta"]).await;
    let applies = key(&rig, &["blueprints:run"]).await;
    let (status, applied) = apply(&rig, &alpha, "alpha", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    let instance = applied["instance"].as_str().unwrap().to_string();
    let (status, applied) = apply(&rig, &applies, "alpha", json!({})).await;
    assert_eq!(status, StatusCode::OK, "applied over by whoever may apply any: {applied}");

    // Its next version requires more than whoever applies it held; the daemon starts again.
    let more = stands("alpha").replace("ends: [\"on\"],", "ends: [\"on\"], requires: [\"http:send\"],");
    load(&rig, &more).await;
    rig.restart().await;
    let shown = rig.read(&format!("/api/processes/{instance}")).await;
    assert_eq!(shown["instance"]["status"], "active", "taken up as it was: {shown}");

    let (status, refused) = again(&rig, &other, &instance).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("(needs `run:alpha`"), "{refused}");
    let (status, refused) = rig
        .call(
            Method::POST,
            &format!("/api/processes/{instance}/apply"),
            Some(&applies),
            Some(json!({ "take": true })),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("it requires `http:send` of whoever applies it"), "{refused}");
    let shown = rig.read(&format!("/api/processes/{instance}")).await;
    assert_eq!(shown["instance"]["status"], "active", "nothing was changed: {shown}");
}

/// A blueprint an agent's slot may activate that requires `http:send` of whoever applies it: it stands, and does
/// nothing.
const WATCHED: &str = r#"
var meta = {
  name: "watched", takes: [{ name: "slot", kind: "text" }], ends: ["on"], requires: ["http:send"],
  hears: [{ name: "begun", on: "agent.turn.started", scope: "fleet", where: { slot: "${params.slot}" } }],
};
function next(view) { return { end: "on" }; }
"#;

/// The blueprints running for the agent `name` that its slot activates, by name.
async fn activated(rig: &Rig, name: &str) -> Vec<String> {
    let all = rig.read("/api/agents").await;
    let found = all["agents"].as_array().unwrap().iter().find(|agent| agent["name"] == name).cloned();
    let running = found.unwrap_or_else(|| panic!("no agent {name}: {all}"))["activates"]["running"].clone();
    let names = running.as_array().cloned().unwrap_or_default();
    names.iter().filter_map(|one| one["blueprint"].as_str()).map(str::to_string).collect()
}

#[tokio::test]
async fn what_a_fleets_row_starts_is_applied_as_whoever_applied_the_fleet_and_held_to_what_it_requires() {
    let (rig, _) = crate::fleets::rig().await;
    load(
        &rig,
        &stands("noted")
            .replace("ends: [\"on\"],", "ends: [\"on\"], takes: [{ name: \"slot\", kind: \"text\" }],"),
    )
    .await;
    load(&rig, WATCHED).await;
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
    let board = json!({ "blueprint": "std/board", "project": "shop", "params": { "columns": ["ready", "doing", "review", "done"] }, "wait": true });
    assert_eq!(rig.send("/api/apply", board).await["finished"]["status"], "ok");

    // Applied by a member's key, which may apply every blueprint and may not send off the machine.
    let holds: Vec<&str> = kernel::principal::MEMBER_SCOPES.iter().copied().chain(["shell"]).collect();
    let member = key(&rig, &holds).await;
    let agents =
        json!([{ "title": "worker", "role": "worker", "adapter": "writer", "activates": ["noted"] }]);
    let params = crate::fleets::params(json!({ "agents": agents, "stages": [] }));
    let asked = json!({ "blueprint": "std/fleet", "project": "shop", "params": params, "wait": true });
    let (status, applied) = rig.call(Method::POST, "/api/apply", Some(&member), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    assert_eq!(activated(&rig, "shop-worker-1").await, ["noted"]);

    // The row changed to name one that requires what the fleet's applier does not hold: it is not started.
    let row = crate::fleets::row(&rig, "agents", "worker").await;
    let body = json!({ "fields": { "activates": ["watched"] } });
    let (status, changed) =
        rig.call(Method::PATCH, &format!("/api/records/{row}"), Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    // The fleet does not take it, and says why where it reports.
    let told = rig
        .event("channel.message", |event| {
            event.data["body"].as_str().is_some_and(|body| body.contains("The fleet did not take the change"))
        })
        .await;
    let body = told.data["body"].as_str().unwrap_or_default().to_string();
    assert!(body.contains("it requires `http:send` of whoever applies it"), "{body}");
    assert!(!activated(&rig, "shop-worker-1").await.contains(&"watched".to_string()));
}

#[tokio::test]
async fn the_meta_says_one_blueprints_area_is_a_part_of_applying_any_and_whoever_holds_that_gives_it_to_an_agent()
 {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop" })).await;
    rig.send("/api/agents", json!({ "name": "builder", "project": "shop" })).await;
    // What a client offers is what the daemon says: the area of one blueprint is a part of applying any.
    let (_, meta) = rig.call(Method::GET, "/api/meta", Some(&rig.token), None).await;
    let areas = meta["scopes"].as_array().unwrap();
    let run = areas.iter().find(|area| area["area"] == "run").unwrap();
    assert_eq!(run["part_of"], "blueprints:run", "{run}");
    // And writing a project's files is a part of changing projects (card 1379, `fileswrite.rs`); nothing else is.
    let files = areas.iter().find(|area| area["area"] == "files").unwrap();
    assert_eq!(files["part_of"], "projects:write", "{files}");
    assert!(
        areas
            .iter()
            .filter(|area| area["area"] != "run" && area["area"] != "files")
            .all(|area| area.get("part_of").is_none()),
        "{meta}"
    );

    // The owner holds it with what it is a part of, though no scope of theirs names it, and gives it.
    let owner = rig.read("/api/me").await;
    let theirs: Vec<&str> =
        owner["principal"]["scopes"].as_array().unwrap().iter().filter_map(|scope| scope.as_str()).collect();
    assert!(!theirs.iter().any(|scope| *scope == "run" || scope.starts_with("run:")), "{owner}");
    let give = |scopes: Value| json!({ "scopes": scopes });
    let (status, given) =
        rig.call(Method::PATCH, "/api/agents/builder", Some(&rig.token), Some(give(json!(["run"])))).await;
    assert_eq!(status, StatusCode::OK, "{given}");
    assert_eq!(given["scopes"], json!(["run"]), "{given}");

    // So does a key that holds applying any and changing agents, and one that only reads blueprints is refused it.
    let applies = key(&rig, &["agents", "blueprints:run"]).await;
    let (status, given) = rig
        .call(Method::PATCH, "/api/agents/builder", Some(&applies), Some(give(json!(["run:std/agent"]))))
        .await;
    assert_eq!(status, StatusCode::OK, "{given}");
    let reads = key(&rig, &["agents", "blueprints:read"]).await;
    let (status, refused) =
        rig.call(Method::PATCH, "/api/agents/builder", Some(&reads), Some(give(json!(["run"])))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
}
