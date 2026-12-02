//! A topic's cover over HTTP: the wide picture across the top of its
//! page. It is two fields of the topic's row, `cover` and
//! `cover_position`, given, changed and taken away at the door any record
//! is changed by, each change a line of the row's history and no revision
//! of what the page says. A cover is a picture attached to the topic, a
//! picture of its project's library or one of the gallery's; anything
//! else is refused, and a picture attached is read by whoever may read
//! the topic and by nobody else.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

async fn change(rig: &Rig, id: &str, fields: Value) -> (StatusCode, Value) {
    let path = format!("/api/records/{id}");
    rig.call(Method::PATCH, &path, Some(&rig.token), Some(json!({ "fields": fields }))).await
}

async fn patched(rig: &Rig, id: &str, fields: Value) -> Value {
    let (status, answer) = change(rig, id, fields).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    answer
}

/// The cover of the topic `id` and where its band stands, as each door that reads it hands them: whole, and in the
/// list of every topic.
async fn cover_of(rig: &Rig, id: &str) -> (Value, Value) {
    let whole = rig.read(&format!("/api/topics/{id}")).await;
    let listed = rig.read("/api/topics").await;
    let line =
        listed["topics"].as_array().unwrap().iter().find(|one| one["id"] == json!(id)).unwrap().clone();
    let data = &whole["topic"]["data"];
    assert_eq!(data["cover"], line["data"]["cover"], "{whole} {line}");
    let cover = if data["cover"].as_str().unwrap_or_default().is_empty() {
        Value::Null
    } else {
        data["cover"].clone()
    };
    (cover, data["cover_position"].clone())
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

/// Attaches `bytes` to the record `record` as `name`, with `token`: what the daemon answers.
async fn attach(rig: &Rig, token: &str, record: &str, name: &str, bytes: &[u8]) -> (StatusCode, Value) {
    let answer = rig
        .client
        .post(format!("{}/api/records/{record}/attachments?name={name}", rig.url))
        .bearer_auth(token)
        .header("content-type", "image/png")
        .body(bytes.to_vec())
        .send()
        .await
        .unwrap();
    let status = answer.status();
    (status, answer.json().await.unwrap_or(Value::Null))
}

async fn attached(rig: &Rig, record: &str, name: &str) -> String {
    let (status, kept) = attach(rig, &rig.token, record, name, b"\x89PNG a wide picture").await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    kept["id"].as_str().unwrap().to_string()
}

async fn key(rig: &Rig, scopes: &[&str]) -> String {
    let made = rig.send("/api/credentials", json!({ "name": "reader", "scopes": scopes })).await;
    made["token"].as_str().unwrap().to_string()
}

/// A page of the project `shop`, which has a library to take a cover from.
async fn shop_page(rig: &Rig, title: &str) -> String {
    rig.send("/api/projects", json!({ "name": "Shop" })).await;
    let made = rig.send("/api/topics", json!({ "title": title, "project": "shop" })).await;
    made["id"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn a_topics_cover_of_each_kind_is_given_changed_and_taken_away_each_with_its_line_of_history() {
    let rig = Rig::new().await;
    let id = shop_page(&rig, "Handbook").await;
    assert_eq!(cover_of(&rig, &id).await, (Value::Null, Value::Null), "made with none");

    // One of the gallery's: a gradient, then a colour of the theme's.
    let given = patched(&rig, &id, json!({ "cover": "gradient:dusk" })).await;
    assert_eq!(given["data"]["cover"], json!("gradient:dusk"), "{given}");
    assert_eq!(cover_of(&rig, &id).await.0, json!("gradient:dusk"));
    let line = said_of(&rig, &id, "changed its cover from nothing to gradient:dusk").await;
    assert!(!line.starts_with("changed"), "it says who: {line}");
    patched(&rig, &id, json!({ "cover": "colour:blue" })).await;
    said_of(&rig, &id, "changed its cover from gradient:dusk to colour:blue").await;

    // A picture attached to the page itself.
    let picture = attached(&rig, &id, "harbour.png").await;
    patched(&rig, &id, json!({ "cover": format!("attachment:{picture}") })).await;
    assert_eq!(cover_of(&rig, &id).await.0, json!(format!("attachment:{picture}")));
    said_of(&rig, &id, &format!("changed its cover from colour:blue to attachment:{picture}")).await;

    // Where its band stands on the picture, moved apart from the picture.
    patched(&rig, &id, json!({ "cover_position": 30 })).await;
    assert_eq!(cover_of(&rig, &id).await.1.as_f64(), Some(30.0));
    said_of(&rig, &id, "changed its cover position from nothing to 30").await;

    // A picture of its project's library, by its path from the top of the project.
    patched(&rig, &id, json!({ "cover": "library:docs/pictures/harbour.jpg", "cover_position": null })).await;
    assert_eq!(cover_of(&rig, &id).await, (json!("library:docs/pictures/harbour.jpg"), Value::Null));

    patched(&rig, &id, json!({ "cover": null })).await;
    assert_eq!(cover_of(&rig, &id).await.0, Value::Null, "taken away");
    said_of(&rig, &id, "changed its cover from library:docs/pictures/harbour.jpg to nothing").await;

    // What the page says is as it was: its cover is no revision of it.
    let revisions = rig.read(&format!("/api/topics/{id}/revisions")).await;
    assert_eq!(revisions["revisions"].as_array().unwrap().len(), 1, "{revisions}");

    // Set aside, neither field is a column of the table's views to begin with.
    let tables = rig.read("/api/collections?project=@").await;
    let table = tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == json!("topics"));
    let fields = table.unwrap_or_else(|| panic!("the factory has its topics: {tables}"))["fields"].clone();
    for (name, kind) in [("cover", "text"), ("cover_position", "number")] {
        let field = fields.as_array().unwrap().iter().find(|field| field["name"] == json!(name)).cloned();
        let field = field.unwrap_or_else(|| panic!("the table has the model's {name}: {fields}"));
        assert_eq!((field["kind"].clone(), field["hidden"].clone()), (json!(kind), json!(true)), "{field}");
    }
}

#[tokio::test]
async fn a_cover_that_is_none_of_its_kinds_is_refused_and_the_page_keeps_the_one_it_had() {
    let rig = Rig::new().await;
    let id = shop_page(&rig, "Handbook").await;
    patched(&rig, &id, json!({ "cover": "gradient:sea" })).await;
    let other = rig.send("/api/topics", json!({ "title": "Another page", "project": "shop" })).await;
    let elsewhere = attached(&rig, other["id"].as_str().unwrap(), "elsewhere.png").await;

    for wrong in [
        json!("https://example.com/harbour.png"),
        json!("http://127.0.0.1:9/x.png"),
        json!("harbour.png"),
        json!("gradient:rainbow"),
        json!("colour:mauve"),
        json!("Gradient:Dusk"),
        json!("attachment:../secret"),
        json!("attachment:"),
        json!("library:../outside.png"),
        json!("library:/etc/hostname.png"),
        json!("library:docs/notes.md"),
        json!("library:"),
        json!(42),
        json!(["gradient:dusk"]),
    ] {
        let (status, refused) = change(&rig, &id, json!({ "cover": wrong })).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{wrong}: {refused}");
        assert!(refused.to_string().contains("a cover is"), "{wrong}: {refused}");
    }
    let (status, refused) = change(&rig, &id, json!({ "cover": "gradient:dusk:extra" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("gradient:dusk"), "it says what a cover is: {refused}");

    // A picture attached to another record is never this page's cover: it is read as that record is.
    let (status, refused) = change(&rig, &id, json!({ "cover": format!("attachment:{elsewhere}") })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("is not attached to this page"), "{refused}");

    // Where the band stands is a number from 0 to 100.
    for wrong in [json!(150), json!(-3), json!("thirty")] {
        let (status, refused) = change(&rig, &id, json!({ "cover_position": wrong })).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{wrong}: {refused}");
    }

    // A workspace's page has no library to take one from.
    let loose = rig.send("/api/topics", json!({ "title": "Loose page" })).await;
    let loose = loose["id"].as_str().unwrap().to_string();
    let (status, refused) = change(&rig, &loose, json!({ "cover": "library:docs/harbour.png" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("has no library"), "{refused}");

    assert_eq!(cover_of(&rig, &id).await, (json!("gradient:sea"), Value::Null), "refused, it is as it was");
}

#[tokio::test]
async fn a_picture_cover_is_read_by_whoever_may_read_the_topic_and_by_nobody_else() {
    let rig = Rig::new().await;
    let id = shop_page(&rig, "How the till works").await;
    let picture = attached(&rig, &id, "till.png").await;
    patched(&rig, &id, json!({ "cover": format!("attachment:{picture}"), "cover_position": 25 })).await;

    let fetched = |token: String, path: String| {
        let rig = &rig;
        async move {
            let answer =
                rig.client.get(format!("{}{path}", rig.url)).bearer_auth(token).send().await.unwrap();
            (answer.status(), answer.bytes().await.unwrap().to_vec())
        }
    };
    let reader = key(&rig, &["records:read"]).await;
    let whole = fetched(reader.clone(), format!("/api/topics/{id}")).await;
    assert_eq!(whole.0, StatusCode::OK);
    let (status, bytes) = fetched(reader, format!("/api/attachments/{picture}")).await;
    assert_eq!((status, bytes.as_slice()), (StatusCode::OK, b"\x89PNG a wide picture".as_slice()));

    let outside = key(&rig, &["channels:read"]).await;
    for door in [format!("/api/topics/{id}"), format!("/api/attachments/{picture}")] {
        let (status, _) = fetched(outside.clone(), door.clone()).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{door}");
    }
    // Nor is one put up as a cover by whoever may only read the page.
    let reader = key(&rig, &["records:read"]).await;
    let (status, _) = attach(&rig, &reader, &id, "mine.png", b"\x89PNG").await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}
