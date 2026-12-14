//! The blueprints of the design-storage experiment (`examples/design-storage/`)
//! do what its README says: a change staged beside the library lands a file a
//! step, each kept in the design's history through the run, with its intent
//! marked done last; a library said as files is checked as the program checks
//! a write; and a redraw that cannot ask what depends on a token fails saying so.

use reqwest::Method;
use serde_json::{Value, json};

use crate::Rig;

const LAND: &str = include_str!("../../../../examples/design-storage/design-storage-land.js");
const CHECK: &str = include_str!("../../../../examples/design-storage/design-storage-check.js");
const REDRAW: &str = include_str!("../../../../examples/design-storage/design-storage-redraw.js");

async fn shop_with_the_library() -> Rig {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let given = rig
        .send("/api/apply", json!({ "blueprint": "std/design-library", "project": "shop", "wait": true }))
        .await;
    assert_eq!(given["finished"]["status"], "ok", "{given}");
    for (file, source) in [
        ("design-storage-land.js", LAND),
        ("design-storage-check.js", CHECK),
        ("design-storage-redraw.js", REDRAW),
    ] {
        rig.send("/api/blueprints", json!({ "source": source, "file": file })).await;
    }
    rig
}

async fn put(rig: &Rig, path: &str, content: &str) {
    let body = json!({ "path": path, "content": content });
    let (status, said) = rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(body)).await;
    assert!(status.is_success(), "{path}: {said}");
}

async fn read(rig: &Rig, path: &str) -> String {
    rig.read(&format!("/api/projects/shop/file?path={path}")).await["content"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

async fn apply(rig: &Rig, blueprint: &str, key: &str, params: Value) -> Value {
    let asked =
        json!({ "blueprint": blueprint, "project": "shop", "key": key, "wait": true, "params": params });
    rig.send("/api/apply", asked).await
}

#[tokio::test]
async fn a_staged_change_lands_a_file_a_step_each_kept_in_the_history_through_the_run_and_its_intent_is_marked_done()
 {
    let rig = shop_with_the_library().await;
    let card = read(&rig, "design/components/card.json").await;
    let changed = card.replacen("\"title\": \"Card\"", "\"title\": \"Card, restyled\"", 1);
    assert_ne!(card, changed);
    put(&rig, ".pending/r1/design/components/card.json", &changed).await;
    put(&rig, ".pending/r1/layouts/C1/notes.json", "{\"say\": \"kept\"}\n").await;
    put(&rig, ".pending/r1.intent.json", "{\"done\": false}\n").await;

    let landed = apply(&rig, "design-storage-land", "land-r1", json!({
        "project": "shop",
        "via": "land",
        "intent": ".pending/r1.intent.json",
        "files": [{ "path": "design/components/card.json", "from": ".pending/r1/design/components/card.json" }],
    }))
    .await;
    assert_eq!(landed["finished"]["status"], "ok", "{landed}");
    assert_eq!(landed["finished"]["outputs"], json!({ "files": 1, "via": "land" }), "{landed}");
    assert_eq!(read(&rig, "design/components/card.json").await, changed);
    assert!(read(&rig, ".pending/r1.intent.json").await.contains("\"done\": true"));
    // The change is the design's own, kept as the run's: whoever applied it, through its instance.
    let history = rig.read("/api/projects/shop/design/history").await;
    let through: Vec<&Value> = history["changes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["through"] == landed["instance"] && one["path"] == "design/components/card.json")
        .collect();
    assert_eq!(through.len(), 1, "{history}");

    // Anywhere else a file is written as a step, nothing checked.
    let written = apply(
        &rig,
        "design-storage-land",
        "write-r1",
        json!({
            "project": "shop",
            "files": [{ "path": "layouts/C1/notes.json", "from": ".pending/r1/layouts/C1/notes.json" }],
        }),
    )
    .await;
    assert_eq!(written["finished"]["status"], "ok", "{written}");
    assert_eq!(read(&rig, "layouts/C1/notes.json").await, "{\"say\": \"kept\"}\n");
}

#[tokio::test]
async fn a_library_said_as_files_is_checked_as_a_write_is_and_a_wrong_one_is_named() {
    let rig = shop_with_the_library().await;
    let card = read(&rig, "design/components/card.json").await;
    let fine = apply(
        &rig,
        "design-storage-check",
        "check-fine",
        json!({
            "project": "shop",
            "files": [{ "path": "design/components/card.json", "text": card }],
        }),
    )
    .await;
    assert_eq!(fine["finished"]["outputs"]["ok"], true, "{fine}");

    let wrong = card.replacen("{color.text}", "{color.nowhere}", 1);
    let refused = apply(
        &rig,
        "design-storage-check",
        "check-wrong",
        json!({
            "project": "shop",
            "files": [{ "path": "design/components/card.json", "text": wrong }],
        }),
    )
    .await;
    assert_eq!(refused["finished"]["outputs"]["ok"], false, "{refused}");
    assert_eq!(refused["finished"]["outputs"]["path"], "design/components/card.json", "{refused}");
    assert!(
        refused["finished"]["outputs"]["why"].as_str().unwrap_or_default().contains("color.nowhere"),
        "{refused}"
    );
}

#[tokio::test]
async fn a_redraw_that_cannot_ask_what_depends_on_the_token_fails_saying_so() {
    let rig = shop_with_the_library().await;
    let redrawn = apply(
        &rig,
        "design-storage-redraw",
        "redraw",
        json!({
            "entrant": "B",
            "layout": ".",
            "token": "color.accent",
            "bench": "tools/design-storage",
            "node": "no-such-program-here",
        }),
    )
    .await;
    assert_eq!(redrawn["finished"]["status"], "failed", "{redrawn}");
    let why = redrawn["finished"]["error"].as_str().unwrap_or_default();
    assert!(why.contains("what depends on the token could not be asked"), "{redrawn}");
}
