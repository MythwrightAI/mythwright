//! A library's documents as pages (card 734): a project's library is a wiki
//! in the one tree of pages, its folders and documents the pages under it,
//! listed and read as pages, written as pages into the files they are and
//! nowhere else, each with a discussion that is off until it is switched
//! on; and a factory from before comes through with its libraries whole.

use std::path::{Path, PathBuf};

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

fn write(dir: &Path, path: &str, text: &str) {
    let file = dir.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

fn read(dir: &Path, path: &str) -> String {
    std::fs::read_to_string(dir.join(path)).unwrap_or_else(|err| panic!("{path}: {err}"))
}

/// The files of the library, each with what it says, as they are on the disk.
fn files(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut found = Vec::new();
    let mut left = vec![dir.join("docs")];
    while let Some(at) = left.pop() {
        for entry in std::fs::read_dir(&at).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                left.push(path);
            } else {
                let named = path.strip_prefix(dir).unwrap().to_string_lossy().into_owned();
                found.push((named, std::fs::read(&path).unwrap()));
            }
        }
    }
    found.sort();
    found
}

/// A project `shop` whose `docs` library holds an overview linking to a guide and to the page `linked`, a guide in
/// a folder of its own, and a how-to with a page under it in the folder called what it is.
async fn shop(rig: &Rig, linked: &str) -> PathBuf {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
    let _ = std::fs::remove_dir_all(dir.join("docs"));
    write(
        &dir,
        "docs/overview.md",
        &format!("# Overview\n\nRead [installing it](guides/install.md) and [the rule]({linked}).\n"),
    );
    write(&dir, "docs/guides/install.md", "---\ntags: [\"how-to\"]\n---\n\n# Installing it\n\nRun it.\n");
    write(&dir, "docs/howto.md", "# How to\n\nThe ways.\n");
    write(&dir, "docs/howto/first.md", "# The first way\n\nBy hand.\n");
    let asked = json!({ "blueprint": "std/docs", "project": "shop", "wait": true });
    assert_eq!(rig.send("/api/apply", asked).await["finished"]["status"], "ok");
    dir
}

fn page<'a>(listed: &'a Value, id: &str) -> &'a Value {
    listed["pages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["id"] == id)
        .unwrap_or_else(|| panic!("no page `{id}` among {listed}"))
}

/// What is asked, as the owner asks it: its status and what was said.
async fn asked(rig: &Rig, method: Method, path: &str, body: Value) -> (StatusCode, String) {
    let (status, said) = rig.call(method, path, Some(&rig.token), Some(body)).await;
    (status, said["error"]["message"].as_str().map_or_else(|| said.to_string(), str::to_string))
}

