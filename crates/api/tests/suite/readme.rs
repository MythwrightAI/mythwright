//! What the README's examples write out of blueprints is what the program
//! takes, and does what they say it does.
//!
//! The examples were the README's own until it was cut to what a newcomer
//! needs; they are `docs/blueprints-by-example.md` now, which the README
//! sends people to, and its blueprints are what they copy. So every block
//! of it that is a blueprint (a block of JavaScript that says its meta) is
//! read out of it as it stands and loaded, answering its own cases, as one
//! of the factory's own would be; and those that change the board are
//! started and played as the page says they are, so that one that comes to
//! do something else fails here, saying which.

use reqwest::{Method, StatusCode};
use serde_json::json;

use crate::{Rig, soon};

/// The README's examples as they stand (`docs/blueprints-by-example.md`).
fn readme() -> String {
    let page = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/blueprints-by-example.md");
    std::fs::read_to_string(page).unwrap()
}

/// Every blueprint the README writes out, by the name its meta says, as written.
fn written() -> Vec<(String, String)> {
    let text = readme();
    let mut found = Vec::new();
    for block in text.split("```js\n").skip(1) {
        let block = block.split("```").next().unwrap();
        if let Some(named) = block.strip_prefix("var meta = {\n  name: \"") {
            found.push((named.split('"').next().unwrap().to_string(), block.to_string()));
        }
    }
    found
}

/// The one the README writes out under `name`.
fn text_of(name: &str) -> String {
    let found = written().into_iter().find(|(called, _)| called == name);
    found.unwrap_or_else(|| panic!("the README no longer writes out `{name}`")).1
}

/// Loads `source` as one of the factory's own and starts it for
/// `project`, waiting for what it decides as it starts.
async fn applied(rig: &Rig, source: &str, project: &str) {
    let loaded = rig.send("/api/blueprints", json!({ "source": source, "file": "readme.js" })).await;
    let name = loaded["name"].as_str().unwrap();
    let body = json!({ "blueprint": name, "project": project, "wait": true });
    let applied = rig.send("/api/apply", body).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
}

/// The channel called `name`: its id.
async fn channel(rig: &Rig, name: &str) -> String {
    let made = rig.send("/api/channels", json!({ "name": name, "project": name })).await;
    made["id"].as_str().unwrap().to_string()
}

/// What was said in a channel, the words alone.
async fn said_in(rig: &Rig, id: &str) -> Vec<String> {
    let said = rig.read(&format!("/api/channels/{id}/messages")).await;
    let messages = said["messages"].as_array().cloned().unwrap_or_default();
    messages.iter().map(|message| message["body"].as_str().unwrap_or_default().to_string()).collect()
}

#[test]
fn every_blueprint_the_readme_writes_out_loads_as_it_is_written() {
    let all = written();
    let names: Vec<&str> = all.iter().map(|(name, _)| name.as_str()).collect();
    for wanted in ["greeter", "writing", "orders", "nudge"] {
        assert!(names.contains(&wanted), "the README no longer writes out `{wanted}`: it writes {names:?}");
    }
    for (name, source) in &all {
        let loaded = modules::script(source, modules::script::FUEL)
            .unwrap_or_else(|why| panic!("the README's `{name}` does not load: {why}"));
        assert_eq!(&loaded.meta().name, name);
    }
}

#[tokio::test]
async fn a_board_of_ones_own_has_the_columns_its_blueprint_gives_it_and_a_card_moves_through_them() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "blog", "set_up": false })).await;

    applied(&rig, &text_of("writing"), "blog").await;
    let card = rig.send("/api/board/blog/items", json!({ "title": "A post about the launch" })).await;
    let id = card["id"].as_str().unwrap();
    let (status, moved) = rig
        .call(
            Method::PATCH,
            &format!("/api/board/items/{id}"),
            Some(&rig.token),
            Some(json!({ "status": "drafting" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{moved}");

    let board = rig.read("/api/board/blog").await;
    assert_eq!(board["columns"], json!(["ideas", "drafting", "editing", "published"]), "{board}");
    assert_eq!(board["items"][0]["status"], "drafting", "{board}");
    assert_eq!(card["status"], "ideas", "a card begins in the first column: {card}");
}

#[tokio::test]
async fn an_event_of_ones_own_said_with_a_key_for_that_topic_puts_a_card_on_the_board_and_says_so() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "shop", "set_up": false })).await;
    rig.board("shop").await;
    // The fleet makes the project's channel; here it is made by hand.
    let floor = channel(&rig, "shop").await;
    applied(&rig, &text_of("orders"), "shop").await;

    // A key that may say that one topic, and nothing else.
    let made =
        rig.send("/api/credentials", json!({ "name": "payments", "scopes": ["emit:shop.paid"] })).await;
    let key = made["token"].as_str().unwrap();
    let paid = json!({ "order": "o-17" });
    let (status, said) = rig.call(Method::POST, "/api/emit/shop.paid", Some(key), Some(paid)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let (status, refused) =
        rig.call(Method::POST, "/api/emit/shop.refunded", Some(key), Some(json!({ "order": "o-17" }))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");

    let card = soon("a card for the order paid", async {
        loop {
            let board = rig.read("/api/board/shop").await;
            if let Some(card) = board["items"].as_array().and_then(|items| items.first()).cloned() {
                return card;
            }
            tokio::task::yield_now().await;
        }
    })
    .await;
    assert_eq!(card["title"], "Pack order o-17", "{card}");
    let id = card["id"].as_str().unwrap().to_string();
    let told = soon("the order said in the channel", async {
        loop {
            let said = said_in(&rig, &floor).await;
            if let Some(told) = said.into_iter().find(|body| body.starts_with("Order")) {
                return told;
            }
            tokio::task::yield_now().await;
        }
    })
    .await;
    assert_eq!(told, format!("Order o-17 is paid: {id} is to pack it."));
}
