//! A project's conductor that fails while the daemon runs is given a new
//! one at once by the factory's, not at the next start; and one that fails
//! as it begins is not made again and again: past `again_most` failures
//! within `again_within` (the factory's conductor's settings), none is made
//! until the next start, and why is said.

use serde_json::json;

use crate::Rig;
use crate::apart::COUNTER;
use crate::conductors::conducted;

/// The shop's conductors, by their status.
async fn shops_conductors(rig: &Rig) -> Vec<(String, String)> {
    let all = rig.read("/api/processes?project=shop&roots=true&limit=0").await;
    all["instances"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["key"] == "conductor")
        .map(|one| {
            (
                one["id"].as_str().unwrap_or_default().to_string(),
                one["status"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_projects_conductor_that_fails_while_the_daemon_runs_is_given_again_at_once_and_held_past_its_failures()
 {
    // Three decisions a run at most: a project's conductor taking up more than one process as it first runs fails
    // there, as it begins, every time; the factory's own runs here take three at most.
    let rig = Rig::with("api-conductor-again", |config, _| config.most_decided = Some(3)).await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let first = conducted(&rig, "shop").await["process"]["id"].as_str().unwrap().to_string();
    for nth in 0..2 {
        let asked =
            json!({ "source": COUNTER, "project": "shop", "key": format!("counter-{nth}"), "wait": true });
        let applied = rig.send("/api/apply", asked).await;
        assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    }
    // Its conductor stopped, what it looked after is nobody's live; a project made after has the factory's give
    // the shop one again, which fails as it takes those up.
    let mark = rig.mark();
    rig.node().app.engine.stop(&first).await.unwrap();
    rig.send("/api/projects", json!({ "name": "Yard", "set_up": false })).await;
    let mut follow = rig.follow_after(mark, "instance.finished");
    let mut failed = Vec::new();
    while failed.len() < 3 {
        let event = crate::soon("a conductor of the shop to fail", follow.next()).await.unwrap();
        // Only the shop's conductor has anything to take up, so only it fails.
        if event.data["key"] == "conductor" && event.data["status"] == "failed" {
            failed.push(event.source.instance.clone().unwrap_or_default());
        }
    }
    // Each failure was decided by the factory's, which gave the shop one again at once, until the third.
    let factorys = conducted(&rig, "@").await["process"]["id"].as_str().unwrap().to_string();
    let last = failed.last().cloned().unwrap();
    rig.event("process.let_be", |event| event.data["process"] == last.as_str()).await;
    rig.event("run.finished", |event| {
        event.source.instance.as_deref() == Some(factorys.as_str())
            && event.data["flow"] == "on.failed"
            && event.seq > mark
    })
    .await;
    let now = shops_conductors(&rig).await;
    let failing: Vec<&(String, String)> = now.iter().filter(|(_, status)| status == "failed").collect();
    assert_eq!(failing.len(), 3, "given again at once twice, and held at the third: {now:?}");
    assert!(
        !now.iter().any(|(_, status)| status == "active"),
        "none is made again past its failures: {now:?}"
    );
}
