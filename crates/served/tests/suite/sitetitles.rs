//! The titles a site shows of the factory's pages: each of a page its reader opens by its place (decision 0012, D5), and
//! published, of one that whoever publishes it opens too. A page not opened is drawn as one that is not there, and a
//! page under it is no page of that wiki, as the tree of pages reads it for the same reader.

use std::collections::BTreeMap;
use std::sync::Arc;

use design::topical::Drawer;
use kernel::place::FACTORY;
use kernel::topics::TOPICS;
use kernel::{Principal, PrincipalKind};
use serde_json::{Map, Value, json};
use served::sites::{self, Asked, Published};
use studio::collections::Spec;

use crate::unopened::{Made, made};

/// What only the titles of pages Grace does not open say, as an address says it too.
const WORD: &str = "zanzibar";

/// A page of `shop` with one under it, and a page of `yard` with one of `yard` and two of `shop` under it, the last of
/// them with one of `yard` under it.
struct Pages {
    theirs: String,
    ours: String,
    missing: String,
}

async fn filled(made: &Made) -> Pages {
    let by = Principal::system();
    let status = json!({ "type": "choice", "of": ["open", "done"] });
    let fields = json!({ "title": { "type": "text", "required": true }, "status": status });
    let spec = Spec::read(&fields, &json!(null), None).unwrap().modelled(Some(kernel::topics::MODEL));
    let table = made.studio.collections.ensure(FACTORY, TOPICS, spec, None, &by).await.unwrap();
    let add = async |title: &str, project: &str, parent: Option<&str>, position: f64| {
        let cells = json!({ "title": title, "project": project, "parent": parent });
        let cells: Map<String, Value> = cells.as_object().unwrap().clone();
        made.studio.collections.add(&table, cells, position, &by).await.unwrap().id
    };
    let theirs = add("Zanzibar plans", "shop", None, 1.0).await;
    add("Zanzibar costs", "shop", Some(&theirs), 1.0).await;
    let ours = add("Handbook", "yard", None, 2.0).await;
    // Called as the one beside it that Grace opens, and before it: hers is numbered only where this one is told.
    add("Setup", "shop", Some(&ours), 1.0).await;
    add("Setup", "yard", Some(&ours), 2.0).await;
    let hidden = add("Zanzibar notes", "shop", Some(&ours), 3.0).await;
    add("Beneath", "yard", Some(&hidden), 1.0).await;
    let missing = studio::collections::record_id(FACTORY, TOPICS, 999);
    let site = json!({ "title": "Site", "pages": [
        { "route": "/theirs", "wiki": theirs },
        { "route": "/missing", "wiki": missing },
        { "route": "/ours", "wiki": ours },
        { "route": "/theirs-alone", "page": theirs },
        { "route": "/missing-alone", "page": missing },
    ] });
    let root = made.studio.projects.dir_of("yard").unwrap();
    std::fs::write(root.join("design/site.json"), site.to_string()).unwrap();
    Pages { theirs, ours, missing }
}

/// Draws a page as everything it was handed: its own title, and the titles and addresses beside it.
fn drawer() -> Drawer {
    Arc::new(|asked| Ok(json!({ "html": format!("<article>{asked}</article>") })))
}

