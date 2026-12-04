//! A row a pipeline or a blueprint keeping a table writes is the factory's
//! own doing, credited to it for what wrote it (`typed::through`): stamped
//! as made and last edited by `system:<what>`, and its history said as the
//! factory's bot with that after it, never as whoever applied the pipeline
//! or the blueprint. Whoever set the pipeline up is said where that
//! happened, in the pipeline's own row. A row a blueprint writes into a
//! table people write goes on being whoever's authority it was written
//! with, and a row a person writes is theirs. A table a pipeline fills,
//! and one made from the side panel, keeps what is said on its rows, and
//! one made before is given that as the next program starts.

use serde_json::{Value, json};

use crate::Rig;
use crate::filled::{BUILDS, key, said, set, shop};

/// A record as the daemon hands it, stamps and all.
async fn record(rig: &Rig, id: &str) -> Value {
    rig.read(&format!("/api/records/{id}")).await
}

/// The history of a record once it has a line whose words hold `holding`,
/// which the keeper of histories writes a moment after what it is of.
async fn history(rig: &Rig, id: &str, holding: &str) -> Vec<Value> {
    rig.event("collection.history", |event| {
        event.data["record"] == id && event.data["said"].as_str().is_some_and(|said| said.contains(holding))
    })
    .await;
    rig.read(&format!("/api/records/{id}/history")).await["history"].as_array().unwrap().clone()
}

