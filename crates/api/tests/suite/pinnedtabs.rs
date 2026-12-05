//! The tabs a channel pins to its Tools panel for everybody in it, through
//! the daemon's routes (`talk::pins`, `agents::pins`,
//! `channelled/src/channeldocs.rs`): pinned and unpinned by its managers and by
//! nobody else in it, listed to each who reads it only where they may
//! read what a tab shows, each change said with nothing of what it shows;
//! and the tabs somebody pins for themselves, kept with their account and
//! nobody else's.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{key, person, say};

async fn pin(rig: &Rig, token: &str, channel: &str, tab: Value) -> (StatusCode, Value) {
    rig.call(Method::POST, &format!("/api/channels/{channel}/pins"), Some(token), Some(json!({ "tab": tab })))
        .await
}

async fn unpin(rig: &Rig, token: &str, channel: &str, key: &str) -> (StatusCode, Value) {
    let path = format!("/api/channels/{channel}/pins?key={}", key.replace(':', "%3A"));
    rig.call(Method::DELETE, &path, Some(token), None).await
}

/// Each pin as `key by_name`, in the order they were pinned.
async fn pins(rig: &Rig, token: &str, channel: &str) -> Vec<String> {
    let (status, listed) =
        rig.call(Method::GET, &format!("/api/channels/{channel}/pins"), Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{listed}");
    let all = listed["pins"].as_array().unwrap_or_else(|| panic!("a list: {listed}"));
    all.iter()
        .map(|one| format!("{} {}", one["key"].as_str().unwrap(), one["by_name"].as_str().unwrap()))
        .collect()
}

#[tokio::test]
async fn a_channels_managers_pin_tabs_for_everybody_in_it_and_each_sees_those_they_may_read() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["board"] })).await;
    let (mira, nell) = (person(&rig, "Mira").await, person(&rig, "Nell").await);
    let (status, made) =
        rig.call(Method::POST, "/api/channels", Some(&mira.token), Some(json!({ "name": "orchard" }))).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    say(&rig, &nell.token, "orchard", json!({ "body": "hello" })).await;

    // Nell is in it and manages nothing: she pins nothing for everybody, and nothing is kept or said.
    let mark = rig.mark();
    let (status, refused) = pin(&rig, &nell.token, "orchard", json!({ "kind": "api" })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(refused.to_string().contains("not one of its managers"), "{refused}");
    assert!(pins(&rig, &nell.token, "orchard").await.is_empty());

    // Mira manages it: what is no tab, and what is not there, are refused in a sentence.
    for (tab, wanted) in [
        (json!({ "kind": "settings" }), StatusCode::BAD_REQUEST),
        (json!({ "kind": "board" }), StatusCode::BAD_REQUEST),
        (json!({ "kind": "board", "project": "mill" }), StatusCode::NOT_FOUND),
        (json!({ "kind": "table", "project": "shop", "name": "nowhere" }), StatusCode::NOT_FOUND),
    ] {
        let (status, refused) = pin(&rig, &mira.token, "orchard", tab.clone()).await;
        assert_eq!(status, wanted, "{tab}: {refused}");
    }
    let more = journal::EventQuery { after: mark, topics: "channel.pins".into(), ..Default::default() };
    assert!(rig.said(more).await.is_empty(), "nothing refused was said");

    // She pins the shop's board and the API page for everybody: said, with nothing of what each shows.
    let mark = rig.mark();
    let (status, now) =
        pin(&rig, &mira.token, "orchard", json!({ "kind": "board", "project": "shop" })).await;
    assert_eq!(status, StatusCode::OK, "{now}");
    let said = rig.event("channel.pins", move |event| event.seq > mark).await;
    assert_eq!(
        (said.data["did"].as_str(), said.data["by"].as_str()),
        (Some("pinned"), Some(mira.actor.as_str()))
    );
    assert!(!said.data.to_string().contains("shop"), "what it shows is not said: {}", said.data);
    assert_eq!(pin(&rig, &mira.token, "orchard", json!({ "kind": "api" })).await.0, StatusCode::OK);
    // Pinned again, it is there once.
    assert_eq!(pin(&rig, &mira.token, "orchard", json!({ "kind": "api" })).await.0, StatusCode::OK);

    // Nell sees both, by who pinned them; a key of hers that reads channels and no project sees the one it may read.
    assert_eq!(pins(&rig, &nell.token, "orchard").await, ["board:shop Mira", "api Mira"]);
    let reads = key(&rig, &nell.token, &["channels:read"]).await;
    assert_eq!(pins(&rig, &reads, "orchard").await, ["api Mira"]);
    // What a pin shows is asked of whoever looks each time: the board is one more the factory's owner sees.
    assert_eq!(pins(&rig, &rig.token, "orchard").await, ["board:shop Mira", "api Mira"]);

    // Nell unpins nothing for everybody; Mira does, and it is said.
    assert_eq!(unpin(&rig, &nell.token, "orchard", "board:shop").await.0, StatusCode::FORBIDDEN);
    let mark = rig.mark();
    let (status, now) = unpin(&rig, &mira.token, "orchard", "board:shop").await;
    assert_eq!(status, StatusCode::OK, "{now}");
    let said = rig.event("channel.pins", move |event| event.seq > mark).await;
    assert_eq!(said.data["did"], "unpinned");
    assert_eq!(pins(&rig, &nell.token, "orchard").await, ["api Mira"]);
    // Whoever manages the factory manages every channel, and unpins too.
    assert_eq!(unpin(&rig, &rig.token, "orchard", "api").await.0, StatusCode::OK);
    assert!(pins(&rig, &nell.token, "orchard").await.is_empty());

    // An archived channel is pinned to by nobody.
    let (status, archived) =
        rig.call(Method::POST, "/api/channels/orchard/archive", Some(&mira.token), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{archived}");
    assert_eq!(pin(&rig, &mira.token, "orchard", json!({ "kind": "api" })).await.0, StatusCode::CONFLICT);
}

#[tokio::test]
async fn the_tabs_somebody_pins_for_themselves_are_kept_with_their_account_and_nobody_elses() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let (mira, nell) = (person(&rig, "Mira").await, person(&rig, "Nell").await);
    let mine = json!({
        "tools": ["media", "channel"],
        "tabs": [{ "channel": "orchard", "tab": { "kind": "activity" } }],
        "unseen": [{ "channel": "orchard", "tab": { "kind": "board", "project": "shop" } }],
    });
    let (status, kept) = rig.call(Method::PUT, "/api/arranged", Some(&mira.token), Some(mine.clone())).await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    let read = |token: String| {
        let rig = &rig;
        async move { rig.call(Method::GET, "/api/arranged", Some(&token), None).await.1 }
    };
    let hers = read(mira.token.clone()).await;
    for part in ["tools", "tabs", "unseen"] {
        assert_eq!(hers["arrangement"][part], mine[part], "{hers}");
    }
    assert_eq!(read(nell.token.clone()).await["arrangement"], Value::Null, "Nell keeps none of Mira's");
    // What is no tab is refused, and what was kept stays.
    let wrong = json!({ "tabs": [{ "channel": "orchard", "tab": { "kind": "nowhere" } }] });
    let (status, refused) = rig.call(Method::PUT, "/api/arranged", Some(&mira.token), Some(wrong)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert_eq!(read(mira.token.clone()).await["arrangement"]["tabs"], mine["tabs"]);
}
