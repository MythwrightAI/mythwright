//! A factory started from a copy of another as large as a factory comes
//! to be: what putting the copy in place costs.
//!
//! A factory that has kept its runs for months has a project journal of
//! many gigabytes (fifteen, on 2026-12-07), and a start from a copy of it
//! wrote forty gigabytes and was not answering ten minutes in: each
//! journal was written once as it was copied and three times more as it
//! was put away (`journal::copy::seal`, a `VACUUM` in place with a
//! rollback journal), though the snapshot had been put away as it was
//! made and nothing was taken out of it on arrival.

use serde_json::json;

use crate::snapshots::{Shared, files_under, taken};

#[tokio::test]
async fn a_copy_with_a_large_project_journal_is_put_in_place_writing_about_what_it_holds() {
    let shared = Shared::new();
    let prod = shared.factory("prod").await;
    prod.send("/api/projects", json!({ "name": "Web" })).await;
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
    let journals: u64 = files_under(&to.join("journals")).iter().map(|(_, bytes)| bytes.len() as u64).sum();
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
