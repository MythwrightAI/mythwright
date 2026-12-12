//! A table's Analytics: everything that happened to a board's cards, a
//! window at a time, held to who, kind, card and time and followed as it
//! is written; who looked at the board and its cards, once a viewer a page
//! a half hour, as the factory and each person say; and who did what,
//! counted. Read by whoever may read the table, and of a private table by
//! nobody else.

use std::sync::Arc;

use kernel::{Clock, ManualClock};
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{Told, person};

const MINUTE: i64 = 60_000;
const HALF: i64 = 30 * MINUTE;

pub(crate) fn on(clock: &ManualClock, ms: i64) {
    clock.advance(std::time::Duration::from_millis(ms as u64));
}

/// A factory whose clock the test moves, with a project's board.
pub(crate) async fn shop(label: &str) -> (Rig, ManualClock) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::with(label, |config, _| config.clock = Some(Arc::new(moved))).await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    (rig, clock)
}

async fn as_(rig: &Rig, token: &str, method: Method, path: &str, body: Option<Value>) -> Value {
    let (status, answer) = rig.call(method, path, Some(token), body).await;
    assert_eq!(status, StatusCode::OK, "{path}: {answer}");
    answer
}

fn seqs(window: &Value) -> Vec<(String, String)> {
    let lines = window["lines"].as_array().unwrap_or_else(|| panic!("{window}"));
    lines
        .iter()
        .map(|line| (line["record"].as_str().unwrap().into(), line["kind"].as_str().unwrap().into()))
        .collect()
}

/// The records and kinds of a board's feed held as `query` says.
async fn held(rig: &Rig, query: &str) -> Vec<(String, String)> {
    seqs(&rig.read(&format!("/api/board/shop/activity?{query}")).await)
}

