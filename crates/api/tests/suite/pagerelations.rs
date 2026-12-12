//! A field that names pages (`of: '@pages'`, `typed::fields::PAGES`): a
//! page of a wiki or a library's document, anywhere its writer may read
//! it, declared by a blueprint or chosen as a column's type, and refused in
//! one sentence for a page that is not there and one kept from the writer
//! alike.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// A library, a table of questions, each from a page and drawing on others, and a table of the project's own called `pages`.
const QUIZ: &str = "blueprint: quiz-tables
permissions: [projects]
steps:
  docs:
    do: collection.ensure
    with:
      name: docs
      store: documents
      at: docs
      fields: { title: { type: text, required: true }, body: { type: text }, path: { type: text } }
  pages:
    do: collection.ensure
    with:
      name: pages
      fields:
        title: { type: text, required: true }
  quiz:
    do: collection.ensure
    with:
      name: quiz
      fields:
        title: { type: text, required: true }
        page: { type: record, of: '@pages' }
        also: { type: records, of: '@pages' }
        mine: { type: record, of: pages }
";

/// A factory with a page, a project `learn` with a document in its library, and the tables declared: the page's id
/// and the document's.
async fn factory() -> (Rig, String, String) {
    let rig = Rig::new().await;
    let page = rig.send("/api/pages", json!({ "title": "Caching", "body": "What a cache keeps." })).await;
    rig.send("/api/projects", json!({ "name": "learn", "set_up": false })).await;
    let written = json!({ "path": "docs/eviction.md", "content": "# Eviction\n\nWhat goes first.\n" });
    let (status, said) =
        rig.call(Method::PUT, "/api/projects/learn/file", Some(&rig.token), Some(written)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let applied = rig.send("/api/apply", json!({ "source": QUIZ, "project": "learn", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let listed = rig.read("/api/pages").await;
    let document = listed["pages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["data"]["title"] == "Eviction")
        .unwrap_or_else(|| panic!("the document is a page: {listed}"))["id"]
        .as_str()
        .unwrap()
        .to_string();
    (rig, page["id"].as_str().unwrap().to_string(), document)
}

async fn add(rig: &Rig, token: &str, fields: Value) -> (StatusCode, Value) {
    let body = Some(json!({ "fields": fields }));
    rig.call(Method::POST, "/api/collections/learn/quiz/records", Some(token), body).await
}

/// The table of questions, as the daemon says it is declared.
async fn quiz(rig: &Rig) -> Value {
    let all = rig.read("/api/collections?project=learn").await;
    all["collections"].as_array().unwrap().iter().find(|one| one["name"] == "quiz").cloned().unwrap()
}

fn said(body: &Value) -> String {
    body["error"]["message"].as_str().unwrap_or_default().to_string()
}

#[tokio::test]
async fn a_field_of_pages_is_declared_by_a_blueprint_and_names_a_wikis_page_or_a_librarys_document() {
    let (rig, page, document) = factory().await;
    let table = quiz(&rig).await;
    let field = |name: &str| {
        table["fields"].as_array().unwrap().iter().find(|one| one["name"] == name).cloned().unwrap()
    };
    assert_eq!(
        (field("page")["of"].clone(), field("also")["of"].clone()),
        (json!(["@pages"]), json!(["@pages"])),
        "{table}"
    );
    // A table of the project's own called `pages` is that table, not the pages.
    assert_eq!(field("mine")["of"], json!(["pages"]), "{table}");

    let (status, made) =
        add(&rig, &rig.token, json!({ "title": "What is a hit?", "page": page, "also": [page, document] }))
            .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let id = made["id"].as_str().unwrap();
    let read = rig.read(&format!("/api/records/{id}")).await;
    assert_eq!(
        (read["data"]["page"].clone(), read["data"]["also"].clone()),
        (json!(page), json!([page, document])),
        "{read}"
    );

    // Neither a page that is not there, nor a record that is no page, nor a library's folder.
    for wrong in ["@-topics-999", "learn-1", "learn-docs"] {
        let (status, refused) = add(&rig, &rig.token, json!({ "title": "Wrong", "page": wrong })).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{wrong}: {refused}");
        assert!(said(&refused).contains(&format!("`{wrong}` is no page")), "{wrong}: {refused}");
    }
}

#[tokio::test]
async fn naming_a_page_takes_reading_it_and_one_kept_from_the_writer_is_refused_as_one_not_there_is() {
    let (rig, page, document) = factory().await;
    // A key that writes records and reads no project's files: a wiki's page is theirs to name, a library's document not.
    let made = rig.send("/api/credentials", json!({ "name": "records", "scopes": ["records"] })).await;
    let token = made["token"].as_str().unwrap();
    let (status, ok) = add(&rig, token, json!({ "title": "From a wiki", "page": page })).await;
    assert_eq!(status, StatusCode::OK, "{ok}");
    let (status, kept) = add(&rig, token, json!({ "title": "From a document", "page": document })).await;
    let (_, missing) =
        add(&rig, token, json!({ "title": "From nothing", "page": "learn-docs:nothing" })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{kept}");
    // The same words for a page kept from them and one that is not there, but for its id.
    assert_eq!(said(&kept).replace(&document, "<id>"), said(&missing).replace("learn-docs:nothing", "<id>"));

    // A row that names a page they may not read is changed in its other cells all the same.
    let (_, named) = add(&rig, &rig.token, json!({ "title": "Owner's", "page": document })).await;
    let id = named["id"].as_str().unwrap();
    let body = Some(json!({ "fields": { "title": "Changed" } }));
    let (status, changed) = rig.call(Method::PATCH, &format!("/api/records/{id}"), Some(token), body).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
}

#[tokio::test]
async fn a_column_somebody_adds_or_changes_may_name_pages() {
    let (rig, page, _) = factory().await;
    let added = rig
        .send(
            "/api/collections/learn/quiz/fields",
            json!({ "label": "Source", "kind": "record", "of": ["@pages"] }),
        )
        .await;
    let name = added["field"].as_str().unwrap().to_string();
    let source =
        added["table"]["fields"].as_array().unwrap().iter().find(|one| one["name"] == name.as_str()).cloned();
    assert_eq!(source.unwrap()["of"], json!(["@pages"]), "{added}");
    let mut fields = json!({ "title": "Sourced" });
    fields[name.as_str()] = json!(page);
    let (status, made) = add(&rig, &rig.token, fields).await;
    assert_eq!(status, StatusCode::OK, "{made}");

    // A text column changed to name pages, in its column's Change type.
    let notes =
        rig.send("/api/collections/learn/quiz/fields", json!({ "label": "Notes", "kind": "text" })).await;
    let notes = notes["field"].as_str().unwrap().to_string();
    let change = Some(json!({ "kind": "records", "of": ["@pages"] }));
    let path = format!("/api/collections/learn/quiz/fields/{notes}");
    let (status, changed) = rig.call(Method::PATCH, &path, Some(&rig.token), change).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    let table = quiz(&rig).await;
    let field = table["fields"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["name"] == notes.as_str())
        .cloned()
        .unwrap();
    assert_eq!(
        (field["kind"].clone(), field["of"].clone()),
        (json!("records"), json!(["@pages"])),
        "{table}"
    );
}