async fn rule(rig: &Rig) -> String {
    let made = rig.send("/api/pages", json!({ "title": "The rule", "body": "Write it down." })).await;
    made["id"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn a_librarys_documents_are_listed_and_read_as_pages_of_its_wiki_and_their_files_are_untouched() {
    let rig = Rig::new().await;
    let topic = rule(&rig).await;
    let dir = shop(&rig, &format!("topic:{topic}")).await;
    let before = files(&dir);
    let listed = rig.read("/api/pages").await;
    let wiki = page(&listed, "shop-docs");
    assert_eq!(wiki["data"]["title"], "Shop Docs", "called by its project too: {wiki}");
    assert_eq!(wiki["data"]["kind"], "library");
    assert_eq!(wiki["data"]["project"], "shop");
    assert_eq!(wiki["data"]["parent"], Value::Null, "a library is a wiki");
    let folder = page(&listed, "shop-docs:guides");
    assert_eq!((&folder["data"]["kind"], &folder["data"]["parent"]), (&json!("folder"), &json!("shop-docs")));
    let install = page(&listed, "shop-docs:guides:install");
    assert_eq!(install["data"]["kind"], "document");
    assert_eq!(install["data"]["title"], "Installing it");
    assert_eq!(install["data"]["parent"], "shop-docs:guides");
    assert_eq!(install["data"]["file"], "docs/guides/install.md");
    assert_eq!(install["data"]["discussion"], json!(false), "a document has none until it is switched on");
    assert!(install["data"].get("body").is_none(), "listed with no words: {install}");
    // A document and the folder called what it is are one page, the folder's pages under it.
    assert_eq!(page(&listed, "shop-docs:howto")["data"]["kind"], "document");
    assert_eq!(page(&listed, "shop-docs:howto:first")["data"]["parent"], "shop-docs:howto");
    // The wiki of pages is first, the library after it.
    let ids: Vec<&str> =
        listed["pages"].as_array().unwrap().iter().map(|one| one["id"].as_str().unwrap()).collect();
    assert_eq!(ids.first(), Some(&topic.as_str()), "{ids:?}");

    let read = rig.read("/api/pages/shop-docs:guides:install").await;
    assert_eq!(read["page"]["data"]["body"], "Run it.", "{read}");
    assert_eq!(read["page"]["data"]["tags"], json!(["how-to"]));
    let path: Vec<&str> =
        read["path"].as_array().unwrap().iter().map(|one| one["title"].as_str().unwrap()).collect();
    assert_eq!(path, ["Shop Docs", "guides"]);
    let top = rig.read("/api/pages/shop-docs").await;
    let under: Vec<&str> =
        top["pages"].as_array().unwrap().iter().map(|one| one["id"].as_str().unwrap()).collect();
    assert_eq!(under, ["shop-docs:guides", "shop-docs:howto", "shop-docs:overview"], "{top}");
    let (status, said) = rig.get("/api/pages/shop-docs:nowhere").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{said}");
    assert_eq!(files(&dir), before, "reading the library as pages wrote nothing");
}

#[tokio::test]
async fn a_library_is_called_by_its_project_wherever_it_is_named_so_that_no_two_read_the_same() {
    let rig = Rig::new().await;
    let topic = rule(&rig).await;
    let dir = shop(&rig, &format!("topic:{topic}")).await;
    rig.send("/api/projects", json!({ "name": "Till", "set_up": false })).await;
    write(&rig.node().app.studio.projects.dir_of("till").unwrap(), "docs/welcome.md", "# Welcome\n");
    let asked_for = json!({ "blueprint": "std/docs", "project": "till", "wait": true });
    assert_eq!(rig.send("/api/apply", asked_for).await["finished"]["status"], "ok");
    let called =
        |listed: &Value| ["shop-docs", "till-docs"].map(|id| page(listed, id)["data"]["title"].clone());
    assert_eq!(called(&rig.read("/api/pages").await), ["Shop Docs", "Till Docs"]);
    assert_eq!(rig.read("/api/pages/till-docs").await["page"]["data"]["title"], "Till Docs");
    let linking = rig.read(&format!("/api/pages/{topic}/linked")).await;
    assert_eq!(linking["linked"][0]["wiki"]["title"], "Shop Docs", "{linking}");
    let (_, said) =
        asked(&rig, Method::POST, &format!("/api/pages/{topic}/move"), json!({ "under": "till-docs" })).await;
    assert!(said.contains("is a project's library, `till`'s"), "{said}");

    // The project called something else is what they are called by then: their ids, and their files, stay.
    let (status, said) =
        asked(&rig, Method::PATCH, "/api/projects/shop", json!({ "name": "The stall" })).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    assert_eq!(called(&rig.read("/api/pages").await), ["The stall Docs", "Till Docs"]);
    assert!(read(&dir, "docs/overview.md").starts_with("# Overview"));

    // Whoever may read records and no project is told each by what its pages' ids begin with.
    let made = rig.send("/api/credentials", json!({ "name": "reader", "scopes": ["records:read"] })).await;
    let token = made["token"].as_str().unwrap();
    let (status, listed) = rig.call(Method::GET, "/api/pages", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{listed}");
    assert_eq!(called(&listed), ["shop Docs", "till Docs"]);
}

#[tokio::test]
async fn editing_a_document_as_a_page_writes_its_file_and_what_it_has_of_a_page_is_kept_beside_it() {
    let rig = Rig::new().await;
    let dir = shop(&rig, "https://example.invalid").await;
    let doc = "shop-docs:guides:install";
    let saved = rig
        .call(
            Method::PATCH,
            &format!("/api/pages/{doc}"),
            Some(&rig.token),
            Some(json!({ "fields": { "body": "Run it twice." }, "base": { "body": "Run it." } })),
        )
        .await;
    assert_eq!(saved.0, StatusCode::OK, "{}", saved.1);
    assert_eq!(saved.1["page"]["data"]["body"], "Run it twice.");
    assert_eq!(
        read(&dir, "docs/guides/install.md"),
        "---\ntags: [\"how-to\"]\n---\n\n# Installing it\n\nRun it twice.\n",
        "the file says it, its settings as they were"
    );
    let file = read(&dir, "docs/guides/install.md");
    for fields in [
        json!({ "icon": "📘" }),
        json!({ "summary": "How it is put on a machine." }),
        json!({ "cover": "gradient:dawn", "cover_position": 30 }),
    ] {
        let (status, said) =
            asked(&rig, Method::PATCH, &format!("/api/pages/{doc}"), json!({ "fields": fields })).await;
        assert_eq!(status, StatusCode::OK, "{fields}: {said}");
    }
    assert_eq!(
        read(&dir, "docs/guides/install.md"),
        file,
        "what it has of a page is not written into its file"
    );
    let now = rig.read(&format!("/api/pages/{doc}")).await;
    assert_eq!(now["page"]["data"]["icon"], "📘", "{now}");
    assert_eq!(now["page"]["data"]["summary"], "How it is put on a machine.");
    assert_eq!(now["page"]["data"]["cover"], "gradient:dawn");
    let listed = rig.read("/api/pages").await;
    assert_eq!(page(&listed, doc)["data"]["icon"], "📘", "listed with its icon");
    let mut expected = page(&listed, doc).clone();
    assert_eq!(
        expected["data"].as_object_mut().unwrap().remove("summary"),
        Some(json!("How it is put on a machine."))
    );
    let short = rig.read("/api/pages?words=off").await;
    assert_eq!(page(&short, doc), &expected);
    // What a cover may be is held as a page's is.
    let (status, said) = asked(
        &rig,
        Method::PATCH,
        &format!("/api/pages/{doc}"),
        json!({ "fields": { "cover": "nothing:here" } }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    // Renamed as a page is, at the door any record's field is: its heading is written.
    rig.call(
        Method::PATCH,
        &format!("/api/records/{doc}"),
        Some(&rig.token),
        Some(json!({ "fields": { "title": "Installing the shop" } })),
    )
    .await;
    assert!(read(&dir, "docs/guides/install.md").contains("# Installing the shop\n"));
    // A library's own page and a folder's say nothing of their own.
    let (status, said) =
        asked(&rig, Method::PATCH, "/api/pages/shop-docs:guides", json!({ "fields": { "body": "Words." } }))
            .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said.contains("`guides` is a folder of `shop`'s library `docs`"), "{said}");
}

#[tokio::test]
async fn a_documents_discussion_is_off_until_switched_on_and_what_is_said_on_its_words_is_taken_either_way() {
    let rig = Rig::new().await;
    let dir = shop(&rig, "https://example.invalid").await;
    let doc = "shop-docs:overview";
    let file = read(&dir, "docs/overview.md");
    for path in [format!("/api/pages/{doc}/replies"), format!("/api/records/{doc}/comments")] {
        let (status, said) = asked(&rig, Method::POST, &path, json!({ "body": "Is this current?" })).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{path}: {said}");
        assert!(said.contains("`Overview` has no discussion"), "{path}: {said}");
        assert!(said.contains(&format!("page discussion {doc} on")), "{path}: {said}");
    }
    let on_words = json!({ "body": "Which one?", "anchor": { "quote": "installing it" } });
    rig.send(&format!("/api/records/{doc}/comments"), on_words).await;
    let mark = rig.mark();
    let switched = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{doc}"),
            Some(&rig.token),
            Some(json!({ "fields": { "discussion": true } })),
        )
        .await;
    assert_eq!(switched.0, StatusCode::OK, "{}", switched.1);
    rig.event("record.updated", |event| event.seq > mark && event.data["id"] == doc).await;
    let reply = rig.send(&format!("/api/pages/{doc}/replies"), json!({ "body": "Is this current?" })).await;
    assert!(reply["seq"].as_u64().is_some(), "{reply}");
    let read_now = rig.read(&format!("/api/pages/{doc}")).await;
    assert_eq!(read_now["page"]["data"]["discussion"], json!(true));
    let said: Vec<&str> =
        read_now["replies"].as_array().unwrap().iter().map(|one| one["body"].as_str().unwrap()).collect();
    assert_eq!(said, ["Which one?", "Is this current?"], "{read_now}");
    assert_eq!(rig.read("/api/pages?discussion=on").await["pages"].as_array().map(Vec::len), Some(1));
    assert_eq!(read(&dir, "docs/overview.md"), file, "switching it wrote nothing into its file");
    // Where a document is, is where its file is: under a page of its library, and nowhere else.
    let (status, said) =
        asked(&rig, Method::POST, &format!("/api/pages/{doc}/move"), json!({ "under": null })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said.contains("goes under a page of that library alone"), "{said}");
}

#[tokio::test]
async fn links_between_documents_and_pages_are_kept_and_found_both_ways() {
    let rig = Rig::new().await;
    let topic = rule(&rig).await;
    let dir = shop(&rig, &format!("topic:{topic}")).await;
    rig.send(&format!("/api/pages/{topic}/move"), json!({ "under": null })).await;
    let linking = rig.read(&format!("/api/pages/{topic}/linked")).await;
    let ids: Vec<&str> =
        linking["linked"].as_array().unwrap().iter().map(|one| one["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["shop-docs:overview"], "{linking}");
    assert_eq!(linking["linked"][0]["wiki"]["title"], "Shop Docs");
    let linking = rig.read("/api/pages/shop-docs:guides:install/linked").await;
    assert_eq!(linking["linked"][0]["id"], "shop-docs:overview", "{linking}");
    let read_now = rig.read("/api/pages/shop-docs:overview").await;
    assert_eq!(
        read_now["page"]["data"]["body"],
        json!(format!("Read [installing it](guides/install.md) and [the rule](topic:{topic}).")),
        "its links as they were written"
    );
    assert!(read(&dir, "docs/overview.md").contains(&format!("(topic:{topic})")));
}

#[tokio::test]
async fn a_page_or_a_document_linking_a_librarys_document_by_its_id_is_among_what_links_to_that_document() {
    let rig = Rig::new().await;
    let dir = shop(&rig, "https://example.invalid").await;
    // A file named by hand, whose id holds what a link may not: it is written escaped (card 1352).
    write(&dir, "docs/My notes (draft).md", "# My notes\n\nSoon.\n");
    write(
        &dir,
        "docs/howto.md",
        "# How to\n\nThe ways, after [installing it](topic:shop-docs:guides:install).\n",
    );
    rig.send("/api/projects/shop/scan", json!({})).await;
    let body = "Read [installing it](topic:shop-docs:guides:install), [the notes](topic:shop-docs:My%20notes%20%28draft%29) \
                and [what was asked of the first way](topic:shop-docs:howto:first#3).";
    let page = rig.send("/api/pages", json!({ "title": "Where to start", "body": body })).await;
    let page = page["id"].as_str().unwrap().to_string();
    let linking = |doc: &'static str| {
        let rig = &rig;
        async move {
            let said = rig.read(&format!("/api/pages/{doc}/linked")).await;
            let mut ids: Vec<String> = said["linked"]
                .as_array()
                .unwrap_or_else(|| panic!("{doc}: {said}"))
                .iter()
                .map(|one| one["id"].as_str().unwrap().to_string())
                .collect();
            ids.sort();
            ids
        }
    };
    // The overview links it by where it is (`guides/install.md`), the how-to and the page by its id.
    assert_eq!(
        linking("shop-docs:guides:install").await,
        [page.clone(), "shop-docs:howto".to_string(), "shop-docs:overview".to_string()]
    );
    assert_eq!(linking("shop-docs:My%20notes%20%28draft%29").await, std::slice::from_ref(&page));
    assert_eq!(
        linking("shop-docs:howto:first").await,
        std::slice::from_ref(&page),
        "a link to a reply is a link to its page"
    );
    assert_eq!(linking("shop-docs:howto").await, Vec::<String>::new(), "an id is whole");
}

#[tokio::test]
async fn a_page_made_under_a_librarys_page_is_a_document_named_by_its_title_in_that_folder() {
    let rig = Rig::new().await;
    let dir = shop(&rig, "https://example.invalid").await;
    let made = rig
        .send("/api/pages", json!({ "title": "First steps", "under": "shop-docs:guides", "body": "Begin." }))
        .await;
    assert_eq!(made["id"], "shop-docs:guides:first-steps", "{made}");
    assert_eq!(made["data"]["discussion"], json!(false));
    assert_eq!(read(&dir, "docs/guides/first-steps.md"), "# First steps\n\nBegin.\n");
    let again = rig.send("/api/pages", json!({ "title": "First steps", "under": "shop-docs:guides" })).await;
    assert_eq!(again["id"], "shop-docs:guides:first-steps-2", "the next free name: {again}");
    let under_doc = rig
        .send("/api/pages", json!({ "title": "Second way", "under": "shop-docs:howto", "discussion": true }))
        .await;
    assert_eq!(under_doc["id"], "shop-docs:howto:second-way", "{under_doc}");
    assert_eq!(under_doc["data"]["discussion"], json!(true));
    let top = rig.send("/api/pages", json!({ "title": "Changes", "under": "shop-docs" })).await;
    assert_eq!(top["data"]["file"], "docs/changes.md", "{top}");
    let (status, said) = asked(
        &rig,
        Method::POST,
        "/api/pages",
        json!({ "title": "Which?", "under": "shop-docs", "status": "open" }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said.contains("a document of a library has no status"), "{said}");
}

#[tokio::test]
async fn std_site_writes_out_a_library_whose_documents_were_written_as_pages_as_before() {
    let rig = Rig::new().await;
    let dir = shop(&rig, "https://example.invalid").await;
    write(&dir, "docs/welcome.md", "---\npublic: true\n---\n\n# Welcome\n\nStart here.\n");
    rig.send("/api/projects/shop/scan", json!({})).await;
    let applied =
        rig.send("/api/apply", json!({ "blueprint": "std/site", "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    assert!(read(&dir, "site/welcome.html").contains("Start here."));
    let mark = rig.mark();
    let saved = rig
        .call(
            Method::PATCH,
            "/api/pages/shop-docs:welcome",
            Some(&rig.token),
            Some(json!({ "fields": { "body": "Start here, as a page." } })),
        )
        .await;
    assert_eq!(saved.0, StatusCode::OK, "{}", saved.1);
    rig.event("collection.exported", |event| event.seq > mark && event.data["project"] == "shop").await;
    let written = read(&dir, "site/welcome.html");
    assert!(written.contains("Start here, as a page."), "{written}");
    assert!(read(&dir, "docs/welcome.md").starts_with("---\npublic: true\n---\n"), "still published");
}

/// Every database of the factory's data: where a project's rows are depends on how its journal is set up.
fn databases(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut left = vec![dir.join("data")];
    while let Some(at) = left.pop() {
        for entry in std::fs::read_dir(&at).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                left.push(path);
            } else if path.extension().is_some_and(|ending| ending == "db") {
                found.push(path);
            }
        }
    }
    found
}

#[tokio::test]
async fn a_factory_from_before_with_libraries_comes_through_with_its_documents_as_pages_and_nothing_written()
{
    let mut rig = Rig::new().await;
    let dir = shop(&rig, "https://example.invalid").await;
    let doc = "shop-docs:overview";
    // As a program from before left it: what was said on a few words, and on the document as a whole.
    rig.send(
        &format!("/api/records/{doc}/comments"),
        json!({ "body": "Which one?", "anchor": { "quote": "installing it" } }),
    )
    .await;
    rig.call(
        Method::PATCH,
        &format!("/api/records/{doc}"),
        Some(&rig.token),
        Some(json!({ "fields": { "discussion": true } })),
    )
    .await;
    rig.send(&format!("/api/records/{doc}/comments"), json!({ "body": "All of it is current." })).await;
    rig.stop().await;
    // A program from before kept nothing beside a library's files where it kept its fields in them.
    for database in databases(&rig.dir) {
        let connection = rusqlite::Connection::open(&database).unwrap();
        let _ = connection.execute("DELETE FROM records WHERE project = 'shop' AND collection = 'docs'", []);
    }
    let before = files(&dir);
    rig.start().await;

    let listed = rig.read("/api/pages").await;
    for id in ["shop-docs", "shop-docs:guides", "shop-docs:guides:install", "shop-docs:howto:first", doc] {
        page(&listed, id);
    }
    let read_now = rig.read(&format!("/api/pages/{doc}")).await;
    assert_eq!(read_now["page"]["data"]["discussion"], json!(false), "{read_now}");
    let said: Vec<&Value> = read_now["replies"].as_array().unwrap().iter().collect();
    assert!(
        said.iter().any(|one| one["body"] == "Which one?" && one["on"]["quote"] == "installing it"),
        "{read_now}"
    );
    assert!(
        said.iter().any(|one| one["body"] == "All of it is current." && one["on"].is_null()),
        "what was said on it as a whole is kept: {read_now}"
    );
    assert_eq!(files(&dir), before, "no file was moved or written");
    // Its discussion switched on, it is said in again.
    rig.call(
        Method::PATCH,
        &format!("/api/records/{doc}"),
        Some(&rig.token),
        Some(json!({ "fields": { "discussion": true } })),
    )
    .await;
    let (status, said) =
        asked(&rig, Method::POST, &format!("/api/pages/{doc}/replies"), json!({ "body": "Still." })).await;
    assert_eq!(status, StatusCode::OK, "{said}");
}

/// A blueprint that makes a page as it is told: `with` handed to `page.make` whole, and what it gave, or why it was
/// refused, said as it ends.
const MAKER: &str = r#"
var meta = {
  name: "maker",
  takes: [{ name: "with", kind: "any", sentence: "What it makes the page with." }],
  does: ["page.make"],
  ends: ["made", "refused"],
};
function next(view) {
  var decided = [{ key: "make", do: "page.make", with: view.about["with"] }];
  var one = (view.done || [])[0];
  if (!one || one.status === "in hand") return { do: decided };
  if (one.status === "failed") return { end: "refused", said: { why: one.why } };
  return { end: "made", said: one.output };
}
"#;

#[tokio::test]
async fn a_blueprint_makes_a_page_under_another_or_a_document_under_a_librarys_page_as_a_person_does() {
    let rig = Rig::new().await;
    let dir = shop(&rig, "https://example.invalid").await;
    let wiki = rig
        .send("/api/pages", json!({ "title": "Caching", "body": "Keep it near.", "project": "shop" }))
        .await;
    let wiki = wiki["id"].as_str().unwrap().to_string();
    rig.send("/api/blueprints", json!({ "source": MAKER, "file": "maker.js" })).await;
    let held = &rig;
    let make = |key: &'static str, with: Value| async move {
        let asked = json!({ "blueprint": "maker", "key": key, "params": { "with": with }, "wait": true });
        let applied = held.send("/api/apply", asked).await;
        assert_eq!(applied["finished"]["status"], "ok", "{applied}");
        applied["finished"]["outputs"].clone()
    };

    // Under a page by its title, with a discussion and an icon, said as a person's is.
    let mark = rig.mark();
    let with = json!({ "title": "Write back", "body": "Later.", "under": "caching", "discussion": true, "icon": "🧪" });
    let made = make("page", with).await;
    let id = made["id"].as_str().unwrap_or_default().to_string();
    assert_eq!((made["title"].as_str(), made["file"].clone()), (Some("Write back"), Value::Null), "{made}");
    let shown = rig.read(&format!("/api/pages/{id}")).await;
    let data = &shown["page"]["data"];
    assert_eq!(
        (data["parent"].as_str(), data["discussion"].clone(), data["icon"].as_str(), data["body"].as_str()),
        (Some(wiki.as_str()), json!(true), Some("🧪"), Some("Later.")),
        "{shown}"
    );
    let said = rig.event("record.created", |event| event.seq > mark && event.data["id"] == id).await;
    assert_eq!(said.data["collection"], "topics");

    // Under a folder of a library: a document of it, its file written, with what a page has of its own.
    let with = json!({ "title": "First steps", "body": "Begin.", "under": "shop-docs:guides", "icon": "flask:blue" });
    let made = make("document", with).await;
    assert_eq!(
        (made["id"].as_str(), made["file"].as_str()),
        (Some("shop-docs:guides:first-steps"), Some("docs/guides/first-steps.md")),
        "{made}"
    );
    assert_eq!(read(&dir, "docs/guides/first-steps.md"), "# First steps\n\nBegin.\n");
    let shown = rig.read("/api/pages/shop-docs:guides:first-steps").await;
    assert_eq!(shown["page"]["data"]["icon"], "flask:blue", "{shown}");

    // Refused with a sentence where it says both where it is and what it is under, or an icon that is none.
    for (key, with, says) in [
        ("both", json!({ "title": "Lost", "under": "caching", "project": "shop" }), "and not both"),
        ("icon", json!({ "title": "Odd", "icon": "Not An Icon" }), "an icon is one emoji"),
    ] {
        let why = make(key, with).await["why"].as_str().unwrap_or_default().to_string();
        assert!(why.contains(says), "{key}: {why}");
    }
    // What it takes is what the person's command takes.
    let actions = rig.read("/api/actions").await;
    let spec = actions["actions"].as_array().unwrap().iter().find(|one| one["name"] == "page.make").cloned();
    assert_eq!(spec.unwrap_or_default()["capability"], "records:write");
}

#[tokio::test]
async fn a_project_removed_with_a_library_takes_its_pages_from_the_list_and_nothing_else_and_gives_them_back()
{
    let rig = Rig::new().await;
    let topic = rule(&rig).await;
    let dir = shop(&rig, &format!("topic:{topic}")).await;
    rig.send("/api/projects", json!({ "name": "Yard", "set_up": false })).await;
    let asked = json!({ "blueprint": "std/docs", "project": "yard", "wait": true });
    assert_eq!(rig.send("/api/apply", asked).await["finished"]["status"], "ok");
    let space = rig.read("/api/workspaces").await["workspaces"][0]["id"].as_str().unwrap().to_string();
    let before = (rig.read("/api/pages").await, files(&dir));
    let linked = format!("/api/pages/{topic}/linked");
    assert!(rig.read(&linked).await.to_string().contains("shop-docs:overview"), "linked to from the library");

    let (status, gone) = rig.call(Method::DELETE, "/api/projects/shop", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    let listed = rig.read("/api/pages").await;
    page(&listed, &topic);
    page(&listed, "yard-docs");
    assert!(!listed.to_string().contains("shop-docs"), "no page of a project that is not there: {listed}");
    assert!(!rig.read(&linked).await.to_string().contains("shop-docs"), "nor anything linking from one");
    let (status, said) = asked_of(&rig, "/api/pages/shop-docs").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{said}");
    for path in
        [format!("/api/workspaces/{space}/graph"), format!("/api/pages/{topic}"), "/api/search?q=rule".into()]
    {
        let (status, said) = asked_of(&rig, &path).await;
        assert_eq!(status, StatusCode::OK, "{path}: {said}");
    }

    let trash = gone["trash"].as_str().unwrap().to_string();
    rig.send(&format!("/api/trash/{trash}/restore"), json!({})).await;
    assert_eq!((rig.read("/api/pages").await, files(&dir)), before, "given back, its pages are as they were");
}

async fn asked_of(rig: &Rig, path: &str) -> (StatusCode, Value) {
    rig.call(Method::GET, path, Some(&rig.token), None).await
}
