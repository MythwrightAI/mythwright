//! The leak suite (decision 0008, §7): Grace is given the project `a` of the workspace `home` alone, and `b`, beside
//! it, holds a card and a page placed in it, each saying a word nothing of `a` says. Every route that hands out what a
//! project holds, as `classified.rs` classifies it, is asked of `b`'s as Grace, by every way its path can be filled
//! from what `b` holds: none answers with the word. And the lists and the search that hand out what is everywhere.

use reqwest::{Method, StatusCode};
use serde_json::json;

use crate::Rig;
use crate::classified::{Held, held};

/// What nothing of `a`, and everything of `b`, says.
const WORD: &str = "Zanzibar";

/// `b`'s card and page, each saying the word: their ids.
async fn kept_in_b(rig: &Rig) -> (String, String) {
    let card = rig.send("/api/board/b/items", json!({ "title": format!("{WORD} shipping") })).await;
    let card = card["id"].as_str().or(card["item"]["id"].as_str()).unwrap().to_string();
    let page = rig
        .send(
            "/api/pages",
            json!({ "title": format!("{WORD} plans"), "body": format!("The {WORD} run."), "project": "b" }),
        )
        .await;
    let page = page["id"].as_str().or(page["topic"]["id"].as_str()).unwrap().to_string();
    (card, page)
}

/// Each way a route's path is filled from what `b` holds, or none where something in it is not known here.
fn filled(path: &str, card: &str, page: &str) -> Vec<String> {
    let parts: Vec<&str> = path.split('/').collect();
    let mut ways = vec![String::new()];
    for (at, part) in parts.iter().enumerate() {
        let before = if at > 0 { parts[at - 1] } else { "" };
        let with: Vec<&str> = match *part {
            "{project}" => vec!["b"],
            "{id}" if before == "projects" => vec!["b"],
            "{id}" if before == "records" || before == "items" => vec![card],
            "{id}" if before == "pages" => vec![page],
            "{name}" if before == "{project}" => vec!["board"],
            part if part.starts_with('{') => return Vec::new(),
            part => vec![part],
        };
        ways = ways.iter().flat_map(|way| with.iter().map(move |one| format!("{way}/{one}"))).collect();
    }
    ways.into_iter().map(|way| way.trim_start_matches('/').to_string()).map(|way| format!("/{way}")).collect()
}

#[tokio::test]
async fn nothing_of_a_project_not_opened_is_handed_out_by_any_route_that_hands_out_rows() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let (card, page) = kept_in_b(&rig).await;
    rig.node().app.studio.search.catch_up().await.unwrap();
    // The owner reads the word where it is, so that a route not answering it to Grace is not answering it to anybody.
    assert!(rig.read(&format!("/api/records/{card}")).await.to_string().contains(WORD));

    let mut asked = 0;
    for route in crate::routed::served() {
        let Some((method, path)) = route.split_once(' ') else { continue };
        if method != "GET" {
            continue;
        }
        let hands_out = match held(&route) {
            Some(Held::Layered) => true,
            Some(Held::Door(door)) => ["D2", "D5", "D8"].iter().any(|one| door.contains(one)),
            _ => false,
        };
        if !hands_out {
            continue;
        }
        for path in filled(path, &card, &page) {
            let (status, said) = rig.call(Method::GET, &path, Some(&grace), None).await;
            assert!(
                !said.to_string().contains(WORD),
                "{path} answered Grace with what `b` holds ({status}): {said}"
            );
            asked += 1;
        }
    }
    assert!(asked >= 60, "the routes that hand out rows are asked, each as its path is filled: {asked}");

    // And what hands out everything: the pages, the factory's pages' rows, a page asked for, and the search.
    for path in [
        "/api/pages".to_string(),
        "/api/collections/@/topics/rows".to_string(),
        "/api/collections/@/topics/records".to_string(),
        "/api/collections/@/topics/rows/counted".to_string(),
        format!("/api/pages/{page}"),
        format!("/api/search?q={WORD}"),
        format!("/api/search?q={WORD}%20kind:topic"),
        format!("/api/search?q={WORD}%20kind:card"),
    ] {
        let (status, said) = rig.call(Method::GET, &path, Some(&grace), None).await;
        assert!(
            !said.to_string().contains(WORD),
            "{path} answered Grace with what `b` holds ({status}): {said}"
        );
    }
    let (status, _) = rig.call(Method::GET, &format!("/api/pages/{page}"), Some(&grace), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "a page of `b` is not there for her");
    let (status, _) = rig.call(Method::GET, &format!("/api/records/{card}"), Some(&grace), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "nor a card of `b`");
    let found = rig.read(&format!("/api/search?q={WORD}")).await;
    assert!(found.to_string().contains(WORD), "the owner finds it: {found}");
}
