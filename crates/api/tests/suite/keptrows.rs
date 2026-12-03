//! A table whose rows are written by what keeps it (`typed::kept`) refuses
//! a row added, changed or taken away by anybody else, from every door
//! (the record routes as a person, with a key, with an agent's scopes), in
//! a sentence that names what keeps it and what to do instead; the
//! pipeline or blueprint that keeps it goes on writing it; what is said on
//! a row is taken; a row is mended by hand only with `?override=true`, by
//! somebody who may change the table's columns, and is then theirs in its
//! stamps and its history; and a board and its releases are as they were.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::filled::{BUILDS, key as emitter, said as emit, set, shop};
use crate::held::{key, said};

/// A row of `builds`, filled by its pipeline from one event: its id.
async fn built(rig: &Rig, token: &str, name: &str, secs: u64) -> String {
    let round = emit(rig, token, "build.ran", "build.sh", json!({ "name": name, "secs": secs })).await;
    let diff = &round["outputs"]["diff"];
    diff["added"][0]["id"].as_str().or(diff["changed"][0]["id"].as_str()).unwrap().to_string()
}

/// Each door that writes a row of `table`, for row `id`, and whether to say `?override=true`.
fn doors(table: &str, id: &str, over: bool) -> Vec<(Method, String, Option<Value>)> {
    let more = if over { "?override=true" } else { "" };
    vec![
        (
            Method::POST,
            format!("/api/collections/shop/{table}/records{more}"),
            Some(json!({ "fields": { "name": "made up", "seconds": 1 } })),
        ),
        (Method::PATCH, format!("/api/records/{id}{more}"), Some(json!({ "fields": { "seconds": 3 } }))),
        (Method::DELETE, format!("/api/records/{id}{more}"), None),
    ]
}

/// The history of `id` once a line of it says `holding`.
async fn history(rig: &Rig, id: &str, holding: &str) -> Vec<Value> {
    rig.event("collection.history", |event| {
        event.data["record"] == id && event.data["said"].as_str().is_some_and(|said| said.contains(holding))
    })
    .await;
    rig.read(&format!("/api/records/{id}/history")).await["history"].as_array().unwrap().clone()
}

#[tokio::test]
async fn every_door_refuses_a_row_of_a_pipelines_table_written_by_hand_and_says_what_keeps_it_and_what_to_do()
{
    let rig = shop().await;
    set(&rig, BUILDS).await;
    let token = emitter(&rig, "build.ran").await;
    let id = built(&rig, &token, "cli", 201).await;
    let agent = key(&rig, kernel::principal::AGENT_SCOPES).await;
    let clerk = key(&rig, &["projects:read", "records"]).await;
    for who in [&rig.token, &agent, &clerk] {
        for (method, path, body) in doors("builds", &id, false) {
            let (status, refused) = rig.call(method.clone(), &path, Some(who), body).await;
            assert_eq!(status, StatusCode::CONFLICT, "{method} {path}: {refused}");
            let refused = said(&refused);
            for words in ["`builds` of `shop`", "the pipeline `Builds`", "emit", "--override"] {
                assert!(refused.contains(words), "{method} {path} says {words}: {refused}");
            }
        }
    }
    // Nothing of it was written, and the table has the one row.
    let row = rig.read(&format!("/api/records/{id}")).await;
    assert_eq!((&row["data"]["seconds"], &row["edited_by"]), (&json!(201), &json!("system:Builds")), "{row}");
    assert_eq!(
        rig.read("/api/collections/shop/builds/records").await["records"].as_array().unwrap().len(),
        1
    );

    // The pipeline that keeps it goes on writing it.
    assert_eq!(built(&rig, &token, "cli", 60).await, id);
    assert_eq!(rig.read(&format!("/api/records/{id}")).await["data"]["seconds"], 60);

    // What is said on a row is no write of it, from a person or an agent.
    for (who, words) in [(&rig.token, "Faster today."), (&agent, "Seen it.")] {
        let at = format!("/api/records/{id}/comments");
        let (status, answer) = rig.call(Method::POST, &at, Some(who), Some(json!({ "body": words }))).await;
        assert_eq!(status, StatusCode::OK, "{answer}");
    }
    history(&rig, &id, "Seen it.").await;

    // An agent, or a key that writes records and no more, does not mend one either.
    for who in [&agent, &clerk] {
        for (method, path, body) in doors("builds", &id, true) {
            let (status, refused) = rig.call(method.clone(), &path, Some(who), body).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{method} {path}: {refused}");
            assert!(said(&refused).contains("changing the table's columns (`columns`)"), "{refused}");
        }
    }
}