/// The owner as an event names them.
async fn owner(rig: &Rig) -> String {
    rig.read("/api/me").await["actor"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn a_row_a_pipeline_fills_is_the_factorys_for_the_pipeline_and_not_whoever_set_the_pipeline_up() {
    let rig = shop().await;
    set(&rig, BUILDS).await;
    let token = key(&rig, "build.ran").await;
    let first = said(&rig, &token, "build.ran", "build.sh", json!({ "name": "cli", "secs": 201 })).await;
    let id = first["outputs"]["diff"]["added"][0]["id"].as_str().unwrap().to_string();
    let made = record(&rig, &id).await;
    assert_eq!(
        (&made["created_by"], &made["edited_by"]),
        (&json!("system:Builds"), &json!("system:Builds")),
        "{made}"
    );
    let lines = history(&rig, &id, "").await;
    let added = lines.iter().find(|line| line["topic"] == "record.created").expect("a line of its making");
    assert_eq!(added["who"], "Shop conductor (Builds)", "{added}");
    assert!(added["said"].as_str().unwrap().starts_with("Shop conductor (Builds) "), "{added}");

    // Changed by the next round, it was last edited by the factory for the pipeline too.
    said(&rig, &token, "build.ran", "build.sh", json!({ "name": "cli", "secs": 60 })).await;
    let changed = record(&rig, &id).await;
    assert_eq!(changed["edited_by"], "system:Builds", "{changed}");
    assert!(changed["edited"].as_i64() >= made["edited"].as_i64(), "{changed}");
    let lines = history(&rig, &id, "1 min").await;
    let last = lines.last().unwrap();
    assert!(last["said"].as_str().unwrap().starts_with("Shop conductor (Builds) "), "{last}");

    // Who set it up is said of the pipeline, where they did.
    let me = owner(&rig).await;
    let pipelines = rig.read("/api/collections/shop/fills/records").await;
    let pipeline = &pipelines["records"][0];
    assert_eq!(pipeline["created_by"], me.as_str(), "{pipeline}");
}

/// A blueprint that keeps a table people do not write and writes a row
/// of one they do, each from one step.
const KEEPER: &str = "blueprint: keeper
steps:
  runs:
    do: collection.ensure
    with:
      name: runs
      by_hand: false
      fields:
        title: { type: text, required: true }
  notes:
    do: collection.ensure
    with:
      name: notes
      fields:
        title: { type: text, required: true }
  run:
    do: record.add
    with: { collection: runs, fields: { title: first } }
  note:
    do: record.add
    with: { collection: notes, fields: { title: kept } }
  named:
    do: record.add
    with: { collection: notes, credit: Nightly, fields: { title: named } }
";

#[tokio::test]
async fn a_blueprint_that_keeps_a_table_is_credited_by_its_name_and_a_row_of_a_table_people_write_is_not() {
    let rig = shop().await;
    let applied = rig.send("/api/apply", json!({ "source": KEEPER, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let me = owner(&rig).await;
    let run = record(&rig, "shop-runs-1").await;
    assert_eq!(
        (&run["created_by"], &run["edited_by"]),
        (&json!("system:keeper"), &json!("system:keeper")),
        "{run}"
    );
    let note = record(&rig, "shop-notes-1").await;
    assert_eq!(note["created_by"], me.as_str(), "a table people write goes on as it was: {note}");
    // A step that says what it writes for is credited so in any table.
    let named = record(&rig, "shop-notes-2").await;
    assert_eq!(named["created_by"], "system:Nightly", "{named}");

    // A row a person writes is theirs.
    let written =
        rig.send("/api/collections/shop/notes/records", json!({ "fields": { "title": "mine" } })).await;
    assert_eq!(written["created_by"], me.as_str(), "{written}");
}

/// Says something on `id`, and the answer.
async fn comment(rig: &Rig, id: &str, words: &str) -> (reqwest::StatusCode, Value) {
    let at = format!("/api/records/{id}/comments");
    rig.call(reqwest::Method::POST, &at, Some(&rig.token), Some(json!({ "body": words }))).await
}

#[tokio::test]
async fn a_row_of_a_pipelines_table_is_talked_about_at_once_and_one_made_before_after_the_next_start() {
    let mut rig = shop().await;
    set(&rig, BUILDS).await;
    let token = key(&rig, "build.ran").await;
    let first = said(&rig, &token, "build.ran", "build.sh", json!({ "name": "cli", "secs": 201 })).await;
    let id = first["outputs"]["diff"]["added"][0]["id"].as_str().unwrap().to_string();
    let (status, answer) = comment(&rig, &id, "Slower than yesterday.").await;
    assert_eq!(status, reqwest::StatusCode::OK, "a table made now keeps what is said on it: {answer}");
    let lines = history(&rig, &id, "Slower than yesterday.").await;
    assert!(lines.iter().any(|line| line["said"] == "Ada said: Slower than yesterday."), "{lines:?}");

    // A table a pipeline made before kept only what the pipeline wrote, and refused what was said on a row.
    let file = rig.kept_in("shop");
    rig.stop().await;
    let db = rusqlite::Connection::open(&file).unwrap();
    let before = json!([
        { "topic": "record.created", "says": "{actor} added it" },
        { "topic": "record.updated", "says": "{actor} {changes}" },
        { "topic": "record.removed", "says": "{actor} removed it" },
    ]);
    let write = "UPDATE collections SET history = ?1 WHERE project = 'shop' AND name = 'builds'";
    assert_eq!(db.execute(write, [before.to_string()]).unwrap(), 1);
    drop(db);
    let mark = rig.mark();
    rig.start().await;
    // Given what people do on a row as the new program starts, once, and nothing else of it changed.
    let grown =
        rig.event("collection.grown", move |event| event.seq > mark && event.data["name"] == "builds").await;
    let given = ["record.attached", "record.attached.restored", "record.commented", "record.detached"];
    assert_eq!(
        (&grown.data["worded"], &grown.data["fields"]),
        (&json!(given), &json!([])),
        "{:?}",
        grown.data
    );
    let row = record(&rig, &id).await;
    assert_eq!((&row["data"]["name"], &row["created_by"]), (&json!("cli"), &json!("system:Builds")), "{row}");
    let (status, answer) = comment(&rig, &id, "Faster today.").await;
    assert_eq!(status, reqwest::StatusCode::OK, "{answer}");
    history(&rig, &id, "Faster today.").await;
}

/// What a table of `shop` keeps of each row's history, by the event each rule is of, in the order its row keeps them.
async fn kept_rules(rig: &Rig, name: &str) -> Vec<String> {
    let tables = rig.read("/api/collections?project=shop").await;
    let table =
        tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == name).unwrap().clone();
    table["history"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| rule["topic"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn a_table_made_from_the_side_panel_is_talked_about_at_once_and_one_made_before_after_the_next_start() {
    let mut rig = shop().await;
    let params = json!({ "name": "reading", "layout": "table" });
    let made = json!({ "blueprint": "std/table", "project": "shop", "key": "table-reading", "params": params, "wait": true });
    assert_eq!(rig.send("/api/apply", made).await["finished"]["status"], "ok");
    // It keeps what a pipeline's table keeps, word for word.
    let mut kept = kept_rules(&rig, "reading").await;
    kept.sort();
    let mut wanted: Vec<String> =
        settings::fills::HISTORY.iter().map(|(topic, _)| topic.to_string()).collect();
    wanted.sort();
    assert_eq!(kept, wanted);
    let row =
        rig.send("/api/collections/shop/reading/records", json!({ "fields": { "title": "Dune" } })).await;
    let id = row["id"].as_str().unwrap().to_string();
    let (status, answer) = comment(&rig, &id, "Read it again.").await;
    assert_eq!(status, reqwest::StatusCode::OK, "a table made now keeps what is said on it: {answer}");
    let lines = history(&rig, &id, "Read it again.").await;
    assert!(lines.iter().any(|line| line["said"] == "Ada said: Read it again."), "{lines:?}");

    // One made before kept no history, and refused what was said on a row.
    let file = rig.kept_in("shop");
    rig.stop().await;
    let db = rusqlite::Connection::open(&file).unwrap();
    let write = "UPDATE collections SET history = '[]' WHERE project = 'shop' AND name = 'reading'";
    assert_eq!(db.execute(write, []).unwrap(), 1);
    drop(db);
    let mark = rig.mark();
    rig.start().await;
    let grown =
        rig.event("collection.grown", move |event| event.seq > mark && event.data["name"] == "reading").await;
    assert_eq!(
        (&grown.data["worded"], &grown.data["fields"]),
        (&json!(wanted), &json!([])),
        "{:?}",
        grown.data
    );
    let row = record(&rig, &id).await;
    assert_eq!(row["data"]["title"], "Dune", "{row}");
    let (status, answer) = comment(&rig, &id, "And once more.").await;
    assert_eq!(status, reqwest::StatusCode::OK, "{answer}");
    history(&rig, &id, "And once more.").await;
}
