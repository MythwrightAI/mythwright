//! The behaviours a project runs, as one list: each by its name, with the
//! version its newest instance runs, what it is written in and where it is
//! from, what it says of itself (its settings among it), its instances in
//! the project and its latest runs. A text's instance is no behaviour's.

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
    listed["blueprints"].as_array().unwrap().iter().find(|one| one["name"] == name)
}

#[tokio::test]
async fn a_project_lists_the_behaviours_it_runs_with_what_each_is_written_in_its_settings_and_its_runs() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    // A project runs its conductor from when it is made (card 859), which may have begun by now or not:
    // whatever else it lists, nothing of its own is there before anything is applied.
    let none = rig.read("/api/projects/shop/blueprints").await;
    let names: Vec<&str> =
        none["blueprints"].as_array().unwrap().iter().filter_map(|one| one["name"].as_str()).collect();
    assert!(
        names.iter().all(|name| *name == "std/conductor"),
        "a project that runs nothing of its own lists nothing else: {none}"
    );
    rig.send("/api/blueprints", json!({ "source": GREETER, "file": "greeter.js" })).await;
    let applied = rig
        .send(
            "/api/apply",
            json!({ "blueprint": "greeter", "project": "shop", "params": { "greeting": "hi" }, "wait": true }),
        )
        .await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let listed = rig.read("/api/projects/shop/blueprints").await;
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
