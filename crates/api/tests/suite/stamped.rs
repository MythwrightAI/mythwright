//! What every row has that nobody writes: when it was made and last
//! edited, and by whom (`kernel::stamped`). Kept by the factory in the
//! write of what made or changed it, read through every door, sorted and
//! held to in a window as any column is, and written by nobody.

use std::sync::Arc;

use kernel::ManualClock;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

const NOTES: &str = "blueprint: notes
steps:
  notes:
    do: collection.ensure
    with:
      name: notes
      fields:
        title: { type: text, required: true }
        quiet: { type: text, quiet: true }
      history:
        record.created: \"{actor} wrote it\"
        record.updated: \"{actor} changed its {changed}\"
        record.commented: \"{actor} said: {body}\"
";

const MINUTE: i64 = 60_000;
const DAY: i64 = 24 * 60 * MINUTE;

fn on(clock: &ManualClock, ms: i64) {
    clock.advance(std::time::Duration::from_millis(ms as u64));
}

/// A factory whose clock the test moves, with a project's notes and its board.
async fn noted() -> (Rig, ManualClock) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::with("api-stamped", |config, _| config.clock = Some(Arc::new(moved))).await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let made = rig.send("/api/apply", json!({ "source": NOTES, "project": "shop", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    (rig, clock)
}

async fn note(rig: &Rig, title: &str) -> Value {
    rig.send("/api/collections/shop/notes/records", json!({ "fields": { "title": title } })).await
}

async fn changed(rig: &Rig, token: &str, id: &str, fields: Value) -> (StatusCode, Value) {
    rig.call(Method::PATCH, &format!("/api/records/{id}"), Some(token), Some(json!({ "fields": fields })))
        .await
}

fn stamps(record: &Value) -> (i64, String, i64, String) {
    let text = |name: &str| record[name].as_str().unwrap_or_default().to_string();
    (
        record["created"].as_i64().unwrap(),
        text("created_by"),
        record["edited"].as_i64().unwrap(),
        text("edited_by"),
    )
}

async fn key(rig: &Rig) -> String {
    let made = rig.send("/api/credentials", json!({ "name": "other", "scopes": ["records", "board"] })).await;
    made["token"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn a_row_says_when_it_was_made_and_last_edited_and_by_whom_as_it_is_changed_said_on_and_read() {
    let (rig, clock) = noted().await;
    let made = note(&rig, "Tea").await;
    let id = made["id"].as_str().unwrap().to_string();
    let (created, created_by, edited, edited_by) = stamps(&made);
    assert!(created_by.starts_with("user:"), "{made}");
    assert_eq!(
        (edited, edited_by.as_str()),
        (created, created_by.as_str()),
        "a new row was last edited as it was made"
    );

    on(&clock, MINUTE);
    let read = rig.read(&format!("/api/records/{id}")).await;
    assert_eq!(stamps(&read), stamps(&made), "reading it edits nothing: {read}");

    let other = key(&rig).await;
    let (status, now) = changed(&rig, &other, &id, json!({ "title": "Green tea" })).await;
    assert_eq!(status, StatusCode::OK, "{now}");
    let (_, _, edited, edited_by) = stamps(&rig.read(&format!("/api/records/{id}")).await);
    assert_eq!(edited, created + MINUTE);
    assert!(edited_by.starts_with("key:"), "edited with a key, it is the key that edited it: {edited_by}");

    // What is kept on a row for whatever looks after it is no news of it.
    on(&clock, MINUTE);
    let (status, _) = changed(&rig, &rig.token, &id, json!({ "quiet": "kept" })).await;
    assert_eq!(status, StatusCode::OK);
    let after_quiet = rig.read(&format!("/api/records/{id}")).await;
    assert_eq!(after_quiet["edited"].as_i64().unwrap(), created + MINUTE, "{after_quiet}");
    assert_eq!(after_quiet["updated"].as_i64().unwrap(), created + 2 * MINUTE, "it was still written");

    on(&clock, MINUTE);
    let said = rig.send(&format!("/api/records/{id}/comments"), json!({ "body": "Steep it longer." })).await;
    assert!(said.is_object(), "{said}");
    let commented = rig.read(&format!("/api/records/{id}")).await;
    let (_, _, edited, edited_by) = stamps(&commented);
    assert_eq!(edited, created + 3 * MINUTE, "something said on it is when it was last edited");
    assert_eq!(edited_by, created_by);
    assert_eq!(commented["updated"], after_quiet["updated"], "and nothing of the row was written but that");
    assert_eq!(commented["created"].as_i64().unwrap(), created, "{commented}");
}

#[tokio::test]
async fn a_card_moved_is_last_edited_then_and_nobody_gives_a_row_what_the_factory_keeps() {
    let (rig, clock) = noted().await;
    rig.board("shop").await;
    let card = rig.send("/api/board/shop/items", json!({ "title": "Write the README" })).await;
    let id = card["id"].as_str().unwrap().to_string();
    assert_eq!(card["edited"], card["created"], "{card}");
    on(&clock, MINUTE);
    let other = key(&rig).await;
    let (status, moved) = rig
        .call(
            Method::PATCH,
            &format!("/api/board/items/{id}"),
            Some(&other),
            Some(json!({ "status": "ready" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{moved}");
    assert_eq!(moved["edited"].as_i64().unwrap(), card["created"].as_i64().unwrap() + MINUTE, "{moved}");
    assert!(moved["edited_by"].as_str().unwrap().starts_with("key:"), "{moved}");

    let made = note(&rig, "Tea").await;
    let row = made["id"].as_str().unwrap();
    for (name, value) in [("edited", json!(5)), ("created_by", json!("user:nobody")), ("created", json!(1))] {
        let (status, refused) = changed(&rig, &rig.token, row, json!({ name: value })).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{name}: {refused}");
        let said = refused["error"]["message"].as_str().unwrap_or_default();
        assert!(said.contains("nobody gives a value"), "{name}: {said}");
    }
    let (status, refused) = rig
        .post(
            "/api/collections/shop/notes/records",
            json!({ "fields": { "title": "Mint", "edited_by": "user:x" } }),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert_eq!(stamps(&rig.read(&format!("/api/records/{row}")).await), stamps(&made));
}

async fn titles(rig: &Rig, asked: &str) -> Vec<String> {
    let read = rig.read(&format!("/api/collections/shop/notes/rows?{asked}")).await;
    read["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["data"]["title"].as_str().unwrap().to_string())
        .collect()
}

async fn view(rig: &Rig, body: Value) -> (StatusCode, Value) {
    rig.post("/api/collections/shop/notes/views", body).await
}

#[tokio::test]
async fn a_window_is_sorted_and_held_to_when_rows_were_last_edited_and_by_whom() {
    let (rig, clock) = noted().await;
    let mut ids = Vec::new();
    for title in ["Tea", "Coffee", "Cocoa"] {
        ids.push(note(&rig, title).await["id"].as_str().unwrap().to_string());
        on(&clock, MINUTE);
    }
    on(&clock, 2 * DAY);
    let other = key(&rig).await;
    assert_eq!(changed(&rig, &other, &ids[0], json!({ "title": "Black tea" })).await.0, StatusCode::OK);
    on(&clock, MINUTE);
    assert_eq!(
        changed(&rig, &rig.token, &ids[1], json!({ "title": "Black coffee" })).await.0,
        StatusCode::OK
    );

    assert_eq!(titles(&rig, "sort=edited&down=1").await, ["Black coffee", "Black tea", "Cocoa"]);
    assert_eq!(titles(&rig, "sort=edited").await, ["Cocoa", "Black tea", "Black coffee"]);
    assert_eq!(titles(&rig, "sort=created&down=1").await, ["Cocoa", "Black coffee", "Black tea"]);
    assert_eq!(titles(&rig, "sort=edited_by").await.len(), 3);

    let saved = view(&rig, json!({ "name": "lately", "kind": "table", "only": { "edited": ["day"] }, "stamps": ["created", "edited"] })).await;
    assert_eq!(saved.0, StatusCode::OK, "{}", saved.1);
    assert_eq!(titles(&rig, "view=lately&sort=edited&down=1").await, ["Black coffee", "Black tea"]);
    let counted = rig.read("/api/collections/shop/notes/rows/counted?view=lately").await;
    assert_eq!(counted["count"], 2, "{counted}");
    let kept =
        saved.1["views"].as_array().unwrap().iter().find(|one| one["name"] == "lately").cloned().unwrap();
    assert_eq!(kept["stamps"], json!(["created", "edited"]), "{kept}");

    assert_eq!(
        view(&rig, json!({ "name": "mine", "kind": "table", "only": { "edited_by": ["me"] } })).await.0,
        StatusCode::OK
    );
    assert_eq!(titles(&rig, "view=mine").await, ["Black coffee", "Cocoa"], "rows the reader last edited");
    let theirs =
        rig.call(Method::GET, "/api/collections/shop/notes/rows?view=mine", Some(&other), None).await.1;
    let theirs: Vec<&str> =
        theirs["rows"].as_array().unwrap().iter().map(|row| row["data"]["title"].as_str().unwrap()).collect();
    assert_eq!(theirs, ["Black tea"], "read with the key, `me` is the key, as what it changes is said to be");

    // A view says none, and is not offered them again; one says what no row has, and is refused.
    let no = view(&rig, json!({ "name": "plain", "kind": "table", "stamps": [] })).await;
    let plain = no.1["views"].as_array().unwrap().iter().find(|one| one["name"] == "plain").cloned().unwrap();
    assert_eq!(plain["stamps"], json!([]), "{plain}");
    let (status, refused) = view(&rig, json!({ "name": "odd", "kind": "table", "stamps": ["born"] })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let (status, refused) =
        view(&rig, json!({ "name": "odd", "kind": "table", "only": { "edited": ["yesterday"] } })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
}
