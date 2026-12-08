//! Cards merged each as they pass, with tests run after each merge
//! (`after`) and a merge whose tests fail taken back (`after_fail =
//! "revert"`): one card's merge is never seen by another's tests, so a
//! card is taken back only for what its own merge broke (card 766).
//!
//! Unix only: the first card's tests wait at a named pipe the test writes
//! to, so that which comes first is held by order, never by time.

#![cfg(unix)]

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

use serde_json::json;

use crate::fleets::card;
use crate::lanes::{git, move_card};
use crate::merging::{chain, holds, rig, stage, work};

/// A pipe the first card's tests wait at until the test writes to it.
/// Kept open both ways by the test, so that what is written waits in it
/// for a reader however late that comes, and a test that ends before
/// writing lets the reader go (it reads the end).
fn pipe(at: &Path) -> (std::path::PathBuf, std::fs::File) {
    let path = at.join("after-held");
    let made = std::process::Command::new("mkfifo").arg(&path).status().unwrap();
    assert!(made.success(), "mkfifo {}", path.display());
    let open = std::fs::OpenOptions::new().read(true).write(true).open(&path).unwrap();
    (path, open)
}

#[tokio::test]
async fn a_card_whose_tests_pass_is_not_taken_back_for_the_card_merged_before_it_whose_tests_fail() {
    let (rig, at) = rig().await;
    let (path, mut held) = pipe(&at);
    // The first card's work fails the tests, the second's does not; the
    // first's tests wait until the test lets them go.
    let first = "shop-1";
    let check =
        format!("if [ \"$CARD\" = {first} ]; then read go < '{}'; fi; test ! -e {first}.md", path.display());
    let cells = json!({ "merges": "std/merge-each", "after": check, "after_fail": "revert" });
    let stages = json!([work("review"), stage("review", "done", cells)]);
    let dir = chain(&rig, &["draft", "ready", "doing", "review", "done"], stages).await;
    let one = crate::fleets::add(&rig, "One", &[]).await;
    assert_eq!(one, first);
    move_card(&rig, &one, "ready", None).await;
    // Its merge is on the project's branch, and its tests are held.
    rig.event("step.finished", |event| event.source.step.as_deref() == Some("merged")).await;
    let two = crate::fleets::add(&rig, "Two", &[]).await;
    move_card(&rig, &two, "ready", None).await;
    // The second comes to an end, or waits its turn to be merged.
    let second = two.clone();
    rig.event("**", move |event| {
        let ended = event.topic == "board.item.moved"
            && event.data["id"] == second.as_str()
            && ["done", "draft"].contains(&event.data["to"].as_str().unwrap_or_default());
        let waits = event.topic == "pool.waiting" && event.data["about"] == second.as_str();
        ended || waits
    })
    .await;
    writeln!(held, "go").unwrap();
    for (id, meant) in [(&one, "draft"), (&two, "done")] {
        let card_id = id.clone();
        rig.event("board.item.moved", move |event| {
            event.data["id"] == card_id.as_str()
                && ["done", "draft"].contains(&event.data["to"].as_str().unwrap_or_default())
        })
        .await;
        assert_eq!(card(&rig, id).await["status"], meant, "{id}");
    }
    let branch = git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string();
    assert_eq!(holds(&dir, &branch), std::slice::from_ref(&two), "only the second's work stays");
}

/// Comes once each card has come to an end: merged, or sent back.
async fn came_to_an_end(rig: &crate::Rig, id: &str) {
    let card_id = id.to_string();
    rig.event("board.item.moved", move |event| {
        event.data["id"] == card_id.as_str()
            && ["done", "draft"].contains(&event.data["to"].as_str().unwrap_or_default())
    })
    .await;
}

#[tokio::test]
async fn the_hold_raced_against_the_version_before_it_on_cards_merged_one_after_another_comes_to_the_same() {
    let (rig, _) = rig().await;
    // The third and the fourth card's work each fail the tests on their own.
    let check = "test ! -e shop-3.md && test ! -e shop-4.md";
    let cells = json!({ "merges": "std/merge-each", "after": check, "after_fail": "revert" });
    let stages = json!([work("review"), stage("review", "done", cells)]);
    let dir = chain(&rig, &["draft", "ready", "doing", "review", "done"], stages).await;
    let race = json!({
        "name": "held", "project": "shop", "of": "std/merge-each", "per": "item", "counts": "cards",
        "ways": [
            { "name": "before", "blueprint": "std/merge-each@1" },
            { "name": "held", "blueprint": "std/merge-each@2" },
        ],
    });
    rig.send("/api/comparisons", race).await;
    // One after another, so that no card's merge is ever beside another's,
    // where the version before was right.
    let mut ids = Vec::new();
    for title in ["One", "Two", "Three", "Four"] {
        let id = crate::fleets::add(&rig, title, &[]).await;
        move_card(&rig, &id, "ready", None).await;
        came_to_an_end(&rig, &id).await;
        ids.push(id);
    }
    let instances = rig.read("/api/processes?limit=500").await;
    let way_of = |id: &str| {
        instances["instances"]
            .as_array()
            .unwrap()
            .iter()
            .find(|one| one["key"].as_str().unwrap_or_default().starts_with(&format!("merge-{id}-")))
            .map(|one| one["blueprint"].as_str().unwrap_or_default().to_string())
            .unwrap_or_default()
    };
    let mut came: BTreeMap<String, BTreeMap<String, u64>> = BTreeMap::new();
    for id in &ids {
        let status = card(&rig, id).await["status"].as_str().unwrap_or_default().to_string();
        let way = way_of(id);
        *came.entry(way.clone()).or_default().entry(status.clone()).or_default() += 1;
        let meant = if ["shop-3", "shop-4"].contains(&id.as_str()) { "draft" } else { "done" };
        assert_eq!(status, meant, "{id}, merged by {way}");
    }
    eprintln!("RACE came by way: {}", json!(came));
    eprintln!("RACE comparison: {}", rig.read("/api/comparisons/held").await);
    let given: Vec<(&str, u64)> = came.iter().map(|(way, by)| (way.as_str(), by.values().sum())).collect();
    assert_eq!(given, [("std/merge-each@1", 2), ("std/merge-each@2", 2)], "{came:?}");
    let branch = git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string();
    assert_eq!(holds(&dir, &branch), ["shop-1", "shop-2"]);
}
