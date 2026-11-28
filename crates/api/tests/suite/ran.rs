//! The behaviours a project runs, as one list: each by its name, with the
//! version its newest instance runs, what it is written in and where it is
//! from, what it says of itself (its settings among it), its instances in
//! the project and its latest runs. A text's instance is no behaviour's.

use reqwest::StatusCode;
use serde_json::{Value, json};

use crate::Rig;

const GREETER: &str = r#"
var meta = {
  name: "greeter",
  takes: [{ name: "greeting", kind: "text", default: "hello", sentence: "what it says" }],
  ends: ["said"],
};
function next(view) { return { end: "said" }; }
"#;

fn named<'a>(listed: &'a Value, name: &str) -> Option<&'a Value> {
    listed["behaviours"].as_array().unwrap().iter().find(|one| one["name"] == name)
}

#[tokio::test]
async fn a_project_lists_the_behaviours_it_runs_with_what_each_is_written_in_its_settings_and_its_runs() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop" })).await;
    let none = rig.read("/api/projects/shop/behaviours").await;
    assert_eq!(none["behaviours"], json!([]), "a project that runs nothing lists nothing: {none}");
    rig.send("/api/behaviours", json!({ "source": GREETER, "file": "greeter.js" })).await;
    let applied = rig
        .send(
            "/api/apply",
            json!({ "blueprint": "greeter", "project": "shop", "params": { "greeting": "hi" }, "wait": true }),
        )
        .await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let listed = rig.read("/api/projects/shop/behaviours").await;
    let greeter = named(&listed, "greeter").unwrap_or_else(|| panic!("{listed}"));
    assert_eq!(
        (&greeter["written"], &greeter["from"]),
        (&json!("javascript"), &json!("factory")),
        "{greeter}"
    );
    assert_eq!(greeter["meta"]["takes"][0]["name"], "greeting", "{greeter}");
    assert!(greeter["meta"].get("cases").is_none(), "{greeter}");
    assert_eq!(greeter["instances"][0]["params"]["greeting"], "hi", "{greeter}");
    assert_eq!(greeter["instances"][0]["id"], applied["instance"], "{greeter}");
    assert_eq!(greeter["runs"][0]["status"], "ok", "{greeter}");
    assert!(greeter["version"].as_str().is_some_and(|version| !version.is_empty()), "{greeter}");
}

#[tokio::test]
async fn a_text_applied_to_a_project_is_no_behaviour_of_its_but_is_counted_while_it_runs_and_a_project_not_there_is_refused()
 {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop" })).await;
    let source = "blueprint: noted\nsteps:\n  note: { do: emit, with: { topic: shop.noted } }\n";
    rig.send("/api/apply", json!({ "source": source, "project": "shop", "wait": true })).await;
    let listed = rig.read("/api/projects/shop/behaviours").await;
    assert!(named(&listed, "noted").is_none(), "{listed}");
    let watching = "blueprint: watching\non:\n  heard:\n    event: shop.heard\n    steps:\n      note: { do: emit, with: { topic: shop.noted } }\n";
    rig.send("/api/apply", json!({ "source": watching, "project": "shop", "wait": true })).await;
    let listed = rig.read("/api/projects/shop/behaviours").await;
    assert_eq!(listed["texts"], 1, "the text that stays, listening, is counted as running: {listed}");
    let (status, refused) = rig.get("/api/projects/depot/behaviours").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
}
