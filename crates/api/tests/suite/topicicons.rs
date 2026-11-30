//! A topic's icon over HTTP: what stands before its title wherever the
//! page is named. It is a field of the topic's row, given, changed and
//! taken away at the door any record is changed by, each change a line
//! of the row's history that says what it was and what it came to, and
//! no revision of what the page says.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

async fn patched(rig: &Rig, id: &str, fields: Value) -> Value {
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

/// The icon of the topic `id` as each door that reads it hands it: whole, and in the list of every topic.
async fn icon_of(rig: &Rig, id: &str) -> Value {
    let whole = rig.read(&format!("/api/topics/{id}")).await;
    let listed = rig.read("/api/topics").await;
    let line =
        listed["topics"].as_array().unwrap().iter().find(|one| one["id"] == json!(id)).unwrap().clone();
    assert_eq!(whole["topic"]["data"]["icon"], line["data"]["icon"], "{whole} {line}");
    whole["topic"]["data"]["icon"].clone()
}

/// Waits for the line of `id`'s history that ends with `said`, and gives it whole.
async fn said_of(rig: &Rig, id: &str, said: &str) -> String {
    let event = rig
        .event("collection.history", |event| {
            event.data["record"] == json!(id)
                && event.data["said"].as_str().is_some_and(|line| line.ends_with(said))
        })
        .await;
    event.data["said"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn a_topics_icon_is_given_changed_and_taken_away_as_any_field_is_each_with_its_line_of_history() {
    let rig = Rig::new().await;
    let made = rig.send("/api/topics", json!({ "title": "Handbook" })).await;
    let id = made["id"].as_str().unwrap().to_string();
    assert!(made["data"]["icon"].as_str().unwrap_or_default().is_empty(), "made with none: {made}");
    assert!(icon_of(&rig, &id).await.as_str().unwrap_or_default().is_empty());

    let given = patched(&rig, &id, json!({ "icon": "📘" })).await;
    assert_eq!(given["data"]["icon"], json!("📘"), "{given}");
    assert_eq!(icon_of(&rig, &id).await, json!("📘"));
    let line = said_of(&rig, &id, "changed its icon from nothing to 📘").await;
    assert!(!line.starts_with("changed"), "it says who: {line}");

    // An icon of the client's set, by its name: the daemon keeps the name.
    patched(&rig, &id, json!({ "icon": "book-open" })).await;
    assert_eq!(icon_of(&rig, &id).await, json!("book-open"));
    said_of(&rig, &id, "changed its icon from 📘 to book-open").await;

    patched(&rig, &id, json!({ "icon": null })).await;
    assert!(icon_of(&rig, &id).await.as_str().unwrap_or_default().is_empty(), "taken away");
    said_of(&rig, &id, "changed its icon from book-open to nothing").await;

    // What the page says is as it was: its icon is no revision of it.
    let revisions = rig.read(&format!("/api/topics/{id}/revisions")).await;
    assert_eq!(revisions["revisions"].as_array().unwrap().len(), 1, "{revisions}");
}

#[tokio::test]
async fn a_page_under_another_has_an_icon_of_its_own_and_the_table_shows_it_in_no_view_to_begin_with() {
    let rig = Rig::new().await;
    let wiki = rig.send("/api/topics", json!({ "title": "Handbook" })).await;
    let wiki = wiki["id"].as_str().unwrap().to_string();
    let page = rig.send("/api/topics", json!({ "title": "Deploying", "under": wiki })).await;
    let page = page["id"].as_str().unwrap().to_string();
    patched(&rig, &page, json!({ "icon": "rocket" })).await;
    assert_eq!(icon_of(&rig, &page).await, json!("rocket"));
    assert!(icon_of(&rig, &wiki).await.as_str().unwrap_or_default().is_empty(), "the wiki keeps its own");

    let tables = rig.read("/api/collections?project=@").await;
    let table = tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == json!("topics"));
    let table = table.unwrap_or_else(|| panic!("the factory has its topics: {tables}"));
    let icon =
        table["fields"].as_array().unwrap().iter().find(|field| field["name"] == json!("icon")).cloned();
    let icon = icon.unwrap_or_else(|| panic!("the table has the model's icon: {table}"));
    assert_eq!(icon["kind"], json!("text"), "{icon}");
    assert_eq!(icon["hidden"], json!(true), "set aside, it is no column of a view to begin with: {icon}");
}
