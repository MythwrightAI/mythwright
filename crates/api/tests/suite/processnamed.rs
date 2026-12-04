//! A process is called for what it does (card 901): what its blueprint
//! says its processes are called (`process_name`), filled from what it was
//! applied with as it is read, so that one running is named as its
//! blueprint says now; one whose blueprint says nothing is called by its
//! blueprint and its key. The keepers of a project's pipelines are
//! labelled `keeper`, and are called by what they do.

use reqwest::StatusCode;
use serde_json::{Value, json};

use crate::Rig;
use crate::filled::{BUILDS, set, shop};

const GREETS: &str = r#"
var meta = { name: "greets", takes: [{ name: "who", kind: "text" }], ends: ["done"], process_name: "Greets ${params.who}" };
function next(view) { return { end: "done" }; }
"#;

async fn process(rig: &Rig, key: &str) -> Value {
    let all = rig.read("/api/processes?project=shop&limit=0").await["instances"].as_array().cloned().unwrap();
    all.into_iter().find(|one| one["key"] == key).unwrap_or_else(|| panic!("no process keyed {key}"))
}

#[tokio::test]
async fn a_process_is_called_what_its_blueprint_says_from_its_settings_and_else_by_its_blueprint_and_key() {
    let rig = shop().await;
    let loaded = rig.send("/api/blueprints", json!({ "source": GREETS, "file": "greets.js" })).await;
    assert_eq!(loaded["name"], "greets", "{loaded}");
    let body = json!({ "blueprint": "greets", "project": "shop", "key": "hello", "params": { "who": "Ana" }, "wait": true });
    rig.send("/api/apply", body).await;
    assert_eq!(process(&rig, "hello").await["process_name"], "Greets Ana");
    // Its own page says it too.
    let id = process(&rig, "hello").await["id"].as_str().unwrap().to_string();
    assert_eq!(rig.read(&format!("/api/processes/{id}")).await["instance"]["process_name"], "Greets Ana");

    // One whose blueprint says nothing is called by its blueprint and its key.
    let unsaid = GREETS.replace("greets", "waves").replace(r#", process_name: "Greets ${params.who}""#, "");
    rig.send("/api/blueprints", json!({ "source": unsaid, "file": "waves.js" })).await;
    let body = json!({ "blueprint": "waves", "project": "shop", "key": "bye", "params": { "who": "Ana" }, "wait": true });
    rig.send("/api/apply", body).await;
    assert_eq!(process(&rig, "bye").await["process_name"], "waves (bye)");

    // The blueprint given a name for its processes afterwards: the one there is called so, nothing run again.
    let named =
        unsaid.replace(r#"ends: ["done"]"#, r#"ends: ["done"], process_name: "Waves to ${params.who}""#);
    rig.send("/api/blueprints", json!({ "source": named, "file": "waves.js" })).await;
    assert_eq!(process(&rig, "bye").await["process_name"], "Waves to Ana");

    // A name whose hole cannot be read is refused as the blueprint is loaded, in a sentence.
    let wrong = GREETS.replace("greets", "broken").replace("Greets ${params.who}", "Greets ${params.who");
    let (status, refused) = rig
        .call(
            reqwest::Method::POST,
            "/api/blueprints",
            Some(&rig.token),
            Some(json!({ "source": wrong, "file": "broken.js" })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("process_name"), "{refused}");
}

#[tokio::test]
async fn a_pipeline_that_fills_is_called_by_its_name_and_what_keeps_it_going_is_a_keeper_called_by_its_role()
{
    let rig = shop().await;
    let (status, said) = set(&rig, BUILDS).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let row = said["pipeline"]["id"].as_str().unwrap().to_string();
    let fill = process(&rig, &format!("fill-{row}")).await;
    assert_eq!(fill["process_name"], "Builds");
    assert!(fill["labels"].as_array().unwrap().contains(&json!("pipeline")), "{fill}");
    let all = rig.read("/api/processes?project=shop&label=keeper&limit=0").await["instances"]
        .as_array()
        .cloned()
        .unwrap();
    let keeper = all
        .iter()
        .find(|one| one["blueprint"].as_str().is_some_and(|it| it.starts_with("std/fills@")))
        .expect("its keeper");
    assert_eq!(keeper["process_name"], "Keeps the pipelines that fill");
    assert_eq!(keeper["labels"], json!(["keeper"]));
    // Only a process that is one pipeline's is labelled a pipeline.
    let pipelines = rig.read("/api/processes?project=shop&label=pipeline&limit=0").await["instances"]
        .as_array()
        .cloned()
        .unwrap();
    assert!(
        pipelines.iter().all(|one| !one["blueprint"].as_str().unwrap().starts_with("std/fills@")),
        "{pipelines:?}"
    );
}

#[tokio::test]
async fn the_blueprints_that_ship_say_what_their_processes_are_called_and_the_keepers_are_labelled_so() {
    let rig = Rig::new().await;
    let engine = &rig.node().app.engine;
    for (name, said) in [
        ("std/fill", "${params.pipeline}"),
        ("std/synced", "${params.pipeline}"),
        ("std/connect", "${params.path}"),
        ("std/agent", "${params.name}"),
        ("std/council", "@${params.name}"),
        ("std/table", "${params.title ? params.title : params.name}"),
        ("std/pipeline-at", "At ${params.at}"),
        ("std/fills", "Keeps the pipelines that fill"),
        ("std/pipeline", "Runs the pipelines of its triggers"),
        ("std/conductor", "The conductor of ${params.project ? params.project : 'the factory'}"),
        ("std/board", "The board"),
        ("std/cards", "What the board's cards can do"),
    ] {
        let meta = engine.behaviour_meta(name).unwrap_or_else(|| panic!("{name}"));
        assert_eq!(meta.process_name, said, "{name}");
    }
    for name in ["std/fills", "std/pipeline"] {
        assert_eq!(engine.behaviour_meta(name).unwrap().labels, ["keeper"], "{name}");
    }
    // A conductor is called by its place.
    let conductors =
        rig.read("/api/processes?label=conductor&limit=0").await["instances"].as_array().cloned().unwrap();
    assert!(
        conductors.iter().any(|one| one["process_name"] == "The conductor of the factory"),
        "{conductors:?}"
    );
}