/// An agent of the project's that came in from outside: its token.
async fn agent(rig: &Rig, name: &str) -> String {
    let asked = json!({ "name": name, "project": "shop", "template": "helper" });
    let invited = as_(rig, &rig.token, Method::POST, "/api/agent/invite", Some(asked)).await;
    let body = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    joined["token"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn a_board_s_feed_is_every_card_s_history_newest_first_a_window_at_a_time_held_to_who_kind_card_and_when()
 {
    let (rig, clock) = shop("api-analysed-feed").await;
    let ann = person(&rig, "Ann").await;
    for title in ["Sell mugs", "Sell tea", "Sell cups"] {
        on(&clock, MINUTE);
        rig.send("/api/board/shop/items", json!({ "title": title })).await;
    }
    on(&clock, MINUTE);
    let began = clock.now_ms();
    as_(&rig, &rig.token, Method::PATCH, "/api/board/items/shop-1", Some(json!({ "status": "doing" }))).await;
    on(&clock, MINUTE);
    as_(&rig, &rig.token, Method::PATCH, "/api/board/items/shop-1", Some(json!({ "status": "done" }))).await;
    // What the board says of a card as it reaches its last column, said before the clock moves on.
    rig.event(studio::history::TOPIC, |event| event.data["topic"] == "card.finished").await;
    on(&clock, MINUTE);
    let said = json!({ "body": "Which tea?" });
    as_(&rig, &ann.token, Method::POST, "/api/records/shop-2/comments", Some(said)).await;
    on(&clock, MINUTE);
    as_(&rig, &ann.token, Method::PATCH, "/api/board/items/shop-3", Some(json!({ "labels": ["ui"] }))).await;
    // What the keeper of histories has written by now is all of it.
    rig.event(studio::history::TOPIC, |event| {
        event.data["record"] == "shop-3" && event.data["topic"] == "board.item.updated"
    })
    .await;

    let whole = rig.read("/api/board/shop/activity").await;
    let all = vec![
        ("shop-3".to_string(), "labelled".to_string()),
        ("shop-2".into(), "commented".into()),
        // What the board said of it as it came there, in its own words.
        ("shop-1".into(), "other".into()),
        ("shop-1".into(), "finished".into()),
        ("shop-1".into(), "moved".into()),
        ("shop-3".into(), "made".into()),
        ("shop-2".into(), "made".into()),
        ("shop-1".into(), "made".into()),
    ];
    assert_eq!(seqs(&whole), all, "{whole}");
    assert_eq!(whole["lines"][7]["title"], "Sell mugs");
    assert_eq!(whole["finished"], "done");
    assert_eq!(whole["lines"][1]["actor"], ann.actor.as_str());
    assert_eq!(whole["lines"][1]["who"], "Ann");

    // Read a window at a time, each going on from where the one before ended.
    let mut windows = Vec::new();
    let mut next: Option<String> = None;
    loop {
        let path = match &next {
            Some(before) => format!("/api/board/shop/activity?limit=3&before={before}"),
            None => "/api/board/shop/activity?limit=3".into(),
        };
        let window = rig.read(&path).await;
        windows.extend(seqs(&window));
        match window["next"].as_str() {
            Some(before) => next = Some(before.to_string()),
            None => break,
        }
    }
    assert_eq!(windows, all);

    assert_eq!(held(&rig, "by=Ann").await, all[..2].to_vec(), "by a person's name");
    assert_eq!(held(&rig, &format!("by={}", ann.actor)).await, all[..2].to_vec(), "by their actor");
    assert_eq!(held(&rig, "by=me").await, [&all[3..]].concat(), "by whoever asks");
    assert_eq!(held(&rig, "kind=moved").await, all[3..5].to_vec(), "a card finished was moved");
    assert_eq!(held(&rig, "kind=commented").await, all[1..2].to_vec());
    assert_eq!(
        held(&rig, "record=shop-1").await,
        all[2..5].iter().chain(&all[7..]).cloned().collect::<Vec<_>>()
    );
    assert_eq!(held(&rig, &format!("since={began}")).await, all[..5].to_vec(), "since a time");
    assert_eq!(held(&rig, "since=90s").await, all[..2].to_vec(), "since a while back");
    let (status, refused) = rig.get("/api/board/shop/activity?kind=best").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");

    // What is written from now on is told as it is: what the page follows to read again.
    on(&clock, MINUTE);
    as_(&rig, &rig.token, Method::PATCH, "/api/board/items/shop-2", Some(json!({ "status": "doing" }))).await;
    rig.event(studio::history::TOPIC, |event| {
        event.data["record"] == "shop-2" && event.data["topic"] == "board.item.moved"
    })
    .await;
    assert_eq!(
        seqs(&rig.read("/api/board/shop/activity?limit=1").await),
        vec![("shop-2".into(), "moved".into())]
    );

    // Who did what over it, counted.
    let summary = rig.read("/api/collections/shop/board/analytics").await;
    let counts = summary["counts"].as_array().unwrap();
    let of =
        |actor: &str| counts.iter().find(|count| count["actor"] == actor).cloned().unwrap_or(Value::Null);
    let me = rig.read("/api/me").await;
    let owner = of(&format!("user:{}", me["account"]["id"].as_str().unwrap_or_default()));
    assert_eq!(
        (owner["made"].as_i64(), owner["moved"].as_i64(), owner["finished"].as_i64()),
        (Some(3), Some(3), Some(1)),
        "{summary}"
    );
    let ann = of(&ann.actor);
    assert_eq!(
        (ann["commented"].as_i64(), ann["changed"].as_i64(), ann["lines"].as_i64()),
        (Some(1), Some(1), Some(2)),
        "{summary}"
    );
}

#[tokio::test]
async fn views_are_kept_once_a_viewer_a_page_a_half_hour_as_the_factory_and_each_person_say() {
    let (rig, clock) = shop("api-analysed-views").await;
    rig.send("/api/board/shop/items", json!({ "title": "Sell mugs" })).await;
    let ann = person(&rig, "Ann").await;
    let builder = agent(&rig, "builder").await;

    // At the beginning of a half hour, so that a minute later is the same one.
    on(&clock, HALF - clock.now_ms().rem_euclid(HALF) + 1000);
    rig.read("/api/board/shop").await;
    on(&clock, MINUTE);
    rig.read("/api/board/shop").await;
    as_(&rig, &builder, Method::GET, "/api/records/shop-1", None).await;
    as_(
        &rig,
        &ann.token,
        Method::POST,
        "/api/collections/shop/board/viewed",
        Some(json!({ "record": "shop-1" })),
    )
    .await;
    on(&clock, 30 * MINUTE);
    rig.read("/api/board/shop").await;
    let seen = rig.read("/api/collections/shop/board/analytics").await["views"].clone();
    let viewers: Vec<(String, i64)> = seen["viewers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (one["viewer"].as_str().unwrap().to_string(), one["views"].as_i64().unwrap()))
        .collect();
    let me = format!("user:{}", rig.read("/api/me").await["account"]["id"].as_str().unwrap());
    assert_eq!(viewers.len(), 3, "{seen}");
    assert!(viewers.contains(&(me.clone(), 2)), "once each half hour, however often: {seen}");
    assert!(
        viewers.contains(&("agent:builder".into(), 1)),
        "an agent reading a card through the API looked: {seen}"
    );
    assert!(viewers.contains(&(ann.actor.clone(), 1)), "{seen}");
    assert_eq!(seen["viewers"][0]["viewer"], me.as_str(), "who looked last first");
    let days = seen["days"].as_array().unwrap();
    assert_eq!(days.iter().map(|day| day["views"].as_i64().unwrap()).sum::<i64>(), 4, "{seen}");
    assert!(days.iter().all(|day| day["viewers"].as_i64().unwrap() >= 1));
    assert_eq!(seen["kept"], true);

    // Each view is said once, as it is kept.
    let viewed = rig.event(analytics::events::VIEWED, |event| event.data["viewer"] == "agent:builder").await;
    assert_eq!(viewed.data["record"], "shop-1");

    // A person who says theirs are not kept is no longer among who looked, and looks unseen.
    let off = as_(&rig, &ann.token, Method::PUT, "/api/me/views", Some(json!({ "keep": false }))).await;
    assert_eq!((off["kept"].as_bool(), off["own"].as_bool()), (Some(true), Some(false)), "{off}");
    on(&clock, 30 * MINUTE);
    as_(&rig, &ann.token, Method::GET, "/api/board/shop", None).await;
    let seen = rig.read("/api/collections/shop/board/analytics").await["views"].clone();
    assert!(!seen.to_string().contains(&ann.actor), "{seen}");

    // Only whoever manages the factory says it keeps none, and then nobody's are.
    let (status, _) =
        rig.call(Method::PUT, "/api/system/views", Some(&ann.token), Some(json!({ "kept": false }))).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, refused) =
        rig.call(Method::PUT, "/api/me/views", Some(&builder), Some(json!({ "keep": false }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "an agent's are the factory's to say: {refused}");
    let none = as_(&rig, &rig.token, Method::PUT, "/api/system/views", Some(json!({ "kept": false }))).await;
    assert_eq!(none["kept"], false);
    as_(&rig, &builder, Method::GET, "/api/board/shop", None).await;
    let seen = rig.read("/api/collections/shop/board/analytics").await["views"].clone();
    let builder_views = seen["viewers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["viewer"] == "agent:builder")
        .unwrap()["views"]
        .clone();
    assert_eq!(builder_views, 1, "{seen}");
    assert_eq!(seen["kept"], false);
    assert_eq!(rig.read("/api/system/views").await["kept"], false);
}

const NOTES: &str = "blueprint: notes
permissions: [projects, records]
steps:
  notes:
    do: collection.ensure
    with:
      name: notes
      reads: private:notes
      fields: { title: { type: text, required: true } }
      history: [record.*]
";

#[tokio::test]
async fn a_private_table_s_analytics_and_its_views_are_for_whoever_may_read_it_alone() {
    let (rig, _clock) = shop("api-analysed-private").await;
    let made = rig.send("/api/apply", json!({ "source": NOTES, "project": "shop", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    rig.send("/api/collections/shop/notes/records", json!({ "fields": { "title": "Quince" } })).await;
    // The table's activity is the lines of its rows' histories, which the keeper of histories writes as it reads the
    // journal: the row's is waited for.
    rig.event("collection.history", |event| event.data["record"] == "shop-notes-1").await;
    let ann = person(&rig, "Ann").await;
    let mut told = Told::of(&rig, &ann.token).await;

    as_(&rig, &rig.token, Method::POST, "/api/collections/shop/notes/viewed", Some(json!({}))).await;
    let mine = rig.read("/api/collections/shop/notes/analytics").await;
    assert_eq!(mine["views"]["viewers"].as_array().map(Vec::len), Some(1), "{mine}");
    let feed = rig.read("/api/collections/shop/notes/activity").await;
    assert_eq!(seqs(&feed), vec![("shop-notes-1".into(), "made".into())]);

    for path in ["/api/collections/shop/notes/analytics", "/api/collections/shop/notes/activity"] {
        let (status, answer) = rig.call(Method::GET, path, Some(&ann.token), None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{path}: {answer}");
        assert!(!answer.to_string().contains("Quince"), "{answer}");
    }
    let (status, _) =
        rig.call(Method::POST, "/api/collections/shop/notes/viewed", Some(&ann.token), Some(json!({}))).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Told of the board's view, and never of the notes'.
    as_(&rig, &rig.token, Method::GET, "/api/board/shop", None).await;
    told.until("\"collection\":\"board\"").await;
    assert!(!told.heard.contains("\"collection\":\"notes\""), "{}", told.heard);
}