#[tokio::test]
async fn a_row_mended_by_hand_over_its_pipeline_is_whoever_mended_it_in_its_stamps_and_its_history() {
    let rig = shop().await;
    set(&rig, BUILDS).await;
    let token = emitter(&rig, "build.ran").await;
    let id = built(&rig, &token, "cli", 201).await;
    let me = rig.read("/api/me").await["actor"].as_str().unwrap().to_string();

    let mut changes = rig.follow("record.updated");
    let at = format!("/api/records/{id}?override=true");
    let (status, mended) =
        rig.call(Method::PATCH, &at, Some(&rig.token), Some(json!({ "fields": { "seconds": 210 } }))).await;
    assert_eq!(status, StatusCode::OK, "{mended}");
    assert_eq!((&mended["data"]["seconds"], &mended["edited_by"]), (&json!(210), &json!(me)), "{mended}");
    assert_eq!(mended["created_by"], "system:Builds", "who made it stays: {mended}");
    let change = changes.next().await.unwrap();
    assert_eq!(
        (&change.data["mended"], &change.source.actor),
        (&json!(true), &Some(me.clone())),
        "{:?}",
        change
    );
    let lines = history(&rig, &id, "by hand").await;
    let line = lines.last().unwrap();
    assert_eq!(line["who"], "Ada", "{line}");
    assert!(line["said"].as_str().unwrap().ends_with(" · by hand, over what keeps it"), "{line}");
    assert!(line["said"].as_str().unwrap().starts_with("Ada "), "{line}");

    // Added by hand, it is theirs from the start.
    let at = "/api/collections/shop/builds/records?override=true";
    let body = json!({ "fields": { "name": "docs", "seconds": 12 } });
    let (status, added) = rig.call(Method::POST, at, Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{added}");
    assert_eq!(added["created_by"], me.as_str(), "{added}");
    let added = added["id"].as_str().unwrap().to_string();

    // Taken away to the Trash by hand; given back only by somebody who may mend it.
    let at = format!("/api/records/{added}?override=true");
    let (status, gone) = rig.call(Method::DELETE, &at, Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    let trash = gone["trash"].as_str().expect("it went into the Trash").to_string();
    let removed = rig.event("record.removed", |event| event.data["id"] == added.as_str()).await;
    assert_eq!(removed.data["mended"], true, "{:?}", removed.data);
    let clerk = key(&rig, &["projects:read", "records"]).await;
    let back = format!("/api/trash/{trash}/restore");
    let (status, refused) = rig.call(Method::POST, &back, Some(&clerk), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let (status, restored) = rig.call(Method::POST, &back, Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{restored}");
    assert_eq!(rig.read(&format!("/api/records/{added}")).await["data"]["name"], "docs");
}

/// A blueprint that keeps a table, and another that writes into it.
const KEEPER: &str = "blueprint: keeper
steps:
  runs:
    do: collection.ensure
    with:
      name: runs
      by_hand: false
      fields:
        title: { type: text, required: true }
  run:
    do: record.add
    with: { collection: runs, fields: { title: first } }
";

const AGAIN: &str = "blueprint: keeper
steps:
  run:
    do: record.add
    with: { collection: runs, fields: { title: again } }
";

const OTHER: &str = "blueprint: other
steps:
  run:
    do: record.add
    with: { collection: runs, fields: { title: second } }
";

#[tokio::test]
async fn the_blueprint_that_keeps_a_table_writes_its_rows_and_another_blueprint_is_refused_naming_the_keeper()
{
    let rig = shop().await;
    // Another instance of the same blueprint writes too, though it is not the one that declared the table.
    for (key, source) in [("keeper", KEEPER), ("again", AGAIN)] {
        let asked = json!({ "source": source, "project": "shop", "key": key, "wait": true });
        let applied = rig.send("/api/apply", asked).await;
        assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    }
    let rows = rig.read("/api/collections/shop/runs/records").await;
    assert_eq!(rows["records"].as_array().unwrap().len(), 2, "{rows}");
    let applied = rig.send("/api/apply", json!({ "source": OTHER, "project": "shop", "wait": true })).await;
    let finished = &applied["finished"];
    assert_ne!(finished["status"], "ok", "{applied}");
    let why = finished.to_string();
    for words in ["the blueprint `keeper`", "which `other` is not"] {
        assert!(why.contains(words), "{words}: {why}");
    }
    let rows = rig.read("/api/collections/shop/runs/records").await;
    assert!(rows["records"].as_array().unwrap().iter().all(|row| row["data"]["title"] != "second"), "{rows}");
}

#[tokio::test]
async fn a_board_its_releases_and_a_table_people_write_are_written_by_hand_as_before() {
    let rig = shop().await;
    let board = json!({ "blueprint": "std/board", "project": "shop", "params": { "columns": ["todo", "done"] }, "wait": true });
    assert_eq!(rig.send("/api/apply", board).await["finished"]["status"], "ok");
    let card = rig.send("/api/board/shop/items", json!({ "title": "Write the README" })).await;
    let card = card["id"].as_str().unwrap().to_string();
    let (status, moved) = rig
        .call(
            Method::PATCH,
            &format!("/api/board/items/{card}"),
            Some(&rig.token),
            Some(json!({ "title": "Write it" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{moved}");
    let release =
        rig.send("/api/collections/shop/releases/records", json!({ "fields": { "title": "0.3.0" } })).await;
    let release = release["id"].as_str().unwrap().to_string();
    let (status, changed) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{release}"),
            Some(&rig.token),
            Some(json!({ "fields": { "tag": "v0.3.0" } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    let (status, gone) =
        rig.call(Method::DELETE, &format!("/api/records/{release}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
}
