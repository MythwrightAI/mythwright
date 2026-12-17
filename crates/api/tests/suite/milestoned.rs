//! A gate for each release of a board (`std/milestone`, card 1425): it waits
//! until its release's cards are done, runs its checks and waits on a
//! person's press under the project's `guided`; changes asked come back as
//! cards of the release, each with its reason; and, passed, the next
//! release's cards that wait on nothing are made ready and its milestone
//! started. Under `autopilot` a release whose checks pass goes on with no
//! press, and one whose check fails asks a person.

use serde_json::{Value, json};

use crate::Rig;
use crate::guided::{gate, press};
use crate::lanes::move_card;

/// A project `shop` with a board, a channel and two releases, Alpha and Beta: their ids.
async fn shop(rig: &Rig, mode: &str) -> (String, String) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["board"] })).await;
    rig.send("/api/channels", json!({ "name": "shop-talk", "project": "shop" })).await;
    let body = json!({ "mode": mode });
    rig.call(reqwest::Method::PUT, "/api/projects/shop/run-mode", Some(&rig.token), Some(body)).await;
    let release = |title: &str, target: &str| {
        let body = json!({ "fields": { "title": title, "target": target } });
        async move {
            rig.send("/api/collections/shop/releases/records", body).await["id"].as_str().unwrap().to_string()
        }
    };
    (release("Alpha", "2026-12-20").await, release("Beta", "2027-01-10").await)
}

/// A card of `release`, waiting on `after`: its id.
async fn card(rig: &Rig, title: &str, release: &str, after: &[&str]) -> String {
    let body = json!({ "title": title, "fields": { "release": release, "after": after } });
    rig.send("/api/board/shop/items", body).await["id"].as_str().unwrap().to_string()
}

async fn status(rig: &Rig, id: &str) -> Value {
    rig.read(&format!("/api/board/items/{id}")).await["status"].clone()
}

