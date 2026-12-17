//! A project's library placed among the pages (card 1474): an entry of the tree that stands for the library, under a
//! page, listed there and no longer with the libraries; moved as a page is, put back with the libraries, named by its
//! project (`library:shop`), and kept where it is as its project is renamed or its folder moved.

use std::path::Path;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

fn write(dir: &Path, path: &str, text: &str) {
    let file = dir.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

/// A project `shop` whose `docs` library holds a guide.
async fn shop(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
    let _ = std::fs::remove_dir_all(dir.join("docs"));
    write(&dir, "docs/guides/install.md", "# Installing it\n\nRun it.\n");
    let asked = json!({ "blueprint": "std/docs", "project": "shop", "wait": true });
    assert_eq!(rig.send("/api/apply", asked).await["finished"]["status"], "ok");
}

async fn page(rig: &Rig, title: &str, under: Option<&str>) -> String {
    let made = match under {
        Some(under) => rig.send("/api/pages", json!({ "title": title, "body": "", "under": under })).await,
        None => rig.send("/api/pages", json!({ "title": title, "body": "" })).await,
    };
    made["id"].as_str().unwrap_or_else(|| panic!("{made}")).to_string()
}

/// The page `id` as the pages are listed.
fn listed<'a>(pages: &'a Value, id: &str) -> &'a Value {
    pages["pages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["id"] == id)
        .unwrap_or_else(|| panic!("no page `{id}` among {pages}"))
}

/// The ids of the pages directly under `parent` (the wikis and libraries, for none), in the order they stand.
fn under(pages: &Value, parent: Option<&str>) -> Vec<String> {
    let mut found: Vec<&Value> = pages["pages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["data"]["parent"].as_str() == parent)
        .collect();
    found.sort_by(|a, b| a["position"].as_f64().unwrap().total_cmp(&b["position"].as_f64().unwrap()));
    found.iter().map(|one| one["id"].as_str().unwrap().to_string()).collect()
}

async fn moved(rig: &Rig, page: &str, to: Value) -> (StatusCode, Value) {
    rig.post(&format!("/api/pages/{page}/move"), to).await
}

#[tokio::test]
async fn a_library_placed_under_a_page_is_listed_there_and_no_longer_with_the_libraries() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let knowledge = page(&rig, "Knowledge", None).await;
    let notes = page(&rig, "Notes", Some(&knowledge)).await;
    let pages = rig.read("/api/pages").await;
    assert_eq!(
        listed(&pages, "shop-docs")["data"]["parent"],
        Value::Null,
        "with the libraries to begin with"
    );

    // Named by its project, as a page links it, placed at the end of the pages under Knowledge.
    let (status, line) = moved(&rig, "library:shop", json!({ "under": knowledge })).await;
    assert_eq!(status, StatusCode::OK, "{line}");
    assert_eq!((&line["id"], &line["data"]["parent"]), (&json!("shop-docs"), &json!(knowledge)), "{line}");
    let pages = rig.read("/api/pages").await;
    assert_eq!(under(&pages, Some(&knowledge)), [notes.clone(), "shop-docs".to_string()]);
    assert!(!under(&pages, None).contains(&"shop-docs".to_string()), "not listed twice: {pages}");
    // What is under it stays under it, read as it was.
    assert_eq!(listed(&pages, "shop-docs:guides")["data"]["parent"], "shop-docs");
    let heard = rig
        .event("topic.library.placed", |event| {
            event.data["placed"] == "shop-docs" && event.data["holds"] == true
        })
        .await;
    assert_eq!(heard.data["record"], json!(knowledge), "said of the page that holds it: {:?}", heard.data);

    // Nothing of the library moved: it is read, and opened, as it was.
    let read = rig.read("/api/pages/library:shop").await;
    assert_eq!(read["page"]["id"], "shop-docs", "{read}");
    let resolved = rig.read("/api/resources/library:shop/docs").await;
    assert_eq!(resolved["open"], "/shop/docs", "{resolved}");

    // A page moved before it lands before it, and it before a page as a page does.
    let (status, said) = moved(&rig, &notes, json!({ "under": knowledge, "before": "shop-docs" })).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    assert_eq!(
        under(&rig.read("/api/pages").await, Some(&knowledge)),
        [notes.clone(), "shop-docs".to_string()]
    );
    let (status, said) = moved(&rig, "shop-docs", json!({ "under": knowledge, "before": notes })).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    assert_eq!(
        under(&rig.read("/api/pages").await, Some(&knowledge)),
        ["shop-docs".to_string(), notes.clone()]
    );

    // Under another page, and back with the libraries.
    let (status, said) = moved(&rig, "shop-docs", json!({ "under": notes })).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let pages = rig.read("/api/pages").await;
    assert_eq!(under(&pages, Some(&knowledge)), std::slice::from_ref(&notes));
    assert_eq!(under(&pages, Some(&notes)), ["shop-docs".to_string()]);
    let (status, line) = moved(&rig, "shop-docs", json!({ "under": null })).await;
    assert_eq!(status, StatusCode::OK, "{line}");
    assert_eq!(line["data"]["parent"], Value::Null);
    let pages = rig.read("/api/pages").await;
    assert!(under(&pages, None).contains(&"shop-docs".to_string()), "with the libraries again: {pages}");
    assert!(under(&pages, Some(&notes)).is_empty());
}

