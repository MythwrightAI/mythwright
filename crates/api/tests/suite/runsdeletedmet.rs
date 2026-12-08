//! Runs deleted (`runs::archive::deleted`, card 1042), where the Trash and
//! a removal meet them: a night deleted for good by its owner, elevated,
//! and by the Trash's emptying at its days; and a removal of a comment's
//! words and a night's deleting of the same part at once, either first,
//! with the archive lock and with it skipped by a test's hook, which leave
//! the words in no file either way.

use std::sync::Arc;
use std::time::Duration;

use kernel::{Cancel, ManualClock};
use reqwest::{Method, StatusCode};
use runs::archive::Archive;
use serde_json::json;

use crate::Rig;
use crate::packed::{comment, pack_all, parts, prune, runs_holding, settled, talking};
use crate::removedwords::delete;
use crate::runsdeleted::{delete_all, deletions, nights, poke, poked, rows_naming};

const DAY_MS: i64 = 86_400_000;

#[tokio::test]
async fn a_night_of_runs_deleted_is_deleted_for_good_by_its_owner_elevated_and_by_nobody_else() {
    // The owner at rest, as a factory's owner is until they confirm it's them.
    let rig = Rig::new().await;
    let instance = poked(&rig).await;
    let run = poke(&rig, &instance).await;
    pack_all(&rig, "shop").await;
    assert!(delete_all(&rig, "shop").await.runs >= 1);
    let id = nights(&rig, &rig.token).await[0]["id"].as_str().unwrap().to_string();
    // Not elevated, the owner is told to be first; nothing goes.
    let (status, refused) = rig.unelevated(Method::DELETE, &format!("/api/trash/{id}"), None).await;
    assert_eq!(
        (status, refused["error"]["kind"].as_str()),
        (StatusCode::FORBIDDEN, Some("elevate")),
        "{refused}"
    );
    assert_eq!(rows_naming(&rig, "runs_gone", "run", &run).await, 1);
    // Elevated for the request alone, as `mw` asks it, it goes.
    let (status, gone) = rig.call(Method::DELETE, &format!("/api/trash/{id}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    assert_eq!(gone["gone"]["kind"], "runs", "{gone}");
    // Nothing of it is left: no row, no number it named, no file.
    for (table, column) in [("runs", "id"), ("runs_gone", "run"), ("run_named", "run")] {
        assert_eq!(rows_naming(&rig, table, column, &run).await, 0, "{table}");
    }
    assert!(nights(&rig, &rig.token).await.is_empty());
    assert!(deletions(&rig.dir, "shop").is_empty());
    assert!(parts(&rig.dir).iter().all(|(_, text)| !text.contains(run.as_str())));
}

#[tokio::test]
async fn the_trash_empties_a_night_of_runs_deleted_once_it_has_been_there_its_days() {
    let clock = ManualClock::new();
    let wall = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
    clock.advance(Duration::from_millis((wall - kernel::Clock::now_ms(&clock)).max(0) as u64));
    let ticking = clock.clone();
    let rig = Rig::owned(
        Rig::with("api-runsdeletedmet-emptied", move |config, _| config.clock = Some(Arc::new(ticking)))
            .await,
    )
    .await;
    let instance = poked(&rig).await;
    let run = poke(&rig, &instance).await;
    pack_all(&rig, "shop").await;
    assert!(delete_all(&rig, "shop").await.runs >= 1);
    let kept = rig.send("/api/system/trash", json!({ "days": 1 })).await;
    assert_eq!(kept["gone"], 0, "not there a day yet: {kept}");
    assert_eq!(nights(&rig, &rig.token).await.len(), 1);
    assert!(nights(&rig, &rig.token).await[0]["goes"].as_i64().is_some());

    clock.advance(Duration::from_millis(2 * DAY_MS as u64));
    // Emptied by the Trash's own hourly look as the clock moves, or by this: either way it is let go.
    rig.send("/api/system/trash", json!({ "days": 1 })).await;
    rig.event("runs.erased", |event| event.data["project"] == "shop").await;
    assert!(nights(&rig, &rig.token).await.is_empty());
    assert_eq!(rows_naming(&rig, "runs_gone", "run", &run).await, 0);
    assert!(deletions(&rig.dir, "shop").is_empty());
}

/// Which comes first where a removal and a night's deleting meet one part.
#[derive(Clone, Copy, PartialEq)]
enum Meet {
    /// The night has read the part and written its files as the removal comes.
    DeleteFirst,
    /// The removal holds the lock and is about to clear a run as the night comes.
    ClearFirst,
}

async fn met(label: &str, meet: Meet, skips_lock: bool) {
    let (mut rig, card) = talking(label).await;
    let at = comment(&rig, &card, "MEETQ said").await;
    assert!(runs_holding(&rig, "MEETQ").await.len() >= 2);
    pack_all(&rig, "shop").await;
    prune(&rig).await;
    let journal = rig.node().app.journal.clone();
    let archive = Archive::of(&journal);
    archive.skips_lock(skips_lock);
    let (reached, go) = (Cancel::new(), Cancel::new());
    let point = if meet == Meet::DeleteFirst { "delete.named" } else { "clear.locked" };
    archive.holds_once(point, reached.clone(), go.clone());
    let deleting = |rig: &Rig| {
        let (journal, logs) = (rig.node().app.journal.clone(), rig.node().app.engine.logs().clone());
        tokio::spawn(async move {
            let cut = journal.now_ms() + 2 * DAY_MS;
            let of = journal.of(Some("shop"));
            Archive::of(&journal).delete((&of, &logs), ("shop", "2027-01-02"), (cut, &[]), None).await
        })
    };
    let deleted = match meet {
        Meet::DeleteFirst => {
            let night = deleting(&rig);
            crate::soon("the night to have written its files", reached.cancelled()).await;
            let (status, said) = delete(&rig, &rig.token, &card, at, "").await;
            assert_eq!(status, StatusCode::OK, "{said}");
            if skips_lock {
                // With nothing to hold it, the removal writes the part again: the night's write finds it changed.
                crate::soon("the removal to clear the part", async {
                    while parts(&rig.dir).iter().any(|(path, text)| {
                        !path.to_string_lossy().contains("deleted") && text.contains("MEETQ")
                    }) {
                        tokio::task::yield_now().await;
                    }
                })
                .await;
            }
            go.cancel();
            night.await.unwrap().unwrap()
        }
        Meet::ClearFirst => {
            let (status, said) = delete(&rig, &rig.token, &card, at, "").await;
            assert_eq!(status, StatusCode::OK, "{said}");
            crate::soon("the removal to come to where it is held", reached.cancelled()).await;
            let night = deleting(&rig);
            if skips_lock {
                // Nothing holds it: the night deletes the runs with the words in them, before they are cleared.
                let deleted = night.await.unwrap().unwrap();
                assert!(deletions(&rig.dir, "shop").iter().any(|file| file.contains("MEETQ")), "{deleted:?}");
                go.cancel();
                deleted
            } else {
                go.cancel();
                night.await.unwrap().unwrap()
            }
        }
    };
    assert!(deleted.runs >= 2, "{deleted:?}");
    settled(&rig, at).await;
    archive.skips_lock(false);
    assert!(
        parts(&rig.dir).iter().all(|(_, text)| !text.contains("MEETQ")),
        "MEETQ in no file of the archive"
    );
    assert_eq!(runs_holding(&rig, "MEETQ").await, Vec::<String>::new());
    rig.stop().await;
    assert_eq!(crate::removedwords::files(&rig.dir, "MEETQ"), Vec::<std::path::PathBuf>::new());
}

#[tokio::test]
async fn a_removal_that_comes_as_a_night_deletes_its_part_clears_the_runs_in_the_deletions_file() {
    met("api-runsdeletedmet-delete-first", Meet::DeleteFirst, false).await;
}

#[tokio::test]
async fn a_removal_that_comes_as_a_night_deletes_its_part_with_the_lock_skipped_has_the_night_find_the_part_changed()
 {
    met("api-runsdeletedmet-delete-first-unlocked", Meet::DeleteFirst, true).await;
}

#[tokio::test]
async fn a_night_that_comes_as_a_removal_clears_a_run_deletes_the_run_cleared() {
    met("api-runsdeletedmet-clear-first", Meet::ClearFirst, false).await;
}

#[tokio::test]
async fn a_night_that_comes_as_a_removal_clears_a_run_with_the_lock_skipped_has_the_removal_clear_its_deletions_file()
 {
    met("api-runsdeletedmet-clear-first-unlocked", Meet::ClearFirst, true).await;
}
