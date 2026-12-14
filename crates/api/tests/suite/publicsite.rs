//! What is published is what whoever reads it may read (card 911): a site
//! (`design.publish`, the files handed to the command line) and a library
//! written out as pages (`library.export`, `std/site`) are read as nobody in
//! particular (`Principal::public`), never as whoever publishes them. A
//! private table, a page of a private library and a file of a folder kept
//! private are left out though the publisher may read every one, and the
//! answer says each in `left_out`.

use std::path::Path;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// What only whoever holds what they are kept under may read: none of it may be in anything published.
const SECRETS: [&str; 4] = ["SECRET-MARGIN-42", "SECRET-DIARY-7", "SECRET-PICTURE-9", "SECRET-HIDDEN-3"];

/// A shop's tables: posts anyone may read, notes kept to `private:notes`, and a diary (a library) kept to
/// `private:journal`, whose folder is kept with it.
const TABLES: &str = r#"
blueprint: public-site
permissions: [projects, records]
steps:
  posts:
    do: collection.ensure
    with: { name: posts, fields: { title: { type: text, required: true }, body: { type: text } } }
  notes:
    do: collection.ensure
    with: { name: notes, reads: "private:notes", fields: { title: { type: text, required: true }, body: { type: text } } }
  days:
    do: collection.ensure
    with:
      name: days
      store: documents
      at: diary
      reads: private:journal
      fields: { title: { type: text, required: true }, body: { type: text }, path: { type: text } }
"#;

