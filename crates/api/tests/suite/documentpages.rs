//! One page for every page (card 735): a library's document is written
//! together as a page of a wiki is, its revisions are its file's git
//! history, it has a status, followers and visuals kept beside its file as
//! the rest of what it has of a page, and it is moved in the tree under
//! another page of its library, which moves its file and carries what was
//! said on it, what it has of a page, and the links to it.

use std::path::{Path, PathBuf};

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::lanes::git;

fn write(dir: &Path, path: &str, text: &str) {
    let file = dir.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

fn read(dir: &Path, path: &str) -> String {
    std::fs::read_to_string(dir.join(path)).unwrap_or_else(|err| panic!("{path}: {err}"))
}

/// A project `shop` whose `docs` library holds an overview linking to the guide, a guide in a folder of its own with a
/// picture beside it, and a how-to; `linked` is linked from the overview too.
async fn shop(rig: &Rig, linked: &str) -> PathBuf {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
    let _ = std::fs::remove_dir_all(dir.join("docs"));
    write(
        &dir,
        "docs/overview.md",
        &format!("# Overview\n\nRead [installing it](guides/install.md) and [the rule]({linked}).\n"),
    );
    write(
        &dir,
        "docs/guides/install.md",
        "# Installing it\n\nRun it, as [the overview](../overview.md) says.\n\n![The shed](install/shed.png)\n",
    );
    write(&dir, "docs/guides/install/shed.png", "not really a picture");
    write(&dir, "docs/howto.md", "# How to\n\nThe ways.\n");
    let asked = json!({ "blueprint": "std/docs", "project": "shop", "wait": true });
    assert_eq!(rig.send("/api/apply", asked).await["finished"]["status"], "ok");
    dir
}

/// What is asked, as the owner asks it: its status and what was said.
async fn asked(rig: &Rig, method: Method, path: &str, body: Value) -> (StatusCode, String) {
    let (status, said) = rig.call(method, path, Some(&rig.token), Some(body)).await;
    (status, said["error"]["message"].as_str().map_or_else(|| said.to_string(), str::to_string))
}

/// Commits what the project holds now, as Ada, saying `message`.
fn commit(dir: &Path, message: &str) {
    if !dir.join(".git").exists() {
        git(dir, &["init", "--quiet", "."]);
    }
    git(dir, &["add", "--all"]);
    git(
        dir,
        &["-c", "user.name=Ada", "-c", "user.email=ada@example.invalid", "commit", "--quiet", "-m", message],
    );
}

#[tokio::test]
async fn a_documents_revisions_are_its_files_git_history_and_it_is_written_together_as_a_page_is() {
    let rig = Rig::new().await;
    let dir = shop(&rig, "https://example.invalid").await;
    let doc = "shop-docs:guides:install";
    let none = rig.read(&format!("/api/pages/{doc}/revisions")).await;
    assert_eq!(
        none["revisions"].as_array().map(Vec::len),
        Some(1),
        "what it says now, and no commit: {none}"
    );
    assert_eq!(none["revisions"][0]["commit"], Value::Null);
    commit(&dir, "Write the guides");
    let saved = asked(
        &rig,
        Method::PATCH,
        &format!("/api/pages/{doc}"),
        json!({ "fields": { "body": "Run it twice." }, "base": { "body": "Run it, as [the overview](../overview.md) says.\n\n![The shed](install/shed.png)" } }),
    )
    .await;
    assert_eq!(saved.0, StatusCode::OK, "{}", saved.1);
    let revisions = rig.read(&format!("/api/pages/{doc}/revisions")).await["revisions"].clone();
    let said: Vec<(Value, Value, Value)> = revisions
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (one["who"].clone(), one["subject"].clone(), one["body"].clone()))
        .collect();
    assert_eq!(
        said,
        [
            (
                json!("Ada"),
                json!("Write the guides"),
                json!("Run it, as [the overview](../overview.md) says.\n\n![The shed](install/shed.png)")
            ),
            (Value::Null, Value::Null, json!("Run it twice.")),
        ],
        "each commit of its file, then what it says now: {revisions}"
    );
    assert_eq!(revisions[0]["title"], "Installing it");
    assert!(revisions[0]["commit"].as_str().is_some_and(|id| id.len() == 40), "{revisions}");
    commit(&dir, "Run it twice");
    let now = rig.read(&format!("/api/pages/{doc}/revisions")).await["revisions"].clone();
    assert_eq!(
        now.as_array().map(Vec::len),
        Some(2),
        "committed, what it says now is the last commit: {now}"
    );
    assert_eq!(now[1]["subject"], "Run it twice");

    // Written by several at once, as a page of a wiki is: its room holds what its file says.
    let joined =
        rig.send(&format!("/api/pages/{doc}/live"), json!({ "field": "body", "client": "page-1" })).await;
    assert_eq!(joined["base"], "Run it twice.", "{joined}");
    assert_eq!(joined["page"], doc);
    // A library's own page is no page to write in: its documents are.
    let (status, said) = asked(
        &rig,
        Method::POST,
        "/api/pages/shop-docs/live",
        json!({ "field": "body", "client": "page-1" }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said.contains("is a project's library"), "{said}");
    assert_eq!(rig.read("/api/pages/shop-docs/revisions").await["revisions"], json!([]));
}

#[tokio::test]
async fn a_document_saved_as_it_is_typed_keeps_the_space_after_its_last_word_and_its_sittings_saves_are_its_own()
 {
    let rig = Rig::new().await;
    let dir = shop(&rig, "https://example.invalid").await;
    let doc = "shop-docs:howto";
    let save = |body: &'static str, base: &'static str| {
        let rig = &rig;
        async move {
            let (status, answer) = rig
                .call(
                    Method::PATCH,
                    &format!("/api/pages/{doc}"),
                    Some(&rig.token),
                    Some(json!({ "fields": { "body": body }, "base": { "body": base }, "sitting": "s-one" })),
                )
                .await;
            assert_eq!(status, StatusCode::OK, "{answer}");
            answer
        }
    };
    // Saved a moment after a word and the space after it were typed at its end: read back as it was saved.
    save("The ways. Open late ", "The ways.").await;
    assert_eq!(read(&dir, "docs/howto.md"), "# How to\n\nThe ways. Open late \n");
    let page = rig.read(&format!("/api/pages/{doc}")).await;
    assert_eq!(page["page"]["data"]["body"], "The ways. Open late ", "{page}");
    // Typed on while that save was on its way, from the same base: the sitting's own, nothing to choose.
    let answer = save("The ways. Open late on Fridays.", "The ways.").await;
    assert!(answer.get("conflicts").is_none(), "{answer}");
    assert_eq!(read(&dir, "docs/howto.md"), "# How to\n\nThe ways. Open late on Fridays.\n");
    // Blank lines round its words are no part of them; the spaces of its first and last lines are.
    assert_eq!(pages::document::body_of("\n\n  Indented.\nLast \n  \n\n"), "  Indented.\nLast ");
    assert_eq!(pages::document::body_of(" \n \n"), "");
}

#[tokio::test]
async fn a_document_has_a_status_followers_and_visuals_kept_beside_its_file_as_a_page_has_them() {
    let rig = Rig::new().await;
    let dir = shop(&rig, "https://example.invalid").await;
    let doc = "shop-docs:howto";
    let file = read(&dir, "docs/howto.md");
    // Its discussion is off: nothing of one is taken.
    let (status, said) =
        asked(&rig, Method::POST, &format!("/api/pages/{doc}/follow"), json!({ "follows": true })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said.contains("has no discussion"), "{said}");
    let on = asked(
        &rig,
        Method::PATCH,
        &format!("/api/records/{doc}"),
        json!({ "fields": { "discussion": true } }),
    )
    .await;
    assert_eq!(on.0, StatusCode::OK, "{}", on.1);
    let followed = rig.send(&format!("/api/pages/{doc}/follow"), json!({ "follows": true })).await;
    assert_eq!(followed["data"]["followers"].as_array().map(Vec::len), Some(1), "{followed}");
    assert_eq!(followed["data"]["kind"], "document");
    let status =
        asked(&rig, Method::PATCH, &format!("/api/records/{doc}"), json!({ "fields": { "status": "open" } }))
            .await;
    assert_eq!(status.0, StatusCode::OK, "{}", status.1);
    let (refused, said) = asked(
        &rig,
        Method::PATCH,
        &format!("/api/records/{doc}"),
        json!({ "fields": { "status": "pondering" } }),
    )
    .await;
    assert_eq!(refused, StatusCode::BAD_REQUEST, "{said}");
    assert!(said.contains("one of open, answered, closed, standing"), "{said}");
    // What its keeper alone writes is refused at the door any field is written at.
    let (refused, said) =
        asked(&rig, Method::PATCH, &format!("/api/records/{doc}"), json!({ "fields": { "followers": [] } }))
            .await;
    assert_eq!(refused, StatusCode::BAD_REQUEST, "{said}");
    assert!(said.contains("`followers` of a `document` is written by"), "{said}");
    let opened = rig.event("topic.opened", |event| event.data["record"] == doc).await;
    assert_eq!(
        (&opened.data["project"], &opened.data["library"]),
        (&json!("shop"), &json!("docs")),
        "{:?}",
        opened.data
    );
    let reply = rig.send(&format!("/api/pages/{doc}/replies"), json!({ "body": "This is how." })).await;
    let answered = rig.send(&format!("/api/pages/{doc}/answer"), json!({ "reply": reply["seq"] })).await;
    assert_eq!(answered["data"]["status"], "answered", "{answered}");
    // How it stands is said as a page's is, by whatever door changed it: of its project, to whoever reads its library.
    let said = rig.event("topic.answered", |event| event.data["record"] == doc).await;
    assert_eq!(said.data["answer"], json!(reply["seq"].to_string()), "{:?}", said.data);
    let mark = rig.mark();
    let closed = asked(
        &rig,
        Method::PATCH,
        &format!("/api/records/{doc}"),
        json!({ "fields": { "status": "closed" } }),
    )
    .await;
    assert_eq!(closed.0, StatusCode::OK, "{}", closed.1);
    let said = rig.event("topic.closed", |event| event.seq > mark && event.data["record"] == doc).await;
    assert_eq!(said.data["title"], "How to");
    rig.send(&format!("/api/pages/{doc}/answer"), json!({ "reply": reply["seq"] })).await;
    let listed = rig.read("/api/pages?discussion=on&status=answered").await;
    let ids: Vec<&str> =
        listed["pages"].as_array().unwrap().iter().filter_map(|one| one["id"].as_str()).collect();
    assert_eq!(ids, [doc], "{listed}");
    // A visual of it is asked of its project's tutor, which it has none of: said not made, and why, on it.
    let mark = rig.mark();
    rig.send(&format!("/api/pages/{doc}/visuals"), json!({ "passage": "The ways." })).await;
    rig.event("topic.visual", |event| {
        event.seq > mark && event.data["record"] == doc && event.data["status"] == "failed"
    })
    .await;
    let now = rig.read(&format!("/api/pages/{doc}")).await;
    let visual = now["page"]["data"]["visuals"][0].clone();
    assert_eq!(visual["status"], "failed", "{now}");
    assert!(visual["why"].as_str().unwrap_or_default().contains("no tutor"), "{visual}");
    assert_eq!(visual["file"], "visuals/how-to-1.html");
    let short = rig.read("/api/pages?discussion=on&status=answered&words=off").await;
    let data = &short["pages"][0]["data"];
    assert_eq!(data["kind"], "document");
    assert_eq!(data["visuals"], json!([{"id": visual["id"], "kind":"passage", "status":"failed"}]));
    assert_eq!(read(&dir, "docs/howto.md"), file, "nothing of it was written into its file");
}

#[tokio::test]
async fn a_document_moved_under_another_page_of_its_library_moves_its_file_and_carries_what_was_its_old_ids()
{
    let rig = Rig::new().await;
    let made = rig.send("/api/pages", json!({ "title": "The rule", "body": "Write it down." })).await;
    let rule = made["id"].as_str().unwrap().to_string();
    let dir = shop(&rig, "topic:shop-docs:guides:install").await;
    let doc = "shop-docs:guides:install";
    rig.send(&format!("/api/pages/{rule}/move"), json!({ "under": null })).await;
    rig.call(
        Method::PATCH,
        &format!("/api/pages/{rule}"),
        Some(&rig.token),
        Some(json!({ "fields": { "body": format!("See [installing](topic:{doc}).") }, "base": { "body": "Write it down." } })),
    )
    .await;
    let on = asked(
        &rig,
        Method::PATCH,
        &format!("/api/records/{doc}"),
        json!({ "fields": { "discussion": true, "icon": "📘" } }),
    )
    .await;
    assert_eq!(on.0, StatusCode::OK, "{}", on.1);
    rig.send(&format!("/api/pages/{doc}/replies"), json!({ "body": "Does it run twice?" })).await;
    let on_words = json!({ "body": "Which shed?", "anchor": { "quote": "The shed" } });
    rig.send(&format!("/api/records/{doc}/comments"), on_words).await;
    let bytes = std::fs::read(dir.join("docs/guides/install/shed.png")).unwrap();

    let moved = rig.send(&format!("/api/pages/{doc}/move"), json!({ "under": "shop-docs:howto" })).await;
    let to = "shop-docs:howto:install";
    assert_eq!(moved["id"], to, "{moved}");
    assert_eq!(moved["data"]["file"], "docs/howto/install.md");
    assert_eq!(moved["data"]["parent"], "shop-docs:howto");
    assert!(!dir.join("docs/guides/install.md").exists(), "its file went");
    assert_eq!(
        std::fs::read(dir.join("docs/howto/install/shed.png")).unwrap(),
        bytes,
        "its pictures went with it, as they were"
    );
    assert_eq!(
        read(&dir, "docs/howto/install.md"),
        "# Installing it\n\nRun it, as [the overview](../overview.md) says.\n\n![The shed](install/shed.png)\n",
        "what it links to by where it is, from where it is now"
    );
    assert_eq!(
        read(&dir, "docs/overview.md"),
        "# Overview\n\nRead [installing it](howto/install.md) and [the rule](topic:shop-docs:howto:install).\n",
        "a link to it by where it was, and by its id, lead to where it is now"
    );
    let page = rig.read(&format!("/api/pages/{rule}")).await;
    assert_eq!(page["page"]["data"]["body"], "See [installing](topic:shop-docs:howto:install).", "{page}");
    let now = rig.read(&format!("/api/pages/{to}")).await;
    assert_eq!(now["page"]["data"]["icon"], "📘", "what it has of a page went with it: {now}");
    assert_eq!(now["page"]["data"]["discussion"], true);
    let said: Vec<&str> =
        now["replies"].as_array().unwrap().iter().filter_map(|one| one["body"].as_str()).collect();
    assert_eq!(said, ["Does it run twice?", "Which shed?"], "what was said on it went with it: {now}");
    let listed = rig.read("/api/pages").await;
    assert!(!listed["pages"].as_array().unwrap().iter().any(|one| one["id"] == doc), "{listed}");

    // It goes under a page of its own library alone, and never under itself.
    for (under, says) in [
        (json!(null), "goes under a page of that library alone"),
        (json!(rule), "goes under a page of that library alone"),
        (json!("shop-docs:howto:install"), "is where"),
    ] {
        let (status, said) =
            asked(&rig, Method::POST, &format!("/api/pages/{to}/move"), json!({ "under": under })).await;
        if says == "is where" {
            assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
            continue;
        }
        assert_eq!(status, StatusCode::BAD_REQUEST, "{under}: {said}");
        assert!(said.contains(says), "{under}: {said}");
    }
    let (status, said) =
        asked(&rig, Method::POST, "/api/pages/shop-docs:howto/move", json!({ "under": to })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said.contains("cannot go under itself"), "{said}");
    // Moved where it is already, nothing is.
    let stays = rig.send(&format!("/api/pages/{to}/move"), json!({ "under": "shop-docs:howto" })).await;
    assert_eq!(stays["id"], to);
}
