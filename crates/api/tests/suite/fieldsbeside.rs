//! A library that keeps its documents' own fields beside its files
//! (`std/docs` with `fields_kept=beside`): tags and the rest are kept in
//! the factory's own data and nothing is written into a file for them,
//! while a file's own block of settings and its public mark are still the
//! file's. And a document that begins with a comment is called by the
//! heading after it.

use std::path::{Path, PathBuf};

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

const GUIDE: &str = "<!-- public -->\n\n# What is the shop\n\nIt sells things.\n";
const PLAIN: &str = "# Opening hours\n\nNine to five,  most days.\n";

fn write(dir: &Path, path: &str, text: &str) {
    let file = dir.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

fn on_disk(dir: &Path, path: &str) -> String {
    std::fs::read_to_string(dir.join(path)).unwrap()
}

/// A project `shop` whose `docs` folder holds what the test puts in it,
/// made a library with its fields kept where `kept` says.
async fn shop(rig: &Rig, kept: &str) -> PathBuf {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
    let _ = std::fs::remove_dir_all(dir.join("docs"));
    write(&dir, "docs/about.md", GUIDE);
    write(&dir, "docs/hours.md", PLAIN);
    write(&dir, "docs/kept.md", "---\ntags: [old]\nlayout: wide\n---\n\n# Kept in the file\n");
    applied(rig, kept).await;
    dir
}

async fn applied(rig: &Rig, kept: &str) {
    let asked = json!({
        "blueprint": "std/docs", "project": "shop", "wait": true, "params": { "fields_kept": kept },
    });
    let applied = rig.send("/api/apply", asked).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
}

async fn set(rig: &Rig, id: &str, fields: Value) -> Value {
    let (status, answer) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{id}"),
            Some(&rig.token),
            Some(json!({ "fields": fields })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    answer
}

async fn data(rig: &Rig, id: &str) -> Value {
    rig.read(&format!("/api/records/{id}")).await["data"].clone()
}

/// Waits until `said` has been written into the history of `record`.
async fn kept(rig: &Rig, record: &str, said: &str) {
    rig.event("collection.history", |event| event.data["record"] == record && event.data["said"] == said)
        .await;
}

#[tokio::test]
async fn a_library_keeping_fields_beside_its_files_writes_none_into_them_and_keeps_them_across_a_reading_and_a_restart()
 {
    let mut rig = Rig::new().await;
    let dir = shop(&rig, "beside").await;
    let declared = rig.read("/api/collections?project=shop").await;
    let docs = declared["collections"].as_array().unwrap().iter().find(|one| one["name"] == "docs").unwrap();
    assert_eq!(docs["fields_kept"], "beside", "{docs}");

    let now = set(&rig, "shop-docs:hours", json!({ "tags": ["visiting", "times"] })).await;
    assert_eq!(now["data"]["tags"], json!(["visiting", "times"]));
    assert_eq!(on_disk(&dir, "docs/hours.md"), PLAIN, "nothing is written into the file for a tag");
    kept(&rig, "shop-docs:hours", "Ada added the tags visiting and times").await;
    assert_eq!(data(&rig, "shop-docs:hours").await["tags"], json!(["visiting", "times"]));

    // The file changed by another program is still the document with its tags.
    write(&dir, "docs/hours.md", "# Opening hours\n\nTen to six.\n");
    let listed = rig.read("/api/collections/shop/docs/records").await;
    let hours =
        listed["records"].as_array().unwrap().iter().find(|one| one["id"] == "shop-docs:hours").unwrap();
    assert_eq!(
        (hours["data"]["body"].as_str(), &hours["data"]["tags"]),
        (Some("Ten to six."), &json!(["visiting", "times"]))
    );

    rig.restart().await;
    assert_eq!(data(&rig, "shop-docs:hours").await["tags"], json!(["visiting", "times"]));
    set(&rig, "shop-docs:hours", json!({ "tags": [] })).await;
    assert_eq!(data(&rig, "shop-docs:hours").await["tags"], Value::Null);
    assert_eq!(on_disk(&dir, "docs/hours.md"), "# Opening hours\n\nTen to six.\n");
    kept(&rig, "shop-docs:hours", "Ada took away the tags visiting and times").await;
    let history = rig.read("/api/records/shop-docs:hours/history").await;
    let said: Vec<&str> =
        history["history"].as_array().unwrap().iter().map(|line| line["said"].as_str().unwrap()).collect();
    assert_eq!(said, ["Ada added the tags visiting and times", "Ada took away the tags visiting and times"]);

    // A moved file is another document: what was kept stays with the id it had.
    std::fs::rename(dir.join("docs/hours.md"), dir.join("docs/times.md")).unwrap();
    set(&rig, "shop-docs:times", json!({ "tags": ["moved"] })).await;
    std::fs::rename(dir.join("docs/times.md"), dir.join("docs/hours.md")).unwrap();
    assert_eq!(data(&rig, "shop-docs:hours").await["tags"], Value::Null);
}

#[tokio::test]
async fn a_files_own_block_is_still_read_and_written_where_the_library_keeps_fields_beside_it() {
    let rig = Rig::new().await;
    let dir = shop(&rig, "beside").await;
    assert_eq!(data(&rig, "shop-docs:kept").await["tags"], json!(["old"]));
    set(&rig, "shop-docs:kept", json!({ "tags": ["new"] })).await;
    assert_eq!(
        on_disk(&dir, "docs/kept.md"),
        "---\ntags: [\"new\"]\nlayout: wide\n---\n\n# Kept in the file\n",
        "the block says it, so it is written there"
    );
    assert_eq!(data(&rig, "shop-docs:kept").await["tags"], json!(["new"]));
}

#[tokio::test]
async fn a_library_switched_to_keeping_fields_beside_its_files_rewrites_none_of_them() {
    let rig = Rig::new().await;
    let dir = shop(&rig, "file").await;
    set(&rig, "shop-docs:hours", json!({ "tags": ["in-the-file"] })).await;
    let blocked = on_disk(&dir, "docs/hours.md");
    assert!(blocked.starts_with("---\ntags: [\"in-the-file\"]\n---\n"), "{blocked}");
    applied(&rig, "beside").await;
    assert_eq!(on_disk(&dir, "docs/hours.md"), blocked);
    assert_eq!(on_disk(&dir, "docs/about.md"), GUIDE);
    assert_eq!(data(&rig, "shop-docs:hours").await["tags"], json!(["in-the-file"]));
    // A new document's tags are kept beside it from then on.
    let made = json!({ "fields": { "title": "Prices", "tags": ["money"] } });
    let made = rig.send("/api/collections/shop/docs/records", made).await;
    assert_eq!(made["id"], "shop-docs:prices", "{made}");
    assert_eq!(on_disk(&dir, "docs/prices.md"), "# Prices\n");
    assert_eq!(data(&rig, "shop-docs:prices").await["tags"], json!(["money"]));
}

#[tokio::test]
async fn a_document_that_begins_with_a_comment_is_called_by_the_heading_after_it_and_the_mark_says_it_is_public()
 {
    let rig = Rig::new().await;
    let dir = shop(&rig, "beside").await;
    let about = data(&rig, "shop-docs:about").await;
    assert_eq!((about["title"].as_str(), &about["public"]), (Some("What is the shop"), &json!(true)));
    assert_eq!(about["body"], "It sells things.");

    // Turned off and on, the mark is taken away and put back, and nothing else of the file changes.
    set(&rig, "shop-docs:about", json!({ "public": false })).await;
    assert_eq!(on_disk(&dir, "docs/about.md"), "# What is the shop\n\nIt sells things.\n");
    rig.event("collection.history", |event| {
        let said = event.data["said"].as_str().unwrap_or_default();
        event.data["record"] == "shop-docs:about" && said.starts_with("Ada ") && said.contains("public")
    })
    .await;
    set(&rig, "shop-docs:about", json!({ "public": true })).await;
    assert_eq!(on_disk(&dir, "docs/about.md"), GUIDE);
    set(&rig, "shop-docs:hours", json!({ "public": true, "tags": ["times"] })).await;
    assert_eq!(on_disk(&dir, "docs/hours.md"), format!("<!-- public -->\n\n{PLAIN}"));
    assert_eq!(data(&rig, "shop-docs:hours").await["public"], json!(true));
}

#[tokio::test]
async fn a_library_keeping_fields_in_its_files_marks_a_file_with_no_block_public_by_its_first_line() {
    let rig = Rig::new().await;
    let dir = shop(&rig, "file").await;
    set(&rig, "shop-docs:hours", json!({ "public": true })).await;
    assert_eq!(on_disk(&dir, "docs/hours.md"), format!("<!-- public -->\n\n{PLAIN}"));
    // One with a block says it there, as it always did.
    set(&rig, "shop-docs:kept", json!({ "public": true })).await;
    assert!(on_disk(&dir, "docs/kept.md").starts_with("---\ntags: [old]\nlayout: wide\npublic: true\n---\n"));
}

#[tokio::test]
async fn whoever_may_not_change_records_is_refused_a_field_beside_a_file_and_nothing_is_kept() {
    let rig = Rig::new().await;
    let dir = shop(&rig, "beside").await;
    let made = rig
        .send("/api/credentials", json!({ "name": "reader", "scopes": ["projects:read", "records:read"] }))
        .await;
    let token = made["token"].as_str().unwrap();
    let change = json!({ "fields": { "tags": ["mine"], "public": false } });
    let (status, answer) =
        rig.call(Method::PATCH, "/api/records/shop-docs:about", Some(token), Some(change)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");
    assert_eq!(data(&rig, "shop-docs:about").await["tags"], Value::Null);
    assert_eq!(on_disk(&dir, "docs/about.md"), GUIDE);
}