fn write(dir: &Path, path: &str, text: &str) {
    let file = dir.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

async fn put(rig: &Rig, path: &str, content: &str) {
    let body = json!({ "path": path, "content": content });
    let (status, said) = rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{path}: {said}");
}

/// A shop whose site draws a post and a note on its home page, with a picture of the diary's folder, and a page of
/// the diary and the diary as a wiki; its owner, who publishes it, may read every one of them.
async fn shop() -> Rig {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let library = rig
        .send("/api/apply", json!({ "blueprint": "std/design-library", "project": "shop", "wait": true }))
        .await;
    assert_eq!(library["finished"]["status"], "ok", "{library}");
    let made = rig.send("/api/apply", json!({ "source": TABLES, "project": "shop", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
    write(&dir, "diary/monday.md", "# Monday\n\nSECRET-DIARY-7, said to nobody.\n");
    write(&dir, "diary/face.png", "SECRET-PICTURE-9");
    rig.send(
        "/api/collections/shop/posts/records",
        json!({ "fields": { "title": "Open hours", "body": "Nine to five." } }),
    )
    .await;
    rig.send(
        "/api/collections/shop/notes/records",
        json!({ "fields": { "title": "Supplier", "body": "SECRET-MARGIN-42 on every crate." } }),
    )
    .await;
    let home = json!({ "name": "home", "device": "desktop", "root": {
        "id": "page", "kind": "frame", "children": [
            { "id": "title", "kind": "text", "props": { "tag": "h1", "text": "Shop" } },
            { "id": "post", "kind": "text", "repeat": { "table": "posts" }, "props": { "tag": "p", "text": "{{title}}: {{body}}" } },
            { "id": "note", "kind": "text", "repeat": { "table": "notes" }, "props": { "tag": "p", "text": "{{body}}" } },
            { "id": "face", "kind": "image", "props": { "src": "diary/face.png", "alt": "A face" } }
        ]
    } });
    put(&rig, "design/screens/home.json", &home.to_string()).await;
    let site = json!({
        "title": "Shop",
        "pages": [
            { "route": "/", "screen": "home", "title": "Shop" },
            { "route": "/monday", "page": "shop-days:monday", "template": "article-page" },
            { "route": "/diary", "wiki": "shop-days", "template": "article-page" }
        ]
    });
    put(&rig, "design/site.json", &site.to_string()).await;
    rig
}

/// Whether what was left out names `which` as a `what`.
fn names(left_out: &Value, what: &str, which: &str) -> bool {
    left_out.as_array().into_iter().flatten().any(|one| one["what"] == what && one["which"] == which)
}

#[tokio::test]
async fn a_site_is_published_as_whoever_reads_it_and_what_only_its_publisher_may_read_is_left_out_and_said() {
    let rig = shop().await;
    let published = rig.send("/api/projects/shop/design/publish", json!({})).await;
    let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
    let files: Vec<&str> = published["files"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    let home = std::fs::read_to_string(dir.join("site/index.html")).unwrap();
    assert!(home.contains("Open hours: Nine to five."), "what anyone may read is drawn: {home}");
    for file in &files {
        let bytes = std::fs::read(dir.join(file)).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        for secret in SECRETS {
            assert!(!text.contains(secret), "{secret} is in {file}:\n{text}");
        }
    }
    let left_out = &published["left_out"];
    assert!(names(left_out, "table", "notes"), "the private table said: {published}");
    assert!(names(left_out, "page", "shop-days:monday"), "the private library's page said: {published}");
    assert!(
        names(left_out, "file", "diary/face.png"),
        "the picture of the folder kept private said: {published}"
    );
    assert!(
        !published["notes"].to_string().contains("has no such file"),
        "a picture left out is not said to be missing: {published}"
    );
    assert!(
        left_out.as_array().unwrap().iter().all(|one| one["why"].as_str().is_some_and(|why| !why.is_empty()))
    );
}

#[tokio::test]
async fn the_files_handed_to_the_command_line_hold_nothing_only_their_publisher_may_read() {
    let rig = shop().await;
    let sent = rig.send("/api/projects/shop/design/publish", json!({ "send": true })).await;
    let whole = sent["files"].to_string();
    for secret in SECRETS {
        assert!(!whole.contains(secret), "{secret} handed over: {whole}");
    }
    // A picture's bytes are handed over in base64: none of them is the private one's.
    let picture = base64_of("SECRET-PICTURE-9");
    assert!(!whole.contains(&picture), "the private picture handed over: {whole}");
    assert!(whole.contains("Open hours"), "{whole}");
    assert!(names(&sent["left_out"], "table", "notes"), "{sent}");
    assert!(names(&sent["left_out"], "file", "diary/face.png"), "{sent}");
}

fn base64_of(text: &str) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(text)
}

/// Asks for a library to be written out, as a behaviour of one step does, and gives what came of the run.
async fn export(rig: &Rig, with: Value) -> Value {
    let source = format!(
        "blueprint: write-out\npermissions: [projects, records]\nsteps:\n  out:\n    do: library.export\n    with: {with}\noutputs:\n  out: ${{ steps.out.out }}\n"
    );
    let asked = json!({ "source": source, "project": "shop", "wait": true, "force": true });
    let (status, applied) = rig.call(Method::POST, "/api/apply", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    applied["finished"].clone()
}

#[tokio::test]
async fn a_library_kept_private_is_not_written_out_as_pages_whoever_asks() {
    let rig = shop().await;
    let finished = export(&rig, json!({ "collection": "days", "to": "out", "publish": "all" })).await;
    assert_eq!(finished["status"], "failed", "{finished}");
    let why = finished["error"].as_str().unwrap_or_default();
    assert!(why.contains("kept private"), "{why}");
    let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
    assert!(!dir.join("out").exists(), "nothing written");
}

#[tokio::test]
async fn a_librarys_document_in_a_folder_kept_private_is_left_out_of_its_pages_and_said() {
    let rig = shop().await;
    let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
    let _ = std::fs::remove_dir_all(dir.join("docs"));
    write(
        &dir,
        "docs/hours.md",
        "---\npublic: true\n---\n\n# Hours\n\nNine to five. See [the plan](kept/plan.md).\n",
    );
    write(&dir, "docs/kept/plan.md", "---\npublic: true\n---\n\n# Plan\n\nSECRET-HIDDEN-3\n");
    let asked = json!({ "blueprint": "std/docs", "project": "shop", "wait": true });
    assert_eq!(rig.send("/api/apply", asked).await["finished"]["status"], "ok");
    // A table whose folder is in the library's, kept to whoever holds `private:plans`.
    let kept = "blueprint: kept-plans\npermissions: [projects, records]\nsteps:\n  plans:\n    do: collection.ensure\n    with: { name: plans, store: documents, at: docs/kept, reads: \"private:plans\", fields: { title: { type: text, required: true }, body: { type: text }, path: { type: text } } }\n";
    let made = rig.send("/api/apply", json!({ "source": kept, "project": "shop", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    let finished = export(&rig, json!({ "collection": "docs", "to": "pages" })).await;
    assert_eq!(finished["status"], "ok", "{finished}");
    let out = &finished["outputs"]["out"];
    let left: Vec<&Value> = out["left_out"].as_array().unwrap().iter().collect();
    assert!(
        left.iter().any(|one| one["page"] == "kept/plan.md" && one["why"].as_str().unwrap().contains("kept private")),
        "{out}"
    );
    assert!(!dir.join("pages/kept/plan.html").exists(), "the kept page is not written");
    let hours = std::fs::read_to_string(dir.join("pages/hours.html")).unwrap();
    assert!(hours.contains("Nine to five."), "{hours}");
    assert!(!hours.contains("kept/plan.html"), "no link to it: {hours}");
    for entry in walk(&dir.join("pages")) {
        let text = String::from_utf8_lossy(&std::fs::read(&entry).unwrap()).to_string();
        assert!(!text.contains("SECRET-HIDDEN-3"), "{}: {text}", entry.display());
    }
}

/// Every file under `dir`.
fn walk(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(at) = pending.pop() {
        for entry in std::fs::read_dir(&at).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() { pending.push(path) } else { found.push(path) }
        }
    }
    found
}