/// The milestone of `release` started, not waited for: its run.
async fn started(rig: &Rig, release: &str, command: Value) -> String {
    let params = json!({ "project": "shop", "release": release, "channel": "shop-talk", "command": command, "demo": "Open the shop." });
    let body =
        json!({ "blueprint": "std/milestone", "project": "shop", "key": "milestone", "params": params });
    rig.send("/api/apply", body).await["run"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn a_release_done_waits_on_its_gate_changes_come_back_as_its_cards_and_then_the_next_release_starts() {
    let rig = Rig::new().await;
    let (alpha, beta) = shop(&rig, "guided").await;
    let (shelves, paint) = (card(&rig, "Shelves", &alpha, &[]).await, card(&rig, "Paint", &alpha, &[]).await);
    let sign = card(&rig, "Sign", &beta, &[]).await;
    let lights = card(&rig, "Lights", &beta, &[&sign]).await;
    let run = started(&rig, &alpha, json!([])).await;
    move_card(&rig, &shelves, "done", None).await;
    move_card(&rig, &paint, "done", None).await;
    // Every card done, its gate asks a person, with its demo; changes asked are cards of the release with their reason.
    let first = gate(&rig, 1).await;
    assert!(
        first.2.contains("**Alpha** has every card done (2)") && first.2.contains("Open the shop."),
        "{}",
        first.2
    );
    let mark = rig.mark();
    press(&rig, &first, "Changes asked", Some("Add a price list\nMake the sign brighter")).await;
    let added = rig
        .event("board.item.created", |event| {
            event.seq > mark && event.data["title"] == "Make the sign brighter"
        })
        .await;
    let asked = added.data["id"].as_str().unwrap().to_string();
    let read = rig.read(&format!("/api/board/items/{asked}")).await;
    assert!(read.to_string().contains("Asked at the milestone of Alpha: Make the sign brighter"), "{read}");
    // It waits for those too, then asks again.
    let board = rig.read("/api/board/shop").await;
    for item in board["items"].as_array().unwrap() {
        let of = item.get("release").filter(|one| !one.is_null()).or_else(|| item["more"].get("release"));
        if of == Some(&json!(alpha)) && item["status"] != "done" {
            move_card(&rig, item["id"].as_str().unwrap(), "done", None).await;
        }
    }
    let second = gate(&rig, 2).await;
    assert!(second.2.contains("has every card done (4)"), "{}", second.2);
    press(&rig, &second, "Approve", None).await;
    let ended = crate::guided::ended(&rig, &run).await;
    assert_eq!(
        (ended["status"].clone(), ended["outputs"]["next"].clone()),
        (json!("ok"), json!(beta)),
        "{ended}"
    );
    // The next release's free card is ready, the one waiting stays, and its milestone runs.
    assert_eq!((status(&rig, &sign).await, status(&rig, &lights).await), (json!("ready"), json!("backlog")));
    let released = rig.read(&format!("/api/records/{alpha}")).await;
    assert_eq!(released["data"]["state"], "released", "{released}");
    rig.event("instance.started", |event| event.data["key"].as_str().is_some_and(|key| key.contains(&beta)))
        .await;
}

#[tokio::test]
async fn under_autopilot_a_release_whose_check_passes_goes_on_and_one_whose_check_fails_asks_a_person() {
    let rig = Rig::new().await;
    let (alpha, beta) = shop(&rig, "autopilot").await;
    let done = card(&rig, "Shelves", &alpha, &[]).await;
    move_card(&rig, &done, "done", None).await;
    let passes = crate::standin::argv(&["say", "all good"]);
    let run = started(&rig, &alpha, json!(passes)).await;
    let ended = crate::guided::ended(&rig, &run).await;
    assert_eq!(ended["outputs"]["release"], alpha.as_str(), "{ended}");
    assert!(crate::guided::gates(&rig).await.is_empty(), "nobody was asked");
    // Beta's milestone, its check failing: a person is asked whatever the mode.
    let other = card(&rig, "Sign", &beta, &[]).await;
    move_card(&rig, &other, "done", None).await;
    let fails = crate::standin::argv(&["has", "no-such-file"]);
    let params = json!({ "project": "shop", "release": beta, "channel": "shop-talk", "command": fails });
    rig.send(
        "/api/apply",
        json!({ "blueprint": "std/milestone", "project": "shop", "key": "beta", "params": params }),
    )
    .await;
    let asked = gate(&rig, 1).await;
    assert!(asked.2.contains("its checks did not pass") && asked.2.contains("code 1"), "{}", asked.2);
}

#[tokio::test]
async fn words_said_on_a_releases_gate_release_nothing_and_leave_it_waiting() {
    let rig = Rig::new().await;
    let (alpha, _) = shop(&rig, "guided").await;
    let done = card(&rig, "Shelves", &alpha, &[]).await;
    move_card(&rig, &done, "done", None).await;
    let run = started(&rig, &alpha, json!([])).await;
    let one = gate(&rig, 1).await;
    let mark = rig.mark();
    let path = format!("/api/messages/{}/decide", one.0);
    let body = json!({ "block": one.1, "comment": "Not yet: the sign is dark." });
    let (status, said) = rig.call(reqwest::Method::POST, &path, Some(&rig.token), Some(body)).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{said}");
    let waits = rig
        .event("channel.message", |event| {
            event.seq > mark
                && event.data["body"].as_str().is_some_and(|body| body.contains("This still waits"))
        })
        .await;
    assert_eq!(waits.data["thread"], json!(one.0), "said under the gate: {}", waits.data);
    press(&rig, &one, "Stop", None).await;
    let ended = crate::guided::ended(&rig, &run).await;
    assert_eq!(ended["outputs"]["stopped"], true, "{ended}");
    let kept = rig.read(&format!("/api/records/{alpha}")).await;
    assert_ne!(kept["data"]["state"], "released", "{kept}");
}
