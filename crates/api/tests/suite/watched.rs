//! What a conductor does with a failure it looks after: what had stood is
//! told once, in its project's channel without why and in the inbox of
//! whoever applied it with why; what never stood is let be and said
//! nowhere; what failed before conductors first ran here, with nothing
//! looking after it, is listed and never decided. Played on the factory
//! the program from before the conductors left (`fixtures/conducted`),
//! whose shop runs a package's blueprint that had stood.

use serde_json::{Value, json};

use crate::Rig;
use crate::conducted::taken_up_with;
use crate::conductors::conducted;

/// The shop's live process of a package's blueprint, as the program from before left it: the one
/// at the top whose blueprint is no `std/` one nor the suite's own.
async fn the_packages(rig: &Rig) -> Value {
    let all = rig.read("/api/instances?project=shop&roots=true&limit=0").await;
    let found = all["instances"].as_array().unwrap().iter().find(|one| {
        let name = one["blueprint"].as_str().unwrap_or_default();
        name.contains('/') && !name.starts_with("std/") && one["key"] != "broken"
    });
    found.unwrap_or_else(|| panic!("no package's process: {all}")).clone()
}

/// What the shop's conductor said in its channel since `mark`.
async fn said_in_the_shop(rig: &Rig, mark: u64) -> Vec<Value> {
    let query = journal::EventQuery { topics: "channel.message".into(), limit: 10_000, ..Default::default() };
    let all = rig.said(query).await;
    all.into_iter()
        .filter(|event| event.seq > mark && event.data["author"] == "conductor:shop")
        .filter(|event| {
            event.data["said_by"]["blueprint"].as_str().is_some_and(|by| by.starts_with("std/conductor"))
        })
        .map(|event| event.data)
        .collect()
}

/// The lines of the signed-in owner's inbox about `id`.
async fn told_of(rig: &Rig, id: &str) -> Vec<Value> {
    let inbox = rig.read("/api/inbox?all=true").await;
    inbox["lines"].as_array().unwrap().iter().filter(|line| line["about"] == id).cloned().collect()
}

/// Checks that the failure `id` was told once, and how.
async fn told_once(rig: &Rig, id: &str, mark: u64) {
    rig.event("process.told", |event| event.seq > mark && event.data["process"] == id).await;
    let said = said_in_the_shop(rig, mark).await;
    assert_eq!(said.len(), 1, "said once in the shop's channel: {said:?}");
    let body = said[0]["body"].as_str().unwrap();
    assert!(body.ends_with("failed."), "its name and that it failed: {body}");
    let row = rig.read(&format!("/api/instances/{id}")).await;
    let why = row["instance"]["error"].as_str().unwrap();
    assert!(!body.contains(why), "never why, in the channel: {body}");
    let lines = told_of(rig, id).await;
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0]["says"].as_str().unwrap().contains(why),
        "why, in the inbox of whoever applied it: {lines:?}"
    );
    assert_eq!(
        (row["instance"]["decided"].as_str(), row["instance"]["supervisor"].is_string()),
        (Some("told"), true)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_failed_as_the_upgrade_started_having_stood_is_told_once_and_what_failed_before_is_listed_and_never_told()
 {
    // The package taken away before this program first starts: its process fails as the runner takes
    // everything up, before any conductor is there, and nothing looks after it.
    let (mut rig, _before, _data) = taken_up_with("api-watched-upgrade", false).await;
    conducted(&rig, "shop").await;
    let id = the_packages(&rig).await["id"].as_str().unwrap().to_string();
    told_once(&rig, &id, 0).await;
    // What had failed before conductors first ran here is listed, and decided by nobody.
    let shop = rig.read("/api/conductors/shop").await;
    let before: Vec<&Value> =
        shop["failed_before"].as_array().unwrap().iter().map(|one| &one["key"]).collect();
    assert_eq!(before, [&json!("broken")], "{shop}");
    assert_eq!(rig.count_of("process.let_be").await + rig.count_of("process.told").await, 1);

    // Started again, nothing more is told.
    let mark = rig.mark();
    rig.restart().await;
    let factorys = conducted(&rig, "@").await["process"]["id"].as_str().unwrap().to_string();
    rig.event("run.finished", |event| {
        event.seq > mark
            && event.data["flow"] == "on.started"
            && event.source.instance.as_deref() == Some(factorys.as_str())
    })
    .await;
    let shops = conducted(&rig, "shop").await["process"]["id"].as_str().unwrap().to_string();
    rig.event("run.finished", |event| {
        event.seq > mark
            && event.data["flow"] == "on.started"
            && event.source.instance.as_deref() == Some(shops.as_str())
    })
    .await;
    assert!(said_in_the_shop(&rig, mark).await.is_empty());
    assert_eq!(told_of(&rig, &id).await.len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_process_looked_after_that_had_stood_failing_at_a_later_start_is_told_once_by_its_conductor() {
    let (mut rig, _before, data) = taken_up_with("api-watched-later", true).await;
    let shops = conducted(&rig, "shop").await;
    let process = the_packages(&rig).await;
    let id = process["id"].as_str().unwrap().to_string();
    assert_eq!(process["supervisor"], shops["process"]["id"], "looked after as it was taken up");
    // Its package taken away between two starts.
    rig.stop().await;
    let package = process["blueprint"].as_str().unwrap().split('/').next().unwrap().to_string();
    std::fs::remove_dir_all(data.join("extensions").join(package)).unwrap();
    let mark = rig.mark();
    rig.start().await;
    told_once(&rig, &id, mark).await;
    let row = rig.read(&format!("/api/instances/{id}")).await;
    assert_eq!(row["instance"]["supervisor"], shops["process"]["id"], "its own: nothing taken over");
}

#[tokio::test]
async fn a_process_that_failed_on_its_first_run_is_let_be_and_said_nowhere() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop" })).await;
    rig.send("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
    conducted(&rig, "shop").await;
    let mark = rig.mark();
    // It fails on its first run: what only a conductor may do is refused it.
    let broken = "blueprint: broken\nsteps:\n  one: { do: process.owed, with: {} }\n";
    let applied = rig.send("/api/apply", json!({ "source": broken, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "failed", "{applied}");
    let id = applied["instance"].as_str().unwrap().to_string();
    rig.event("process.let_be", |event| event.seq > mark && event.data["process"] == id.as_str()).await;
    let row = rig.read(&format!("/api/instances/{id}")).await;
    assert_eq!(row["instance"]["decided"], "nothing", "{row}");
    assert!(said_in_the_shop(&rig, mark).await.is_empty());
    assert!(told_of(&rig, &id).await.is_empty());
    let listed = rig.read("/api/conductors/shop").await;
    assert!(
        listed["failed_first"].as_array().unwrap().iter().any(|one| one["id"] == id.as_str()),
        "{listed}"
    );
}
