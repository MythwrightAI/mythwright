//! A table, a library or mockups removed into the Trash whole
//! (`DELETE /api/collections/{project}/{name}`, `trash::tabled`): read
//! nowhere while it is there, nothing else called its name, given back
//! whole where it was, deleted for good with all of it; and refused,
//! saying what to do first, where something keeps it or the asker may not
//! change the project's tables.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// `std/table` applied for Shop under the key `key`.
fn made(name: &str, key: &str) -> Value {
    let params = json!({ "name": name, "layout": "table" });
    json!({ "blueprint": "std/table", "project": "shop", "key": key, "params": params, "wait": true })
}

async fn table(rig: &Rig, name: &str) -> Option<Value> {
    let listed = rig.read("/api/collections?project=shop").await;
    listed["collections"].as_array().into_iter().flatten().find(|one| one["name"] == name).cloned()
}

async fn remove(rig: &Rig, token: &str, name: &str) -> (StatusCode, Value) {
    rig.call(Method::DELETE, &format!("/api/collections/shop/{name}"), Some(token), None).await
}

async fn trash(rig: &Rig) -> Vec<Value> {
    rig.read("/api/trash").await["trash"].as_array().cloned().unwrap_or_default()
}

/// A table of Shop's whose rows keep what is said on them.
const READING: &str = r#"
blueprint: reading
steps:
  reading:
    do: collection.ensure
    with:
      name: reading
      fields: { title: { type: text, required: true } }
      history: { record.commented: "{actor} said: {body}", "record.*": "" }
"#;

/// One that says its rows are written by what keeps it, which it does on each `book.read`.
const READ: &str = r#"
blueprint: read
on:
  heard:
    event: book.read
    steps:
      add: { do: record.add, with: { project: shop, collection: read, fields: { title: "${event.data.title}" } } }
steps:
  read:
    do: collection.ensure
    with: { name: read, by_hand: false, fields: { title: { type: text, required: true } } }
"#;

async fn shop(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["docs"] })).await;
    rig.board("shop").await;
}

