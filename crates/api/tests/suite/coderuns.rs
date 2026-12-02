//! A page's blocks of code, run by the daemon behind a wall the system
//! really holds (`ran`): what a block prints is kept with its page, a C
//! block is built and run, the network is not there, a loop is stopped at
//! its time, a block somebody else wrote is asked of once, and with the
//! package that says the runners not installed nothing answers at all.
//!
//! Which package that is, is found by what it brings, never by its name.
//! Where the system holds no wall, or has no toolchain for a language, a
//! test says so and holds nothing to it.
#![cfg(unix)]

use std::path::PathBuf;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// A factory offered the packages kept beside the application, holding the system's walls.
async fn factory() -> Rig {
    let rig = Rig::with("api-code", |config, _| {
        config.walls = None;
        config.packages_dir = Some(PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../extensions")));
    })
    .await;
    Rig::owned(rig).await
}

/// The package of `list` (`packages` installed, or `offered`) that says runners.
pub(crate) async fn runners_package(rig: &Rig, list: &str) -> Option<String> {
    let packages = rig.read("/api/packages").await;
    packages[list]
        .as_array()?
        .iter()
        .find(|package| !package["runners"].is_null())
        .map(|package| package["name"].as_str().unwrap().to_string())
}

/// Turns running blocks on, as Settings and `code on` do: its status.
async fn turned_on(rig: &Rig) -> Value {
    let name = runners_package(rig, "offered").await.expect("a package that says runners is offered");
    rig.send("/api/packages", json!({ "name": name })).await;
    rig.read("/api/code").await
}

/// A factory with running blocks on, where the wall is held and `languages` can each run; nothing,
/// said, where they cannot.
pub(crate) async fn ready(languages: &[&str]) -> Option<Rig> {
    if let Err(why) = api::Walls::system().can() {
        println!("skipped: this system holds no wall ({why})");
        return None;
    }
    let rig = factory().await;
    let status = turned_on(&rig).await;
    assert_eq!(status["wall"]["held"], true, "{status}");
    for language in languages {
        let runner = status["runners"]
            .as_array()
            .unwrap()
            .iter()
            .find(|runner| runner["languages"].as_array().unwrap().contains(&json!(language)))
            .unwrap_or_else(|| panic!("a runner runs {language}: {status}"));
        if runner["ready"] != true {
            println!("skipped: {}", runner["why"]);
            return None;
        }
    }
    Some(rig)
}

/// A topic whose article is `body`: its page.
pub(crate) async fn page(rig: &Rig, title: &str, body: &str) -> String {
    let made = rig.send("/api/pages", json!({ "title": title, "body": body })).await;
    format!("topic:{}", made["id"].as_str().unwrap())
}

/// Runs a block as the owner: what the daemon answered.
pub(crate) async fn run(rig: &Rig, body: Value) -> Value {
    rig.send("/api/code/run", body).await
}

#[tokio::test]
async fn a_python_block_runs_behind_the_wall_and_its_output_is_kept_with_its_page() {
    let Some(rig) = ready(&["python"]).await else { return };
    // The factory's own database, which a block never sees.
    let journal = rig.config.data_dir.join("journal.db").display().to_string();
    let body = format!(
        "# Sums\n\nIt prints this:\n\n```python\nimport os\nprint('hello', 6 * 7)\nprint(os.path.exists({journal:?}))\n```\n"
    );
    let page = page(&rig, "Sums", &body).await;
    let mark = rig.mark();
    let ran = run(&rig, json!({ "page": page, "block": 0 })).await;
    let outcome = &ran["run"]["outcome"];
    // It printed what the page says, and the factory's own data was not there to see.
    assert_eq!(outcome["output"], "hello 42\nFalse\n", "{ran}");
    assert_eq!((outcome["exit"].clone(), outcome["walled"].clone()), (json!(0), json!(true)), "{ran}");
    assert!(outcome["stopped"].is_null(), "{ran}");
    let said = rig.event("code.ran", |event| event.seq > mark).await;
    assert_eq!((said.data["page"].as_str(), said.data["block"].as_i64()), (Some(page.as_str()), Some(0)));

    // Kept with the page: who ran it, when, and what it printed.
    let kept = rig.read(&format!("/api/code/runs?page={page}")).await;
    let runs = kept["runs"].as_array().unwrap();
    assert_eq!(runs.len(), 1, "{kept}");
    assert_eq!(
        (runs[0]["who"].as_str(), runs[0]["outcome"]["output"].as_str()),
        (Some("Ada"), Some("hello 42\nFalse\n"))
    );
    assert_eq!(kept["shown"], "all");

    // Edited and run again, the block's run is the new one.
    let edited =
        run(&rig, json!({ "page": page, "block": 0, "language": "python", "code": "print('again')" })).await;
    assert_eq!(edited["run"]["outcome"]["output"], "again\n", "{edited}");
    let kept = rig.read(&format!("/api/code/runs?page={page}")).await;
    assert_eq!(kept["runs"][0]["code"], "print('again')", "{kept}");
}

#[tokio::test]
async fn a_c_block_is_built_and_run_and_one_that_does_not_build_says_so() {
    let Some(rig) = ready(&["c"]).await else { return };
    let body = "```c\n#include <stdio.h>\nint main(void) { printf(\"%d\\n\", 6 * 7); return 3; }\n```\n\n```c\nint main(void) { return nothing; }\n```\n";
    let page = page(&rig, "In C", body).await;
    let ran = run(&rig, json!({ "page": page, "block": 0 })).await;
    let outcome = &ran["run"]["outcome"];
    assert_eq!((outcome["output"].as_str(), outcome["exit"].as_i64()), (Some("42\n"), Some(3)), "{ran}");
    assert_eq!(outcome["stage"], "run");
    assert!(outcome["built_ms"].is_u64(), "{ran}");

    let broken = run(&rig, json!({ "page": page, "block": 1 })).await;
    let outcome = &broken["run"]["outcome"];
    assert_eq!(outcome["stage"], "build", "{broken}");
    assert!(outcome["stopped"].as_str().unwrap().starts_with("It did not build"), "{broken}");
    assert!(outcome["errors"].as_str().unwrap().contains("nothing"), "{broken}");
}

#[tokio::test]
async fn a_block_reaches_no_network_not_even_the_daemon_that_runs_it() {
    let Some(rig) = ready(&["python"]).await else { return };
    let port = rig.url.rsplit(':').next().unwrap().trim_end_matches('/').to_string();
    let code = format!(
        "import socket\ntry:\n    socket.create_connection(('127.0.0.1', {port}), timeout=3)\n    print('reached')\nexcept OSError as err:\n    print('refused', type(err).__name__)\n"
    );
    let page = page(&rig, "Reaching out", "Nothing yet.").await;
    let ran = run(&rig, json!({ "page": page, "block": 0, "language": "python", "code": code })).await;
    let output = ran["run"]["outcome"]["output"].as_str().unwrap();
    assert!(output.starts_with("refused"), "{ran}");
}

#[tokio::test]
async fn a_block_that_runs_on_and_on_is_stopped_at_its_time_limit_with_a_sentence() {
    let Some(rig) = ready(&["python"]).await else { return };
    let page = page(&rig, "Forever", "```python\nwhile True:\n    pass\n```\n").await;
    let ran = run(&rig, json!({ "page": page, "block": 0, "seconds": 1 })).await;
    let outcome = &ran["run"]["outcome"];
    assert!(outcome["exit"].is_null(), "{ran}");
    assert!(outcome["stopped"].as_str().unwrap().starts_with("Stopped after 1 second:"), "{ran}");
    assert!(outcome["ms"].as_u64().unwrap() < 10_000, "stopped at its second, not its runner's ten: {ran}");
}

#[tokio::test]
async fn a_block_of_a_page_somebody_else_wrote_is_asked_of_once_before_it_runs() {
    let Some(rig) = ready(&["python"]).await else { return };
    // The topics are set up by the owner's first; then Grace, a member, writes one.
    page(&rig, "First", "Ours.").await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let code = rig.send("/api/invites", json!({})).await["code"].as_str().unwrap().to_string();
    let grace =
        json!({ "email": "grace@example.com", "name": "Grace", "password": "correct horse", "invite": code });
    let (status, grace) = rig.call(Method::POST, "/api/auth/register", None, Some(grace)).await;
    assert_eq!(status, StatusCode::OK, "{grace}");
    let token = grace["token"].as_str().unwrap();
    let body = json!({ "title": "Grace's", "body": "```python\nprint('from grace')\n```\n" });
    let (status, made) = rig.call(Method::POST, "/api/pages", Some(token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let page = format!("topic:{}", made["id"].as_str().unwrap());

    let asked = run(&rig, json!({ "page": page, "block": 0 })).await;
    assert_eq!(asked["asks"], "theirs", "{asked}");
    assert!(asked["said"].as_str().unwrap().contains("Somebody else wrote on this page"), "{asked}");
    let kept = rig.read(&format!("/api/code/runs?page={page}")).await;
    assert_eq!(kept["runs"], json!([]), "nothing ran: {kept}");

    let ran = run(&rig, json!({ "page": page, "block": 0, "allow": ["theirs"] })).await;
    assert_eq!(ran["run"]["outcome"]["output"], "from grace\n", "{ran}");
    // Asked once: the same block is run again with nothing asked.
    let again = run(&rig, json!({ "page": page, "block": 0 })).await;
    assert_eq!(again["run"]["outcome"]["output"], "from grace\n", "{again}");
    // A block of her page that Ada has not allowed as it is now is asked of again.
    let changed =
        run(&rig, json!({ "page": page, "block": 0, "language": "python", "code": "print('changed')" }))
            .await;
    assert_eq!(
        changed["run"]["outcome"]["output"], "changed\n",
        "typed by Ada herself, not saved: {changed}"
    );
}

/// That every route of running blocks answers that it is off (whether it is on with `off`, the rest refused), and no action runs a block.
async fn refused(rig: &Rig) {
    let off = |status: StatusCode, said: &Value| {
        assert_eq!(status, StatusCode::NOT_FOUND, "{said}");
        assert!(said.to_string().contains("Running blocks of code is off"), "{said}");
    };
    // Whether it is on is answered, and says it is off with the same sentence: a page asking is not told "not found".
    let (status, said) = rig.get("/api/code").await;
    assert_eq!(status, StatusCode::OK, "{said}");
    assert!(said["off"].as_str().is_some_and(|off| off.contains("Running blocks of code is off")), "{said}");
    let (status, said) = rig.get("/api/code/runs?page=topic:x").await;
    off(status, &said);
    let (status, said) = rig.post("/api/code/run", json!({ "page": "topic:x", "block": 0 })).await;
    off(status, &said);
    let shown = Some(json!({ "shown": "own" }));
    let (status, said) = rig.call(Method::PUT, "/api/code/projects/shop", Some(&rig.token), shown).await;
    off(status, &said);
    let actions = rig.read("/api/actions").await.to_string();
    assert!(!actions.contains("code.run"), "no action runs a block while it is off");
}

#[tokio::test]
async fn with_the_package_that_says_runners_not_installed_no_route_of_running_blocks_answers() {
    let rig = factory().await;
    refused(&rig).await;

    let status = turned_on(&rig).await;
    assert!(!status["runners"].as_array().unwrap().is_empty(), "{status}");
    assert!(rig.read("/api/actions").await.to_string().contains("code.run"));

    // Taken away again, it is gone.
    let name = runners_package(&rig, "packages").await.unwrap();
    let (status, said) =
        rig.call(Method::DELETE, &format!("/api/packages/{name}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    refused(&rig).await;
}

/// A blueprint that runs a block where running blocks is on, and goes on without where it is not: `code.run` named
/// as one it uses only where it is, with a case of its meta that holds it to that.
const CHECKER: &str = r#"
var NOT_HERE = "`code.run` is not here, and this blueprint uses it only where it is: it is off";
var meta = {
  name: "checker",
  does: ["record.get", "code.run?"],
  holds: ["extensions"],
  ends: ["ran", "without"],
  cases: [{
    name: "with no code run here, it goes on without",
    view: { done: [{ key: "run", do: "code.run", status: "failed", why: NOT_HERE }] },
    answer: { end: "without", said: { why: NOT_HERE } },
  }],
};
function next(view) {
  var decided = [{ key: "run", do: "code.run", with: { page: "topic:nothing", block: 0 } }];
  var one = (view.done || [])[0];
  if (!one || one.status === "in hand") return { do: decided };
  if (one.status === "failed") return { end: "without", said: { why: one.why } };
  return { end: "ran" };
}
"#;

/// What loading `source` answered, refused or not.
async fn loading(rig: &Rig, source: String) -> (StatusCode, String) {
    let (status, said) = rig.post("/api/blueprints", json!({ "source": source, "file": "checker.js" })).await;
    (status, said.to_string())
}

#[tokio::test]
async fn a_blueprint_loads_and_runs_without_an_action_it_uses_only_where_it_is_and_says_whether_it_is_here() {
    let rig = factory().await;
    // Named plainly, it is refused where running blocks is off; named twice, refused as any name said twice.
    let (status, said) = loading(&rig, CHECKER.replace("\"code.run?\"", "\"code.run\"")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said.contains("may decide `code.run`"), "{said}");
    let (status, said) = loading(&rig, CHECKER.replace("\"record.get\"", "\"code.run\"")).await;
    assert!(status == StatusCode::BAD_REQUEST && said.contains("names `code.run` twice"), "{said}");

    // Named as one it uses only where it is, it loads, its case held, and says it is not here.
    let (status, said) = loading(&rig, CHECKER.to_string()).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let shown = rig.read("/api/blueprints/checker").await;
    let meta = &shown["versions"][0]["meta"];
    assert_eq!((meta["optional"].clone(), meta["here"].clone()), (json!(["code.run"]), json!([])), "{shown}");
    assert!(meta["does"].as_array().unwrap().contains(&json!("code.run")), "{shown}");
    // Deciding it fails that decision with why, which the blueprint answers.
    let checked = json!({ "blueprint": "checker", "key": "off", "wait": true });
    let applied = rig.send("/api/apply", checked).await;
    assert_eq!(
        applied["finished"]["outputs"]["why"]
            .as_str()
            .map(|why| why.contains("Running blocks of code is off")),
        Some(true),
        "{applied}"
    );
    let why = applied["finished"]["outputs"]["why"].as_str().unwrap_or_default();
    assert!(
        why.starts_with("`code.run` is not here, and this blueprint uses it only where it is: "),
        "{why}"
    );

    // Turned on, it is here, and is decided as any action: what it says now is the run's, not that it is not here.
    turned_on(&rig).await;
    let shown = rig.read("/api/blueprints/checker").await;
    assert_eq!(shown["versions"][0]["meta"]["here"], json!(["code.run"]), "{shown}");
    let applied = rig.send("/api/apply", json!({ "blueprint": "checker", "key": "on", "wait": true })).await;
    let why = applied["finished"]["outputs"]["why"].as_str().unwrap_or_default();
    assert!(!why.is_empty() && !why.contains("is not here"), "{applied}");

    // What it takes is held by what the blueprint holds, since nobody vouched for it as it was loaded where it was not.
    let unheld =
        CHECKER.replace("holds: [\"extensions\"],", "").replace("name: \"checker\"", "name: \"unheld\"");
    let (status, said) = loading(&rig, unheld).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said.contains("add `extensions:") && said.contains("to its `holds`"), "{said}");
}
