//! A conductor takes up what failed a page at a time, never past its
//! ceiling of decisions in one run: played as the analysts played it, many
//! of what one conductor looks after failing at once, each having stood.
//! Every one is said and told, once, and no run of the conductor fails; the
//! words it kept as owed are said the same way once it is added to the
//! channel, however many they are.

use serde_json::Value;

use crate::Rig;
use crate::conductors::conducted;
use crate::owedwords::{decided, failing, inbox_lines};
use crate::watched::said_in_the_shop;

/// The runs of the shop's conductor since `mark` that failed, each with why.
async fn failed_runs(rig: &Rig, mark: u64) -> Vec<Value> {
    let shops = conducted(rig, "shop").await["process"]["id"].as_str().unwrap().to_string();
    let query =
        journal::EventQuery { topics: "run.failed,run.finished".into(), limit: 10_000, ..Default::default() };
    rig.said(query)
        .await
        .into_iter()
        .filter(|event| event.seq > mark && event.source.instance.as_deref() == Some(shops.as_str()))
        .filter(|event| event.topic == "run.failed" || !event.data["error"].is_null())
        .map(|event| event.data)
        .collect()
}

/// Waits for `many` events on `topics` since `mark`, as long as each comes within a wait of nothing said.
async fn each_of(rig: &Rig, mark: u64, topics: &str, many: usize) {
    let mut follow = rig.follow_after(mark, topics);
    for nth in 0..many {
        crate::soon(&format!("{} of {many} on `{topics}`", nth + 1), follow.next()).await.unwrap();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn five_hundred_failures_at_once_are_each_told_once_and_no_run_of_their_conductor_goes_past_its_ceiling()
 {
    let (rig, ids, mark) = failing("pages-told", 500, true).await;
    each_of(&rig, mark, "process.told", 500).await;
    assert_eq!(said_in_the_shop(&rig, mark).await.len(), 500, "each said once in the shop's channel");
    assert_eq!(decided(&rig, &ids).await, [("told".to_string(), 500)].into());
    assert_eq!(inbox_lines(&rig, &ids, mark).await, 500);
    let failed = failed_runs(&rig, mark).await;
    assert!(failed.is_empty(), "no run of the conductor failed: {}", failed.len());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_hundred_words_kept_as_owed_are_all_said_a_page_at_a_time_once_the_conductor_is_added() {
    let (rig, ids, mark) = failing("pages-owed", 200, false).await;
    each_of(&rig, mark, "process.unsaid", 200).await;
    let joined = rig.mark();
    crate::projectbots::said_by_a_step(&rig, "shop", Some("shop"), "The shop is open.").await;
    each_of(&rig, joined, "process.told", 200).await;
    assert_eq!(said_in_the_shop(&rig, mark).await.len(), 200, "each said once");
    assert_eq!(decided(&rig, &ids).await, [("told".to_string(), 200)].into());
    let failed = failed_runs(&rig, mark).await;
    assert!(failed.is_empty(), "no run of the conductor failed: {}", failed.len());
}
