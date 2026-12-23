//! What a package brings besides an agent, as it is installed: its
//! actions and blueprints; and what a package from before still says of
//! blueprints in the language of 0.1.0, which nothing runs, passed over
//! and said once.
//!
//! The package here is made up, for a product there is not. The real ones
//! kept beside the application are held to their own examples elsewhere.

use reqwest::{Method, StatusCode};
use serde_json::json;

use crate::Rig;

/// A package from before: one action, and a blueprint that did it.
const BEFORE: &str = r#"
extension: reach
title: Reach
description: Not a real product.
program: reach-which-is-not-installed
actions:
  knock:
    description: Knock at the door.
    args: ["knock"]
blueprints:
  open: |
    blueprint: reach/open
    steps:
      ask: { do: reach.knock }
prompts:
  ask.md: |
    Knock.
"#;

/// The same package once it says no blueprint.
fn after() -> String {
    BEFORE.split("blueprints:").next().unwrap().to_string()
}

async fn refused(rig: &Rig, source: &str) -> String {
    let (status, error) = rig.post("/api/packages", json!({ "source": source })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
    error["error"]["message"].as_str().unwrap().to_string()
}

/// What each saying that a package's blueprints are passed over said.
async fn retired(rig: &Rig) -> Vec<serde_json::Value> {
    let query = journal::EventQuery { topics: "package.retired".into(), limit: 100, ..Default::default() };
    let said = rig.order().read_every(&rig.node().app.journal, query).await.unwrap();
    said.iter().map(|event| event.data.clone()).collect()
}

#[tokio::test]
async fn a_package_from_before_that_still_says_blueprints_is_installed_and_says_once_that_they_are_passed_over()
 {
    let mut rig = Rig::new().await;
    let added = rig.send("/api/packages", json!({ "source": BEFORE })).await;
    assert_eq!(
        (&added["agent"], &added["blueprints"], &added["retired"]),
        (&json!(false), &json!([]), &json!(["reach/open", "reach/prompts/ask.md"]))
    );
    assert_eq!(added["actions"][0]["name"], "reach.knock", "what it brings besides is installed as before");
    // Nothing of what it says of them is run, or found by its name.
    let (status, _) = rig.post("/api/apply", json!({ "blueprint": "reach/open", "wait": true })).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let once = json!({ "package": "reach", "retired": ["reach/open", "reach/prompts/ask.md"] });
    assert_eq!(retired(&rig).await, std::slice::from_ref(&once));

    // Said once: not again as the daemon starts with it, nor as the same is installed again.
    rig.restart().await;
    rig.send("/api/packages", json!({ "source": BEFORE })).await;
    assert_eq!(retired(&rig).await, std::slice::from_ref(&once));

    // One that says none says nothing, and is forgotten: what says them
    // again is said again.
    rig.send("/api/packages", json!({ "source": after() })).await;
    assert_eq!(retired(&rig).await, std::slice::from_ref(&once));
    rig.send("/api/packages", json!({ "source": BEFORE })).await;
    assert_eq!(retired(&rig).await, [once.clone(), once]);

    let (status, _) = rig.call(Method::DELETE, "/api/packages/reach", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn a_package_that_brings_nothing_or_is_called_what_is_kept_for_the_factory_is_not_installed() {
    let rig = Rig::new().await;
    // A package brings an agent, actions, blueprints, or several; never nothing.
    let said = refused(&rig, "extension: reach\ntitle: Reach\n").await;
    assert!(said.contains("brings nothing: it needs `agent`"), "{said}");
    // And none may bring what it brings under the names of what ships.
    let standard = after().replace("extension: reach", "extension: std");
    assert!(refused(&rig, &standard).await.contains("not `builtin`, `std` or `external`"));
    // Nor be called what an agent no program here runs is said to run on.
    let outside = after().replace("extension: reach", "extension: external");
    assert!(refused(&rig, &outside).await.contains("not `builtin`, `std` or `external`"));
    assert!(rig.read("/api/packages").await["packages"].as_array().unwrap().is_empty());
}

/// A package that brings one blueprint, which reads a words file of the
/// package's and ends saying it.
const GREETS: &str = "extension: reach\ntitle: Reach\ndescription: Not a real product.\nblueprints:\n  greet: blueprints/greet.js\n";

const GREET: &str = r#"
var meta = { name: "reach/greet", version: "1", words: ["hello.md"], ends: ["said"] };
function next(view) { return { end: "said", said: { words: view.words["hello.md"] } }; }
"#;

fn greets(words: Option<&str>) -> serde_json::Value {
    let mut files = json!({ "blueprints/greet.js": GREET });
    if let Some(words) = words {
        files["blueprints/prompts/hello.md"] = json!(words);
    }
    json!({ "source": GREETS, "files": files })
}

#[tokio::test]
async fn a_packages_blueprint_reads_the_words_files_beside_it_held_to_its_version() {
    let mut rig = Rig::new().await;
    let (status, refused) = rig.post("/api/packages", greets(None)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let said = refused["error"]["message"].as_str().unwrap_or_default();
    assert!(said.contains("reads the words file `hello.md`, which the package has not"), "{refused}");

    rig.send("/api/packages", greets(Some("Hello, shop."))).await;
    let greet = json!({ "blueprint": "reach/greet", "key": "greet", "wait": true });
    let applied = rig.send("/api/apply", greet.clone()).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    assert!(applied.to_string().contains("Hello, shop."), "{applied}");

    // Installed, the words are kept beside its manifest and with its version.
    rig.restart().await;
    let applied = rig.send("/api/apply", greet).await;
    assert!(applied.to_string().contains("Hello, shop."), "{applied}");

    let (status, refused) = rig.post("/api/packages", greets(Some("Goodbye."))).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    let said = refused["error"]["message"].as_str().unwrap_or_default();
    assert!(said.contains("was brought at version 1 with another text, or other words"), "{refused}");
}

#[tokio::test]
async fn switching_off_survives_restart_and_blocks_new_applications_without_removing_the_blueprint() {
    let mut rig = Rig::new().await;
    rig.send("/api/packages", greets(Some("Hello again."))).await;
    let setting = "/api/packages/reach/settings";
    rig.send(setting, json!({"setting":"enabled","value":"off"})).await;
    rig.restart().await;
    let row = rig.read("/api/packages?whole=true&name=reach").await;
    assert_eq!(row["enabled"], false, "{row}");
    assert_eq!(row["blueprints"], json!(["reach/greet"]));
    let apply = json!({"blueprint":"reach/greet","wait":true});
    let (status, refused) = rig.post("/api/apply", apply.clone()).await;
    assert!(status.is_client_error() && refused.to_string().contains("is off"), "{status} {refused}");
    let (status, refused) = rig.post("/api/apply", json!({"blueprint":"reach/greet@1","wait":true})).await;
    assert!(status.is_client_error() && refused.to_string().contains("is off"), "{status} {refused}");
    rig.send(setting, json!({"setting":"enabled","value":"on"})).await;
    let ran = rig.send("/api/apply", apply).await;
    assert!(ran.to_string().contains("Hello again."), "{ran}");
}