#[tokio::test]
async fn a_table_removed_is_read_nowhere_until_it_is_given_back_whole_from_the_trash() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let applied = rig.send("/api/apply", json!({ "source": READING, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let row = rig
        .send("/api/collections/shop/reading/records", json!({ "fields": { "title": "The Waves" } }))
        .await;
    let id = row["id"].as_str().unwrap().to_string();
    rig.send(&format!("/api/records/{id}/comments"), json!({ "body": "Read it twice." })).await;
    // Its line is written by the keeper of histories as it reads the journal: it is there before the table goes.
    rig.event("collection.history", |event| {
        event.data["record"] == id.as_str()
            && event.data["said"].as_str().is_some_and(|said| said.contains("Read it twice."))
    })
    .await;
    let before = table(&rig, "reading").await.expect("the table is there");

    let (status, gone) = remove(&rig, &rig.token, "reading").await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    let kept = gone["trash"].as_str().expect("what it is in the Trash").to_string();
    assert_eq!(gone["kept"], json!(30), "{gone}");
    let said = rig.event("collection.removed", |event| event.data["name"] == "reading").await;
    assert_eq!((&said.data["rows"], &said.data["trash"]), (&json!(1), &json!(kept)), "{:?}", said.data);

    // Read nowhere: not among the project's tables, its rows and each row by its id not there.
    assert!(table(&rig, "reading").await.is_none(), "not listed while it is in the Trash");
    let (status, _) = rig.get("/api/collections/shop/reading/records").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = rig.get(&format!("/api/records/{id}")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let listed = trash(&rig).await;
    let entry = listed.iter().find(|entry| entry["id"] == json!(kept)).expect("listed in the Trash");
    assert_eq!(
        (&entry["kind"], &entry["thing"], &entry["project"]),
        (&json!("table"), &json!("reading"), &json!("shop"))
    );

    // Nothing else is made under its name while it is there, whatever makes it.
    let again = rig.send("/api/apply", made("reading", "table-reading-2")).await;
    assert_eq!(again["finished"]["status"], "failed", "{again}");
    assert!(again.to_string().contains("in the Trash"), "said why: {again}");

    // Given back whole: its columns, its views, its row by its id, and what was said on it.
    rig.send(&format!("/api/trash/{kept}/restore"), json!({})).await;
    rig.event("collection.restored", |event| event.data["name"] == "reading").await;
    let after = table(&rig, "reading").await.expect("given back");
    for part in ["fields", "views", "owner", "created"] {
        assert_eq!(after[part], before[part], "{part}: {after}");
    }
    let back = rig.read(&format!("/api/records/{id}")).await;
    assert_eq!(back["data"]["title"], "The Waves", "{back}");
    let history = rig.read(&format!("/api/records/{id}/history")).await;
    assert!(history.to_string().contains("Read it twice."), "{history}");
    assert!(trash(&rig).await.iter().all(|entry| entry["id"] != json!(kept)), "out of the Trash");
}

#[tokio::test]
async fn a_table_deleted_for_good_takes_its_rows_and_its_name_is_free_again() {
    let rig = Rig::new().await;
    shop(&rig).await;
    rig.send("/api/apply", made("reading", "table-reading")).await;
    for title in ["The Waves", "Orlando"] {
        rig.send("/api/collections/shop/reading/records", json!({ "fields": { "title": title } })).await;
    }
    let (_, gone) = remove(&rig, &rig.token, "reading").await;
    let kept = gone["trash"].as_str().unwrap().to_string();
    crate::kept::elevated(&rig).await;
    let (status, body) =
        rig.call(Method::DELETE, &format!("/api/trash/{kept}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // Made again, under the key it was made by, as the side panel makes one (`force`, its steps run again): a table
    // of its own, its first row numbered first.
    let mut asked = made("reading", "table-reading");
    asked["force"] = json!(true);
    let again = rig.send("/api/apply", asked).await;
    assert_eq!(again["finished"]["status"], "ok", "{again}");
    assert!(table(&rig, "reading").await.is_some(), "made again");
    let listed = rig.read("/api/collections/shop/reading/records").await;
    assert_eq!(listed["records"], json!([]), "none of the rows it had: {listed}");
    let first = rig
        .send("/api/collections/shop/reading/records", json!({ "fields": { "title": "Mrs Dalloway" } }))
        .await;
    assert_eq!(first["id"], "shop-reading-1", "{first}");
    // Counted as the one row it has, and not with those that went for good.
    let (_, gone) = remove(&rig, &rig.token, "reading").await;
    let kept = gone["trash"].clone();
    let said = rig.event("collection.removed", move |event| event.data["trash"] == kept).await;
    assert_eq!(said.data["rows"], json!(1), "{:?}", said.data);
}

#[tokio::test]
async fn a_library_removed_takes_its_documents_out_of_the_project_and_gives_them_back() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let body = json!({ "path": "docs/plan.md", "content": "# Plan\n" });
    let (status, written) =
        rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{written}");
    let file = rig.dir.join("data").join("projects").join("shop").join("docs").join("plan.md");
    assert!(file.exists(), "{}", file.display());

    let (status, gone) = remove(&rig, &rig.token, "docs").await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    assert!(!file.exists(), "its documents are out of the project's folder");
    assert!(table(&rig, "docs").await.is_none());

    let kept = gone["trash"].as_str().unwrap();
    rig.send(&format!("/api/trash/{kept}/restore"), json!({})).await;
    assert!(file.exists(), "given back where they were");
    let documents = rig.read("/api/collections/shop/docs/records").await;
    assert!(documents.to_string().contains("shop-docs:plan"), "{documents}");
}

#[tokio::test]
async fn a_table_something_keeps_is_refused_with_what_to_do_first() {
    let rig = crate::filled::shop().await;
    rig.board("shop").await;
    let refused = |answer: (StatusCode, Value), words: &str| {
        assert_eq!(answer.0, StatusCode::CONFLICT, "{}", answer.1);
        assert!(answer.1.to_string().contains(words), "`{words}` in {}", answer.1);
    };
    refused(remove(&rig, &rig.token, "board").await, "the board of `shop`");

    // Written by a blueprint that says so and is running: named, with what to do; stopped, it goes.
    let applied = rig.send("/api/apply", json!({ "source": READ, "project": "shop", "wait": true })).await;
    let keeper = applied["instance"].as_str().unwrap().to_string();
    refused(
        remove(&rig, &rig.token, "read").await,
        &format!("stop it first (`{} stop {keeper}`)", brand::CLI),
    );
    rig.send(&format!("/api/processes/{keeper}/stop"), json!({})).await;
    let (status, gone) = remove(&rig, &rig.token, "read").await;
    assert_eq!(status, StatusCode::OK, "{gone}");

    // Filled by a pipeline that is on: named, with what to do; paused, it goes.
    let (status, set) = crate::filled::set(&rig, crate::filled::BUILDS).await;
    assert_eq!(status, StatusCode::OK, "{set}");
    let token = crate::filled::key(&rig, "build.ran").await;
    crate::filled::said(&rig, &token, "build.ran", "build.sh", json!({ "name": "cli", "secs": 20 })).await;
    refused(remove(&rig, &rig.token, "builds").await, "filled by the pipeline \\\"Builds\\\"");
    refused(remove(&rig, &rig.token, "fills").await, "settings");
    let off = json!({ "on": false });
    let fill = crate::filledpaused::fill_of(&rig).await;
    let mark = rig.mark();
    let (status, paused) =
        rig.call(Method::PUT, "/api/fills/shop/Builds/on", Some(&rig.token), Some(off)).await;
    assert_eq!(status, StatusCode::OK, "{paused}");
    // Paused is not yet at rest: its one handler reaches its pause a moment later, and holds the table until then.
    crate::filledpaused::at_rest(&rig, mark, &fill).await;
    let (status, gone) = remove(&rig, &rig.token, "builds").await;
    assert_eq!(status, StatusCode::OK, "{gone}");

    // Named by another table's column.
    let tables = "blueprint: supplies
permissions: [projects]
steps:
  suppliers:
    do: collection.ensure
    with: { name: suppliers, fields: { title: { type: text, required: true } } }
  parts:
    do: collection.ensure
    with: { name: parts, fields: { title: { type: text }, supplier: { type: record, of: suppliers } } }
";
    let applied = rig.send("/api/apply", json!({ "source": tables, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    refused(
        remove(&rig, &rig.token, "suppliers").await,
        "`parts`'s column `supplier` names rows of `suppliers`",
    );
    assert!(table(&rig, "suppliers").await.is_some(), "nothing refused is removed");
}

#[tokio::test]
async fn a_table_is_removed_only_by_whoever_may_make_one_and_change_its_rows_and_its_columns() {
    let rig = Rig::new().await;
    shop(&rig).await;
    rig.send("/api/apply", made("reading", "table-reading")).await;
    let made =
        rig.send("/api/credentials", json!({ "name": "rows", "scopes": ["projects", "records"] })).await;
    let rows_only = made["token"].as_str().unwrap().to_string();
    let (status, refused) = remove(&rig, &rows_only, "reading").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(refused.to_string().contains("columns"), "{refused}");
    assert!(table(&rig, "reading").await.is_some(), "nothing removed for them");
    // A table they may not read is not there for them.
    let made = rig
        .send("/api/credentials", json!({ "name": "both", "scopes": ["projects", "records", "columns"] }))
        .await;
    let both = made["token"].as_str().unwrap().to_string();
    let (status, _) = remove(&rig, &both, "nothing-here").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, gone) = remove(&rig, &both, "reading").await;
    assert_eq!(status, StatusCode::OK, "{gone}");
}
