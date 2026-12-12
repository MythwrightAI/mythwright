//! `std/runs-kept` 2 raced against 1 (card 1042): 2 is 1 that, once a
//! night's packing has ended, asks `runs.delete`, which deletes nothing
//! before the factory said it would, fourteen days after the first night
//! that finds runs due. Everything 1 does, 2 is to do the same.
//!
//! The same work is played twice, each in a factory of its own on a clock
//! the test moves, whose projects' conductors apply the version raced
//! (`Config::runs_kept_at`): 1 as it last shipped (`raced/runs-kept1.js`,
//! loaded as the factory's own under a version of its own), and 2 as it
//! last shipped the same way (`raced/runs-kept2.js`). A project that keeps its runs whole for a day and deletes them
//! after two, a process of it poked twice, and five nights. Counted and
//! never scored: what each night packed, and each run of the project and
//! whether it is packed. They are to come out the same but for what 2
//! adds: its nights' runs have a step more, `runs.delete`; and on the
//! fourth night it finds runs due, says from which day it deletes them,
//! and deletes none.
//!
//! And `std/runs-kept` 3 raced against 2 (card 951 O4) on the same work:
//! 3 is 2 that, once a project's night has deleted, asks `fill.expire`,
//! which sends to the Trash the rows of its tables past their contract's
//! `[keep]`. On a project none of whose pipelines says `[keep]`, it is to
//! pack and delete as 2 did, and send nothing.

use std::sync::Arc;
use std::time::Duration;

use kernel::ManualClock;
use serde_json::{Value, json};

use crate::Rig;
use crate::runskept::{keeper, listening, said_in_its_file};

const HOUR: Duration = Duration::from_secs(3600);

/// What one way came to: each night's packing, the project's runs, and what 2 said of deleting.
async fn played(way: &str) -> (Vec<Value>, (usize, usize), Vec<Value>) {
    let raced = match way {
        "1" => Some(("1", include_str!("raced/runs-kept1.js"))),
        "2r" => Some(("2", include_str!("raced/runs-kept2.js"))),
        _ => None,
    };
    let clock = ManualClock::new();
    let (moved, version) = (clock.clone(), raced.map(|(was, _)| format!("{was}r")));
    let rig = Rig::owned(
        Rig::with(&format!("api-runskeptraced-{way}"), move |config, _| {
            config.clock = Some(Arc::new(moved));
            config.runs_kept_at = version;
        })
        .await,
    )
    .await;
    if let Some((was, text)) = raced {
        let source = text.replacen(&format!("version: \"{was}\""), &format!("version: \"{was}r\""), 1);
        let loaded = rig.send("/api/blueprints", json!({ "source": source })).await;
        assert_eq!(loaded["version"], format!("{was}r"), "{loaded}");
    }
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let applied =
        said_in_its_file(&rig, "shop", "whole_days = 1\ndeleted_days = 2\nat = \"03:00 UTC\"").await;
    assert!(applied.get("error").is_none(), "{applied}");
    listening(&rig, &clock, "shop", "03:00 UTC").await;
    let kept = keeper(&rig, "shop").await;
    let wanted = match raced {
        Some((was, _)) => format!("std/runs-kept@{was}r"),
        None => "std/runs-kept".to_string(),
    };
    assert!(kept["blueprint"].as_str().unwrap().starts_with(wanted.as_str()), "{kept}");
    let id = kept["id"].as_str().unwrap().to_string();
    let instance = crate::runsdeleted::poking(&rig).await;
    crate::runsdeleted::poke(&rig, &instance).await;
    crate::runsdeleted::poke(&rig, &instance).await;

    let (mut nights, mut deleting) = (Vec::new(), Vec::new());
    for night in 1..=5 {
        let mark = rig.mark();
        clock.advance(if night == 1 { 3 * HOUR } else { 24 * HOUR });
        let own = id.clone();
        let ended = rig
            .event("run.finished", |event| {
                event.seq > mark && event.source.instance.as_deref() == Some(own.as_str())
            })
            .await;
        let run = rig.read(&format!("/api/runs/{}", ended.source.run.as_deref().unwrap())).await;
        let mut said = run["outputs"].clone();
        deleting.extend(said.as_object_mut().and_then(|said| said.remove("deleted")));
        // What 3 sent to the Trash of the project's rows, beside: none here, where no pipeline keeps rows so long.
        if let Some(rows) = said.as_object_mut().and_then(|said| said.remove("rows")) {
            assert_eq!(rows["rows"], 0, "{rows}");
        }
        // A night's own run of 2 has a step more, `runs.delete`, which is packed with it: its steps are not raced.
        nights.push(json!({ "runs": said["runs"], "parts": said["parts"] }));
    }
    let listed = rig.read("/api/runs?project=shop&limit=500").await;
    let mut packed = 0;
    let runs = listed["runs"].as_array().unwrap();
    for run in runs {
        let id = run["id"].as_str().unwrap();
        packed += usize::from(rig.read(&format!("/api/runs/{id}")).await.get("archived").is_some());
    }
    (nights, (runs.len(), packed), deleting)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn runs_kept_2_packs_as_1_did_and_deletes_nothing_before_the_wait_it_says() {
    let (one, two) = (played("1").await, played("2r").await);
    assert_eq!(one.0, two.0, "each night packed the same");
    assert_eq!(one.1, two.1, "the same runs, as many packed");
    assert!(two.0.iter().any(|night| night["runs"].as_u64() > Some(0)), "{:?}", two.0);
    assert!(one.2.is_empty(), "1 deletes nothing: {:?}", one.2);
    // 2 deleted nothing; the fourth night found runs due and said from when.
    assert!(two.2.iter().all(|night| night["runs"] == 0), "{:?}", two.2);
    assert!(
        two.2[3]["deleting_from"].as_i64().is_some() && two.2[2].get("deleting_from").is_none(),
        "{:?}",
        two.2
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn runs_kept_3_packs_and_deletes_as_2_did_where_no_pipeline_keeps_its_rows_for_days() {
    let (two, three) = (played("2r").await, played("3").await);
    assert_eq!(two.0, three.0, "each night packed the same");
    assert_eq!(two.1, three.1, "the same runs, as many packed");
    assert_eq!(two.2, three.2, "and deleted the same");
}
