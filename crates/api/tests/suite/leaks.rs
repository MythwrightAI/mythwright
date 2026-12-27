//! The leak suite (decision 0012, §7): Grace is given the project `a` of the workspace `home` alone, and `b`, beside
//! it, holds a card and a page placed in it, each saying a word nothing of `a` says. Every route that hands out what a
//! project holds, as `classified.rs` classifies it, is asked of `b`'s as Grace, by every way its path can be filled
//! from what `b` holds: none answers with the word. And the lists and the search that hand out what is everywhere.

use reqwest::{Method, StatusCode};
use serde_json::json;

use crate::Rig;
use crate::classified::{Held, held};

/// What nothing of `a`, and everything of `b`, says.
const WORD: &str = "Zanzibar";

/// `b`'s card and page, each saying the word, and a channel of `b` and one of `lab`, each with the word said in it, and
/// once of Grace by her handle: the card's and the page's ids.
async fn kept_in_b(rig: &Rig) -> (String, String) {
    for (name, belongs) in
        [("b-talk", json!({ "project": "b" })), ("lab-talk", json!({ "workspace": "lab" }))]
    {
        let mut made = json!({ "name": name });
        made.as_object_mut().unwrap().extend(belongs.as_object().unwrap().clone());
        rig.send("/api/channels", made).await;
        rig.send(
            &format!("/api/channels/{name}/messages"),
            json!({ "body": format!("@grace the {WORD} numbers") }),
        )
        .await;
    }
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
            "{id}" if before == "channels" => vec!["b-talk", "lab-talk"],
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
    let person = crate::following::grace(&rig).await;
    crate::following::membership(&rig, &person, "b", Method::PUT).await;
    let grace = person.token.clone();
    let body = json!({"kind":"project","thing":"b"});
    let (status, follow) = rig.call(Method::POST, "/api/following", Some(&grace), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{follow}");
    let (card, page) = kept_in_b(&rig).await;
    let (status, before) = rig.call(Method::GET, "/api/inbox", Some(&grace), None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(before.to_string().contains(WORD), "{before}");
    crate::following::membership(&rig, &person, "b", Method::DELETE).await;
    // Something of `b` deleted, in the Trash.
    let gone = rig.send("/api/board/b/items", json!({ "title": format!("{WORD} old crates") })).await;
    let gone = gone["id"].as_str().or(gone["item"]["id"].as_str()).unwrap().to_string();
    let (status, _) =
        rig.call(Method::DELETE, &format!("/api/board/items/{gone}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK);
    rig.node().app.studio.search.catch_up().await.unwrap();
    // The owner reads the word where it is, so that a route not answering it to Grace is not answering it to anybody.
    assert!(rig.read(&format!("/api/records/{card}")).await.to_string().contains(WORD));
    assert!(rig.read("/api/channels/b-talk/messages").await.to_string().contains(WORD));
    assert!(rig.read("/api/channels/lab-talk/messages").await.to_string().contains(WORD));
    assert!(rig.read("/api/trash").await.to_string().contains(WORD), "the owner finds what was deleted");

    let mut asked = 0;
    for route in crate::routed::served() {
        let Some((method, path)) = route.split_once(' ') else { continue };
        if method != "GET" {
            continue;
        }
        let hands_out = match held(&route) {
            Some(Held::Layered) => true,
            Some(Held::Door(door)) => {
                ["D2", "D4", "D5", "D8", "D9", "D10", "D11"].iter().any(|one| door.contains(one))
            }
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
        "/api/pages?words=off".to_string(),
        "/api/collections/@/topics/rows".to_string(),
        "/api/collections/@/topics/records".to_string(),
        "/api/collections/@/topics/rows/counted".to_string(),
        format!("/api/pages/{page}"),
        format!("/api/search?q={WORD}"),
        format!("/api/search?q={WORD}%20kind:topic"),
        format!("/api/search?q={WORD}%20kind:card"),
        format!("/api/search?q={WORD}%20kind:message"),
        "/api/channels".to_string(),
        "/api/workspaces".to_string(),
        "/api/inbox".to_string(),
        "/api/following".to_string(),
        "/api/trash".to_string(),
    ] {
        let (status, said) = rig.call(Method::GET, &path, Some(&grace), None).await;
        if path == "/api/following" {
            assert_eq!(said["following"], json!([]), "{said}");
        }
        if matches!(path.as_str(), "/api/pages" | "/api/pages?words=off") {
            assert_eq!(status, StatusCode::OK, "{said}");
            assert!(!said["pages"].as_array().unwrap().iter().any(|row| row["id"] == page));
        }
        assert!(
            !said.to_string().contains(WORD),
            "{path} answered Grace with what `b` holds ({status}): {said}"
        );
    }
    let (status, _) = rig.call(Method::GET, &format!("/api/pages/{page}"), Some(&grace), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "a page of `b` is not there for her");
    let (status, _) = rig.call(Method::GET, &format!("/api/records/{card}"), Some(&grace), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "nor a card of `b`");
    for channel in ["b-talk", "lab-talk"] {
        let (status, _) =
            rig.call(Method::GET, &format!("/api/channels/{channel}/messages"), Some(&grace), None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{channel} is not there for her");
    }
    let found = rig.read(&format!("/api/search?q={WORD}")).await;
    assert!(found.to_string().contains(WORD), "the owner finds it: {found}");
}