/// The status and the page at `path` of `yard`'s live site, as `who` is given it.
async fn live(made: &Made, who: &Principal, path: &str) -> (u16, String) {
    let (name, _) = made.site(who, "yard").await.unwrap();
    let wanted = Asked { name: &name, path, query: "" };
    let answer = sites::serve(&made.studio, &made.ways, 1_000, None, wanted, &drawer()).await.unwrap();
    let status = answer.status().as_u16();
    let body = axum::body::to_bytes(answer.into_body(), usize::MAX).await.unwrap();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

/// `yard`'s site published by `who`: what it came to, and each file of it by its path.
async fn published(made: &Made, who: &Principal, folder: &str) -> (Published, BTreeMap<String, String>) {
    let done = sites::publish(&made.studio, "yard", (folder, None), who, &drawer()).await.unwrap();
    let root = made.studio.projects.dir_of("yard").unwrap();
    let read = |path: &String| {
        let held = std::fs::read(root.join(path)).unwrap();
        (path[folder.len() + 1..].to_string(), String::from_utf8_lossy(&held).to_string())
    };
    let files = done.files.iter().map(read).collect();
    (done, files)
}

fn says(text: &str) -> bool {
    text.to_lowercase().contains(WORD)
}

/// What is said of the page that is hidden, as it would be said of the one that is not there.
fn as_missing(pages: &Pages, text: &str) -> String {
    text.replace(&pages.theirs, &pages.missing).replace("/theirs", "/missing")
}

#[tokio::test]
async fn a_live_site_shows_no_title_of_a_page_its_reader_does_not_open() {
    let made = made().await;
    let pages = filled(&made).await;
    assert_eq!(made.grace.kind, PrincipalKind::User);
    for (hidden, missing) in [
        ("theirs/", "missing/"),
        ("theirs/zanzibar-costs/", "missing/zanzibar-costs/"),
        ("theirs-alone/", "missing-alone/"),
    ] {
        let (status, said) = live(&made, &made.grace, hidden).await;
        let (meant, words) = live(&made, &made.grace, missing).await;
        assert_eq!((status, as_missing(&pages, &said)), (meant, words), "{hidden}");
        // The address asked for is said back where nothing is there; no title is.
        assert!(!says(&said.replace("zanzibar-costs", "")), "{hidden}: {said}");
    }

    let (status, ours) = live(&made, &made.grace, "ours/").await;
    assert_eq!(status, 200);
    assert!(ours.contains("Handbook") && ours.contains("Setup"), "{ours}");
    assert!(!says(&ours) && !ours.contains("Beneath") && !ours.contains("setup-2"), "{ours}");
    let (status, setup) = live(&made, &made.grace, "ours/setup/").await;
    assert!(status == 200 && setup.contains("\"project\":\"yard\"") && !says(&setup), "{setup}");
    for gone in ["ours/setup-2/", "ours/zanzibar-notes/", "ours/zanzibar-notes/beneath/"] {
        assert_eq!(live(&made, &made.grace, gone).await.0, 404, "{gone}");
    }
}

#[tokio::test]
async fn a_live_site_shows_whoever_opens_every_page_all_of_them() {
    let made = made().await;
    filled(&made).await;
    for (path, title) in [
        ("theirs/", "Zanzibar plans"),
        ("theirs/zanzibar-costs/", "Zanzibar costs"),
        ("theirs-alone/", "Zanzibar plans"),
        ("ours/", "Zanzibar notes"),
        ("ours/setup/", "Setup"),
        ("ours/setup-2/", "Setup"),
        ("ours/zanzibar-notes/", "Zanzibar notes"),
        ("ours/zanzibar-notes/beneath/", "Beneath"),
    ] {
        let (status, said) = live(&made, &made.ada, path).await;
        assert!(status == 200 && said.contains(title), "{path} ({status}): {said}");
    }
}

#[tokio::test]
async fn a_site_is_published_with_no_title_whoever_publishes_it_does_not_open() {
    let made = made().await;
    let pages = filled(&made).await;
    let (done, files) = published(&made, &made.grace, "site").await;
    for (path, text) in &files {
        assert!(!says(path) && !says(text), "{path}: {text}");
    }
    assert!(!says(&done.as_value().to_string()), "{}", done.as_value());
    for (hidden, missing) in
        [("theirs/index.html", "missing/index.html"), ("theirs-alone/index.html", "missing-alone/index.html")]
    {
        assert_eq!(as_missing(&pages, &files[hidden]), files[missing], "{hidden}");
    }
    assert!(files["ours/index.html"].contains("Handbook"), "{:?}", files["ours/index.html"]);
    assert!(files["ours/setup/index.html"].contains("\"project\":\"yard\""));
    let under: Vec<&String> = files.keys().filter(|path| path.starts_with("ours/")).collect();
    assert_eq!(under, ["ours/index.html", "ours/setup/index.html"]);

    // Published by whoever opens all of them, it holds all of them, and leaves nothing out.
    let (done, files) = published(&made, &made.ada, "whole").await;
    assert!(done.left_out.is_empty(), "{:?}", done.left_out);
    for (path, title) in [
        ("theirs/index.html", "Zanzibar plans"),
        ("theirs/zanzibar-costs/index.html", "Zanzibar costs"),
        ("theirs-alone/index.html", "Zanzibar plans"),
        ("ours/index.html", "Zanzibar notes"),
        ("ours/setup-2/index.html", "Setup"),
        ("ours/zanzibar-notes/beneath/index.html", "Beneath"),
    ] {
        assert!(files[path].contains(title), "{path}: {}", files[path]);
    }
    assert!(!pages.ours.is_empty() && files["sitemap.xml"].contains("/ours/zanzibar-notes/beneath"));
}
