//! Blueprints that ship no more (`behaviours::retired`): `std/features`,
//! `std/feature`, `std/feature-round`, `std/timed` and `std/timed-cards`.
//! An instance of one that a program from before left running ends
//! cleanly as the daemon starts, saying why, and nothing fails; nothing
//! begins one again, nor loads a blueprint of its own in its place.
//!
//! What a program from before left is made here as it would have left it:
//! a blueprint of the factory's own stands in for each, applied as any
//! is, and then its rows are written to name the one that ships no more,
//! with the daemon stopped, as that program wrote them.

use serde_json::{Value, json};

use crate::Rig;

/// Stands, hearing what is never said; given no `id`, it first declares a
/// project's `features` as `std/features` declared it, owning it.
const BEFORE: &str = r#"var meta = {
  name: "before",
  version: "1",
  takes_more: true,
  takes: [
    { name: "project", kind: "text", sentence: "The project it works in." },
    { name: "id", kind: "text", default: "", sentence: "The feature it looks after; none for the table's own." },
  ],
  hears: [{ name: "never", on: "test.never" }],
  does: ["collection.ensure"],
  ends: ["on"],
};

function next(view) {
  var done = {};
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  if (view.heard && view.heard.topic) return { end: "on" };
  if (!view.about.id) {
    var table = { key: "table", do: "collection.ensure", must: true, with: {
      name: "features",
      project: view.about.project,
      fields: {
        title: { type: "text", required: true },
        body: { type: "text" },
        status: { type: "choice", of: ["backlog", "planned", "building", "done"], required: true },
        plan: { type: "text", quiet: true },
        gathers: { type: "records", of: "board" },
      },
    } };
    if (!done.table || done.table.status !== "ended") return { do: [table] };
  }
  return { end: "on" };
}
"#;

/// Begins what stands in for one in the shop, under `key`, once its first
/// run is over: its id.
pub(crate) async fn before(rig: &Rig, key: &str, id: &str) -> String {
    let (status, _) = rig.get("/api/blueprints/before").await;
    if status != reqwest::StatusCode::OK {
        rig.send("/api/blueprints", json!({ "source": BEFORE, "file": "before.js" })).await;
    }
    let params = json!({ "project": "shop", "id": id });
    let asked =
        json!({ "blueprint": "before", "project": "shop", "key": key, "params": params, "wait": true });
    let applied = rig.send("/api/apply", asked).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    applied["instance"].as_str().unwrap_or_else(|| panic!("{applied}")).to_string()
}

/// Stops the rig and writes each of `named` (an instance, and the name and
/// version it is to have run) as the program from before left it, then
/// starts it again.
pub(crate) async fn as_before(rig: &mut Rig, named: &[(&str, &str)]) {
    let data = rig.config.data_dir.clone();
    rig.stop().await;
    written_before(&data, named);
    rig.start().await;
}

/// The same written into the data folder `data` of a rig that is stopped.
pub(crate) fn written_before(data: &std::path::Path, named: &[(&str, &str)]) {
    let mut files = vec![data.join("journal.db")];
    for entry in std::fs::read_dir(data.join("journals")).into_iter().flatten().flatten() {
        if entry.path().extension().is_some_and(|ext| ext == "db") {
            files.push(entry.path());
        }
    }
    let mut written = 0;
    for file in files {
        let db = rusqlite::Connection::open(&file).unwrap();
        for (id, behaviour) in named {
            let write =
                "UPDATE instances SET behaviour = ?2, source = 'behaviour:' || ?2, text = NULL WHERE id = ?1";
            written += db.execute(write, [*id, *behaviour]).unwrap_or(0);
        }
    }
    assert_eq!(written, named.len(), "each instance is written once, where it is kept");
}

/// What the shop's instances are, live or not, that ran `name`.
async fn ran(rig: &Rig, name: &str) -> Vec<Value> {
    let all = rig.read("/api/processes?project=shop&live=false").await;
    let at = format!("{name}@");
    all["instances"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["blueprint"].as_str().is_some_and(|named| named.starts_with(&at)))
        .cloned()
        .collect()
}

#[tokio::test]
async fn an_instance_of_a_retired_blueprint_left_running_ends_as_the_daemon_starts_saying_why_and_none_begins_again()
 {
    let mut rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let timed = before(&rig, "timed", "kept").await;
    let cards = before(&rig, "timed-cards", "cards").await;
    let round = before(&rig, "feature-round", "round").await;
    as_before(
        &mut rig,
        &[(&timed, "std/timed@3"), (&cards, "std/timed-cards@1"), (&round, "std/feature-round@5")],
    )
    .await;
    // Each is over, stopped with why, and nothing failed or is owed.
    for (id, name) in [(&timed, "std/timed"), (&cards, "std/timed-cards"), (&round, "std/feature-round")] {
        let read = rig.read(&format!("/api/processes/{id}")).await;
        let instance = &read["instance"];
        assert_eq!(instance["status"], "stopped", "{name}: {read}");
        let why = instance["error"].as_str().unwrap_or_default();
        assert!(why.contains(&format!("`{name}` was retired")), "{name}: {why}");
    }
    let all = rig.read("/api/processes?live=false").await;
    let failed: Vec<&Value> =
        all["instances"].as_array().unwrap().iter().filter(|one| one["status"] == "failed").collect();
    assert!(failed.is_empty(), "{failed:?}");
    // Nothing begins one again, by its name or by a version of its own.
    for name in ["std/timed", "std/timed-cards", "std/features", "std/feature", "std/feature-round"] {
        let asked =
            json!({ "blueprint": name, "project": "shop", "params": { "project": "shop" }, "wait": true });
        let (status, refused) =
            rig.call(reqwest::Method::POST, "/api/apply", Some(&rig.token), Some(asked)).await;
        assert!(status.is_client_error(), "{name}: {refused}");
        let said = refused["error"]["message"].as_str().unwrap_or_default();
        assert!(said.contains(&format!("`{name}` was retired")), "{name}: {said}");
    }
    // And started again, there is still nothing of them running.
    rig.restart().await;
    assert!(ran(&rig, "std/timed").await.iter().all(|one| one["status"] == "stopped"));
    let live = rig.read("/api/processes?project=shop&live=true").await;
    assert!(!live.to_string().contains("std/timed"), "{live}");
}
