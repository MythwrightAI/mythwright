//! The leak suite (decision 0012, §7): Grace is given the project `a` of the workspace `home` alone, and `b`, beside
//! it, holds a card and a page placed in it, each saying a word nothing of `a` says. Every route that hands out what a
//! project holds, as `classified.rs` classifies it, is asked of `b`'s as Grace, by every way its path can be filled
//! from what `b` holds: none answers with the word. And the lists and the search that hand out what is everywhere. And
//! a row named in a body or a query, which no path says (card 1849).

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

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

/// A page made as the owner makes one: its id.
async fn page(rig: &Rig, said: Value) -> String {
    let made = rig.send("/api/pages", said).await;
    made["id"].as_str().or(made["topic"]["id"].as_str()).unwrap().to_string()
}

/// How often a row was said so far to be changed, taken away or put in the Trash by `actor`.
async fn done(rig: &Rig, actor: &str) -> usize {
    let topics = "record.updated,record.removed,topic.revised,trash.put".to_string();
    let said = rig.said(journal::EventQuery { topics, limit: 10_000, ..Default::default() }).await;
    said.iter().filter(|event| event.source.actor.as_deref() == Some(actor)).count()
}

#[tokio::test]
async fn a_row_of_a_place_not_opened_named_in_a_body_or_a_query_is_answered_as_one_nobody_has() {
    let rig = Rig::new().await;
    let person = crate::following::grace(&rig).await;
    let grace = person.token.clone();
    let plans = format!("{WORD} plans");
    let of_b = page(&rig, json!({ "title": plans, "body": WORD, "project": "b" })).await;
    let under = page(&rig, json!({ "title": format!("{WORD} costs"), "under": of_b })).await;
    let of_lab = page(&rig, json!({ "title": format!("{WORD} lab"), "workspace": "lab" })).await;
    let hers = [
        page(&rig, json!({ "title": "Sheds", "project": "a" })).await,
        page(&rig, json!({ "title": "Gates", "project": "a" })).await,
    ];
    // An agent of `b` named on a card of `a`: it may not read it and is not asked, and the row is held to `b` too.
    let card = rig.send("/api/board/a/items", json!({ "title": "Sell mugs" })).await;
    let card = card["id"].as_str().unwrap().to_string();
    let words = format!("@builder-b the {WORD} numbers?");
    rig.send(&format!("/api/records/{card}/comments"), json!({ "body": words })).await;
    let ask = crate::agentrequests::row_at(&rig, "not-asked", |row| row["words"] == words.as_str()).await;
    let ask = ask["id"].as_str().unwrap().to_string();

    for (table, id) in [("topics", &of_b), ("topics", &under), ("topics", &of_lab), ("agent-requests", &ask)]
    {
        let nobodys = format!("@-{table}-99999");
        let rows = format!("/api/collections/@/{table}/rows");
        // About it, by its id and by its number.
        let number = id.rsplit_once('-').unwrap().1;
        for (said, missing) in [(id.as_str(), nobodys.as_str()), (number, "99999")] {
            let mut answers = Vec::new();
            for one in [said, missing] {
                let path = format!("{rows}?around={one}");
                let (status, answer) = rig.call(Method::GET, &path, Some(&grace), None).await;
                assert_eq!(status, StatusCode::NOT_FOUND, "{path}: {answer}");
                answers.push(answer.to_string().replace(&format!("`{one}`"), "`it`"));
            }
            assert_eq!(answers[0], answers[1]);
        }
        // Named among others.
        let path = format!("{rows}?ids={id},{nobodys}");
        let (status, named) = rig.call(Method::GET, &path, Some(&grace), None).await;
        assert_eq!(status, StatusCode::OK, "{named}");
        let nothing = |id: &str| json!({ "id": id, "in": false, "row": null });
        assert_eq!(named["rows"], json!([nothing(id), nothing(&nobodys)]));
        // Set and removed, alone and between two pages of her own.
        let batch = format!("/api/collections/@/{table}/records/batch");
        for doing in [json!({ "fields": { "status": "answered" } }), json!({ "remove": true })] {
            for among in [false, true] {
                let mut answers = Vec::new();
                for one in [id.as_str(), nobodys.as_str()] {
                    let mut body = doing.clone();
                    body["ids"] = if among { json!([hers[0], one, hers[1]]) } else { json!([one]) };
                    let (status, answer) = rig.call(Method::POST, &batch, Some(&grace), Some(body)).await;
                    assert_eq!(status, StatusCode::NOT_FOUND, "{batch} of {one}: {answer}");
                    answers.push(answer.to_string().replace(&format!("{one} "), "it "));
                }
                assert_eq!(answers[0], answers[1]);
            }
        }
    }
    assert_eq!(done(&rig, &person.actor).await, 0, "nothing was done to any of them");
    for id in [&of_b, &under, &of_lab, &hers[0], &hers[1]] {
        assert_eq!(rig.read(&format!("/api/records/{id}")).await["id"], id.as_str());
    }

    // Her own two, by the same two routes, as ever; and the owner is handed a page of `b`.
    let rows = "/api/collections/@/topics/rows";
    let path = format!("{rows}?around={}", hers[0]);
    let (status, about) = rig.call(Method::GET, &path, Some(&grace), None).await;
    assert_eq!(status, StatusCode::OK, "{about}");
    assert_eq!(about["around"]["row"]["data"]["title"], "Sheds", "{about}");
    let about = rig.read(&format!("{rows}?around={of_b}")).await;
    assert_eq!(about["around"]["row"]["data"]["title"], plans.as_str(), "{about}");
    let batch = "/api/collections/@/topics/records/batch";
    let body = json!({ "ids": hers, "remove": true });
    let (status, gone) = rig.call(Method::POST, batch, Some(&grace), Some(body)).await;
    assert_eq!((status, &gone["removed"]), (StatusCode::OK, &json!(2)), "{gone}");
    assert!(done(&rig, &person.actor).await >= 2, "what she does is said as hers");
    // The owner takes a page of `b` away, and the page under it goes with it.
    rig.send(batch, json!({ "ids": [of_b], "remove": true })).await;
    let (status, _) = rig.get(&format!("/api/records/{under}")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
