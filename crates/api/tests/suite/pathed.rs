//! A card's path (`GET /api/board/items/{id}/path`): where it has been,
//! read from its history as the fleet that ships worked it, sent back once
//! and passed, and where a card that has gone nowhere yet is expected to
//! go, from the board's rules and its own policy, with what is tried over
//! that seen before anything is changed. Read by whoever may read the
//! board, and by nobody else.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::fleets::add;
use crate::lanes::{history, move_card, moved};
use crate::spent::{factory, sends_back};

/// Each step ahead as a short line: what it follows, by what, where, what
/// kind, what is said.
fn ahead(path: &Value) -> Vec<String> {
    path["expected"]
        .as_array()
        .unwrap()
        .iter()
        .map(|step| {
            format!(
                "{}<-{} {}: {} {} ({})",
                step["id"].as_str().unwrap(),
                step["after"].as_str().unwrap(),
                step["on"].as_str().unwrap(),
                step["column"].as_str().unwrap(),
                step["kind"].as_str().unwrap(),
                step["says"].as_str().unwrap()
            )
        })
        .collect()
}

#[tokio::test]
async fn a_card_sent_back_once_and_passed_has_been_each_column_with_who_held_it_and_how_it_left() {
    let (rig, at) = factory().await;
    sends_back(&at);
    let id = add(&rig, "Add a cart", &[]).await;
    let fresh = rig.read(&format!("/api/board/items/{id}/path")).await;
    // Not yet anywhere a rule takes it from: a person moves it on, then the rules take it the whole way.
    assert_eq!(
        ahead(&fresh),
        [
            "e1<-now next: draft person (waits for a person to move it on)",
            "e2<-e1 person: ready wait (waits its turn)",
            "e3<-e2 next: doing work (worked by a worker)",
            "e4<-e3 asks: doing asks (asks in the channel at once, naming its lead)",
            "e5<-e3 pass: review review (1 reviewer looks it over, 1 to pass)",
            "e6<-e5 fail: doing work (sent back to Doing, worked again)",
            "e7<-e5 pass: done end (finished)",
        ],
        "{fresh:#}"
    );
    assert_eq!(fresh["past"].as_array().unwrap().len(), 1);
    assert_eq!((&fresh["past"][0]["column"], &fresh["past"][0]["now"]), (&json!("draft"), &json!(true)));
    // Seats tried over it that its role cannot fill: it would wait for a person, and nothing is changed.
    let tried = rig.read(&format!("/api/board/items/{id}/path?seats=2")).await;
    assert_eq!(
        ahead(&tried)[4],
        "e5<-e3 pass: review person (waits for a person: 2 seats, and the role has 1 reviewer)"
    );
    assert_eq!(tried["tried"], json!({ "seats": "2" }));
    let card = rig.read(&format!("/api/records/{id}")).await;
    assert!(card["data"]["seats"].is_null(), "trying changes nothing: {card}");

    move_card(&rig, &id, "ready", None).await;
    let taken = moved(&rig, &id, "doing", 0).await;
    let back = moved(&rig, &id, "doing", taken).await;
    std::fs::remove_file(at.join("sends-back")).unwrap();
    moved(&rig, &id, "done", back).await;
    let done = format!(
        "Shop conductor moved it from review to done, saying: approved by shop-reviewer-1; lane/{id} was merged"
    );
    history(&rig, &id, &done).await;

    let path = rig.read(&format!("/api/board/items/{id}/path")).await;
    let stays: Vec<(String, String, String, Value, u64)> = path["past"]
        .as_array()
        .unwrap()
        .iter()
        .map(|stay| {
            let text = |key: &str| stay[key].as_str().unwrap().to_string();
            (text("column"), text("came"), text("went"), stay["who"].clone(), stay["round"].as_u64().unwrap())
        })
        .collect();
    let worker = json!(["shop-worker-1"]);
    let reviewer = json!(["shop-reviewer-1"]);
    assert_eq!(
        stays,
        [
            ("draft".into(), "added".into(), "moved".into(), json!([]), 0),
            ("ready".into(), "on".into(), "moved".into(), json!([]), 0),
            ("doing".into(), "on".into(), "moved".into(), worker.clone(), 1),
            ("review".into(), "on".into(), "back".into(), reviewer.clone(), 1),
            ("doing".into(), "back".into(), "moved".into(), worker, 2),
            ("review".into(), "on".into(), "passed".into(), reviewer, 2),
            ("done".into(), "on".into(), "".into(), json!([]), 0),
        ],
        "{path:#}"
    );
    let sent = &path["past"][3];
    assert!(sent["words"].as_str().unwrap().contains("The total is wrong."), "{sent}");
    assert!(sent["until"].as_i64().unwrap() >= sent["since"].as_i64().unwrap());
    // Each stay's round is the round of what it cost, as the cost lays them out.
    let cost = rig.read(&format!("/api/board/items/{id}/cost")).await;
    assert_eq!(cost["rounds"].as_array().unwrap().len(), 2);
    // Each turn of its cost is said on the stay it was taken in, as the cost lays a turn out.
    let turns = |stay: &Value| -> Vec<String> {
        let turns = stay["turns"].as_array().unwrap().iter();
        turns
            .map(|turn| format!("{}:{}", turn["agent"].as_str().unwrap(), turn["does"].as_str().unwrap()))
            .collect()
    };
    assert_eq!(turns(&path["past"][2]), ["shop-worker-1:works"], "{path:#}");
    assert_eq!(turns(&path["past"][3]), ["shop-reviewer-1:looks"]);
    assert!(turns(&path["past"][0]).is_empty() && turns(&path["past"][6]).is_empty());
    let ids = |all: &Value, key: &str| -> Vec<Value> {
        let lists = all.as_array().unwrap().iter().flat_map(|one| one[key].as_array().unwrap().iter());
        lists.map(|turn| turn["id"].clone()).collect()
    };
    assert_eq!(ids(&path["past"], "turns"), ids(&cost["rounds"], "turns"), "every turn of its rounds, once");
    assert_eq!(path["past"][6]["now"], true);
    assert_eq!(path["expected"], json!([]), "nothing is ahead of a finished card");
}

#[tokio::test]
async fn a_cards_path_is_read_by_whoever_may_read_the_board_and_tries_nothing_but_how_it_is_worked() {
    let (rig, _) = factory().await;
    let id = add(&rig, "Add a cart", &[]).await;
    let path = format!("/api/board/items/{id}/path");
    let reads = crate::held::key(&rig, &["board:read"]).await;
    let (status, told) = rig.call(Method::GET, &path, Some(&reads), None).await;
    assert_eq!((status, &told["card"]), (StatusCode::OK, &json!(id)), "{told}");
    let less = crate::held::key(&rig, &["projects:read", "records:read", "agents:read"]).await;
    let (status, refused) = rig.call(Method::GET, &path, Some(&less), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(crate::held::said(&refused).contains("board:read"), "{refused}");
    let (status, refused) = rig.call(Method::GET, &format!("{path}?title=Other"), Some(&reads), None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(crate::held::said(&refused).contains("`title` is not tried"), "{refused}");
    let (status, missing) = rig.call(Method::GET, "/api/board/items/shop-99/path", Some(&reads), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{missing}");
}
