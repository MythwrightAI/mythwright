//! A factory started from a copy of another as large as a factory comes
//! to be: what putting the copy in place costs, that it answers while it
//! does, and that it stops there when asked.
//!
//! A factory that has kept its runs for months has a project journal of
//! many gigabytes (fifteen, on 2026-12-07), and a start from a copy of it
//! wrote forty gigabytes and was not answering ten minutes in: each
//! journal was written once as it was copied and three times more as it
//! was put away (`journal::copy::seal`, a `VACUUM` in place with a
//! rollback journal), though the snapshot had been put away as it was
//! made and nothing was taken out of it on arrival.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use api::{Config, Node};
use reqwest::StatusCode;
use serde_json::{Value, json};

use crate::snapshots::{Shared, files_under, taken};
use crate::{in_time, soon};

#[tokio::test]
async fn a_copy_with_a_large_project_journal_is_put_in_place_writing_about_what_it_holds() {
    let shared = Shared::new();
    let prod = shared.factory("prod").await;
    prod.send("/api/projects", json!({ "name": "Web", "set_up": false })).await;
    let board = json!({ "blueprint": "std/board", "project": "web", "params": { "columns": ["backlog"] }, "wait": true });
    assert_eq!(prod.send("/api/apply", board).await["finished"]["status"], "ok");
    // Cards with long bodies, kept in the project's own journal: a journal
    // many times its factory's database, as one that keeps its runs is.
    let body = "a line of a card's long body, kept in its project's journal\n".repeat(20_000);
    for n in 0..10 {
        prod.send("/api/board/web/items", json!({ "title": format!("Long {n}"), "body": body })).await;
    }
    let to = shared.snapshot("prod-copy");
    taken(&prod, &to).await;
    let held: u64 = files_under(&to).iter().map(|(_, bytes)| bytes.len() as u64).sum();
    // The databases that hold the cards: a journal of the project's own, or the factory's own (kept in a snapshot as
    // its database) where every project is kept in it (PROJECT_JOURNALS=one, as a factory from before keeps them).
    let journals: u64 = files_under(&to)
        .iter()
        .filter(|(path, _)| path.extension().is_some_and(|ext| ext == "db"))
        .map(|(_, bytes)| bytes.len() as u64)
        .sum();
    assert!(journals > 10_000_000 && journals * 2 > held, "{journals} of {held}");

    // Put in place, each file is written about once: what the snapshot
    // holds, and a little of the factory's own beside it.
    let dev = shared.copy("dev2", &to).await;
    let arrived = dev.node().arrived.clone().unwrap();
    assert_eq!(dev.read("/api/board/web").await["items"].as_array().unwrap().len(), 10);
    // Where the system says what a thread wrote (Linux): elsewhere nothing is said, and nothing is held.
    if let Some(wrote) = arrived.wrote {
        assert!(wrote >= journals, "it wrote {wrote} bytes, and the journals alone are {journals}");
        assert!(wrote < held + held / 4, "it wrote {wrote} bytes putting in place a copy of {held}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_factory_whose_copy_is_being_put_in_place_answers_every_request_with_how_far_it_has_come() {
    let shared = Shared::new();
    let prod = shared.factory("prod").await;
    let to = shared.snapshot("prod-copy");
    let manifest = taken(&prod, &to).await;

    // Held while its copy is put in place, it answers already: every
    // request, at once, with what is going on and how far it has come.
    let held = Arc::new(api::resuming::Held::default());
    let (mut config, dir) = shared.config(Some("dev2"), &to);
    config.arriving_held = Some(held.clone());
    let starting = tokio::spawn(Node::start(config));
    let at = format!("http://{}", soon("the start to put its copy in place", held.reached()).await);
    for path in ["/api/meta", "/api/fleet", "/api/projects"] {
        let response =
            in_time(&format!("{path} to be answered"), crate::client().get(format!("{at}{path}")).send())
                .await
                .unwrap();
        let status = response.status();
        let said: Value = response.json().await.unwrap();
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{path}: {said}");
        let message = said["error"]["message"].as_str().unwrap_or_default();
        assert!(message.contains("is being started from a copy of another"), "{path}: {said}");
        assert!(message.contains(manifest["id"].as_str().unwrap()), "{path}: {said}");
        assert!(message.contains("It answers once that is done"), "{path}: {said}");
    }

    // Once it is in place it is a factory, answered as any is, at the same address.
    held.go();
    let node = in_time("the copy to be put in place", starting).await.unwrap().unwrap();
    assert_eq!(format!("http://{}", node.addr), at);
    let meta: Value =
        crate::client().get(format!("{at}/api/meta")).send().await.unwrap().json().await.unwrap();
    assert!(meta["version"].is_string(), "{meta}");
    node.stop().await;
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn a_start_asked_to_stop_while_its_copy_is_put_in_place_stops_there_and_starting_again_finishes_it() {
    let shared = Shared::new();
    let prod = shared.factory("prod").await;
    prod.send("/api/projects", json!({ "name": "Web", "set_up": false })).await;
    let to = shared.snapshot("prod-copy");
    taken(&prod, &to).await;

    // Asked to stop before anything is copied, it stops there, and the
    // folder is no factory: whoever started it is told how to finish.
    let (config, dir) = shared.config(Some("dev2"), &to);
    config.asked_to_stop.store(true, Ordering::SeqCst);
    let Err(err) = Node::start(config.clone()).await else { panic!("the start went on") };
    assert_eq!(err.kind, kernel::ErrorKind::Unavailable, "{err}");
    assert!(err.message.contains("stopped as asked while the copy was being put in place"), "{err}");
    assert!(err.message.contains("Starting from the same copy again"), "{err}");
    assert!(!api::arrival::is_factory(&config.data_dir));

    // Started from it again, it is put in place whole.
    let node = Node::start(Config { asked_to_stop: Arc::default(), ..config.clone() }).await.unwrap();
    assert!(node.arrived.is_some() && api::arrival::is_factory(&config.data_dir));
    node.stop().await;
    let _ = std::fs::remove_dir_all(dir);
}
