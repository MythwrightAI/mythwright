//! A page's layout blocks listed by their ids (card 1221, `GET /api/pages/{id}/blocks`): each with its id where it
//! says one, its kind, its first words and the block it is inside; the same block by its id as the page is written
//! again round it and in it; and read only as the page may be.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

const BODY: &str = "# A shop\n\n```section\nid: hero\nbackground: color.surface-raised\n# Who we are\n```\n\n\
                    ````columns\n## Fast\n---\n## Cheap\n```button\nid: start\ntext: Start\nto: /pricing\n```\n````\n";

async fn blocks(rig: &Rig, page: &str) -> Vec<Value> {
    rig.read(&format!("/api/pages/{page}/blocks")).await["blocks"].as_array().unwrap().clone()
}

/// What each block is said to be, its id first.
fn said(blocks: &[Value]) -> Vec<(Value, Value, Value, Value)> {
    blocks
        .iter()
        .map(|one| (one["id"].clone(), one["kind"].clone(), one["words"].clone(), one["in"].clone()))
        .collect()
}

#[tokio::test]
async fn a_pages_layout_blocks_are_listed_with_their_ids_and_keep_them_as_the_page_is_written_again() {
    let rig = Rig::owned(Rig::with("api-blockids", |_, _| {}).await).await;
    let page = rig.send("/api/pages", json!({ "title": "Shop", "body": BODY })).await;
    let page = page["id"].as_str().unwrap().to_string();
    assert_eq!(
        said(&blocks(&rig, &page).await),
        [
            (json!("hero"), json!("section"), json!("Who we are"), Value::Null),
            (Value::Null, json!("columns"), json!("Fast"), Value::Null),
            (json!("start"), json!("button"), json!("Start"), json!(1)),
        ]
    );
    // As an agent writes it again: a block put above the others, the hero's words changed, the button's too.
    let again = BODY
        .replace("# A shop\n", "# A shop\n\n```section\nA new band.\n```\n")
        .replace("# Who we are", "# What we sell")
        .replace("text: Start", "text: Begin");
    let (status, changed) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{page}"),
            Some(&rig.token),
            Some(json!({ "fields": { "body": again } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    let now = blocks(&rig, &page).await;
    let hero = now.iter().find(|one| one["id"] == "hero").unwrap();
    assert_eq!((&hero["kind"], &hero["words"]), (&json!("section"), &json!("What we sell")));
    let start = now.iter().find(|one| one["id"] == "start").unwrap();
    assert_eq!(
        (&start["words"], &now[start["in"].as_u64().unwrap() as usize]["kind"]),
        (&json!("Begin"), &json!("columns"))
    );
    assert_eq!(now[0]["id"], Value::Null, "the new block says no id until something names it");
    // A block copied whole with its id leaves the id the first's.
    let copied = format!("{again}\n```section\nid: hero\nA copy.\n```\n");
    rig.call(
        Method::PATCH,
        &format!("/api/records/{page}"),
        Some(&rig.token),
        Some(json!({ "fields": { "body": copied } })),
    )
    .await;
    let last = blocks(&rig, &page).await.last().unwrap().clone();
    assert_eq!((&last["id"], &last["again"]), (&json!("hero"), &json!(true)));
}

#[tokio::test]
async fn a_pages_blocks_are_read_only_by_whoever_may_read_the_page() {
    let rig = Rig::owned(Rig::with("api-blockids-read", |_, _| {}).await).await;
    let page = rig.send("/api/pages", json!({ "title": "Shop", "body": BODY })).await;
    let page = page["id"].as_str().unwrap().to_string();
    let narrow = rig.send("/api/credentials", json!({ "name": "narrow", "scopes": ["board:read"] })).await;
    let token = narrow["token"].as_str().unwrap();
    let (status, said) = rig.call(Method::GET, &format!("/api/pages/{page}/blocks"), Some(token), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{said}");
    let reader = rig.send("/api/credentials", json!({ "name": "reader", "scopes": ["records:read"] })).await;
    let (status, said) =
        rig.call(Method::GET, &format!("/api/pages/{page}/blocks"), reader["token"].as_str(), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    assert_eq!(said["blocks"].as_array().unwrap().len(), 3);
    let (status, _) = rig.call(Method::GET, "/api/pages/@-topics-999/blocks", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