#[tokio::test]
async fn a_library_is_placed_under_a_page_of_a_wiki_alone_and_its_place_is_written_by_no_other_door() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let knowledge = page(&rig, "Knowledge", None).await;
    let (status, said) = moved(&rig, "shop-docs", json!({ "under": "shop-docs:guides" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    let (status, said) = moved(&rig, &knowledge, json!({ "under": "shop-docs" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "nothing is carried into a library: {said}");
    let (status, said) = moved(&rig, "library:nowhere", json!({ "under": knowledge })).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{said}");
    let held = json!({ "libraries": [json!({ "library": "shop-docs", "position": 1 }).to_string()] });
    let (status, said) =
        rig.call(Method::PATCH, &format!("/api/records/{knowledge}"), Some(&rig.token), Some(held)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(under(&rig.read("/api/pages").await, Some(&knowledge)).is_empty());

    // Whoever may only read is refused, and finds it with the libraries.
    moved(&rig, "shop-docs", json!({ "under": knowledge })).await;
    let made = rig.send("/api/credentials", json!({ "name": "reader", "scopes": ["records:read"] })).await;
    let token = made["token"].as_str().unwrap();
    let (status, said) = rig
        .call(Method::POST, "/api/pages/shop-docs/move", Some(token), Some(json!({ "under": null })))
        .await;
    assert!(status == StatusCode::FORBIDDEN || status == StatusCode::BAD_REQUEST, "{status}: {said}");
    assert_eq!(listed(&rig.read("/api/pages").await, "shop-docs")["data"]["parent"], json!(knowledge));
}

#[tokio::test]
async fn a_placed_library_stays_where_it_is_as_its_project_is_renamed_and_goes_and_comes_back_with_its_page()
{
    let rig = Rig::new().await;
    shop(&rig).await;
    let knowledge = page(&rig, "Knowledge", None).await;
    moved(&rig, "shop-docs", json!({ "under": knowledge })).await;
    let (status, said) = rig
        .call(Method::PATCH, "/api/projects/shop", Some(&rig.token), Some(json!({ "name": "The stall" })))
        .await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let pages = rig.read("/api/pages").await;
    let line = listed(&pages, "shop-docs");
    assert_eq!(
        (&line["data"]["parent"], &line["data"]["title"]),
        (&json!(knowledge), &json!("The stall Docs"))
    );

    // Its folder moved, it is where it was.
    let to = rig.node().app.studio.projects.dir_of("shop").unwrap().with_file_name("stall-moved");
    let (status, said) = rig.post("/api/projects/shop/move", json!({ "to": to })).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    assert_eq!(listed(&rig.read("/api/pages").await, "shop-docs")["data"]["parent"], json!(knowledge));

    // The page that holds it to the Trash, it is with the libraries; given back, under it again.
    let (status, gone) =
        rig.call(Method::DELETE, &format!("/api/records/{knowledge}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    assert_eq!(listed(&rig.read("/api/pages").await, "shop-docs")["data"]["parent"], Value::Null);
    let trash = gone["trash"].as_str().unwrap_or_else(|| panic!("{gone}"));
    rig.send(&format!("/api/trash/{trash}/restore"), json!({})).await;
    assert_eq!(listed(&rig.read("/api/pages").await, "shop-docs")["data"]["parent"], json!(knowledge));
}
