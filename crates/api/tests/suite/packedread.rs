//! What the runner reads of a run that ended, read the same once the run
//! was packed into its project's archive (`runs::archive`, the design's
//! §4): each reads the run's row, which packing keeps. An instance applied
//! again with the same text is unchanged and runs nothing; a call that
//! changed nothing hands back what its child last gave; a wait on a child
//! that ended reads how it ended and what it gave; and a process that had
//! stood, failing later, is told.

use serde_json::{Value, json};

use crate::Rig;
use crate::apart::{COUNTER, rig};
use crate::watched::its_text_gone;

/// Every run of `project` that has ended packed, whatever its days: as a night does once they are older than the
/// project keeps them whole.
pub(crate) async fn packed(rig: &Rig, project: &str) -> runs::archive::Packed {
    let journal = rig.node().app.journal.clone();
    let (archive, cut) = (runs::archive::Archive::of(&journal), journal.now_ms() + 2 * 86_400_000);
    archive.pack(&journal.of(Some(project)), (project, &runs::archive::Days::utc()), cut, None).await.unwrap()
}

/// Whether `run` is packed.
async fn is_packed(rig: &Rig, run: &str) -> bool {
    rig.read(&format!("/api/runs/{run}")).await.get("archived").is_some()
}

/// What a child gives: `said`; and goes on listening once it has, so that a call of it again finds it there.
const INNER: &str = "blueprint: inner\nsteps:\n  one: { do: noop }\noutputs:\n  said: hello\non:\n  never:\n    event: s.never\n    steps:\n      one: { do: noop }\n";

/// Saves `inner` as the shop's own blueprint.
async fn inner(rig: &Rig) {
    let saved = json!({ "path": "@blueprints/inner.bp", "content": INNER });
    let (status, answer) =
        rig.call(reqwest::Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(saved)).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{answer}");
}

/// The run of `instance` begun by `s.poke`, once it has ended, with its steps.
async fn poked(rig: &Rig, instance: &str) -> Value {
    let mark = rig.mark();
    rig.send("/api/emit/s.poke", json!({ "project": "shop" })).await;
    let own = instance.to_string();
    let ended = rig
        .event("run.finished", |event| {
            event.seq > mark
                && event.data["flow"] == "on.poke"
                && event.source.instance.as_deref() == Some(&own)
        })
        .await;
    rig.read(&format!("/api/runs/{}", ended.source.run.as_deref().unwrap())).await
}

#[tokio::test]
async fn an_instance_applied_again_with_the_same_text_once_its_run_was_packed_is_unchanged_and_runs_nothing()
{
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let asked = json!({ "source": COUNTER, "project": "shop", "key": "counted", "wait": true });
    let applied = rig.send("/api/apply", asked.clone()).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let (instance, run) = (applied["instance"].as_str().unwrap(), applied["run"].as_str().unwrap());
    assert!(packed(&rig, "shop").await.runs >= 1);
    assert!(is_packed(&rig, run).await);

    let again = rig.send("/api/apply", asked).await;
    assert_eq!(
        (again["instance"].as_str(), again["changed"].as_bool()),
        (Some(instance), Some(false)),
        "{again}"
    );
    let runs = rig.read(&format!("/api/runs?instance={instance}")).await;
    assert_eq!(runs["runs"].as_array().unwrap().len(), 1, "{runs}");
}

#[tokio::test]
async fn a_call_that_changed_nothing_hands_back_what_its_child_gave_in_a_run_since_packed() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    inner(&rig).await;
    let parent = "blueprint: parent\npermissions: [blueprints]\nsteps:\n  ready: { do: noop }\non:\n  poke:\n    event: s.poke\n    steps:\n      child: { call: inner }\n";
    let applied = rig.send("/api/apply", json!({ "source": parent, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let instance = applied["instance"].as_str().unwrap().to_string();
    let first = poked(&rig, &instance).await["steps"][0]["output"].clone();
    assert_eq!(first["said"], "hello", "{first}");
    let child = first["instance"].as_str().unwrap().to_string();
    let runs = rig.read(&format!("/api/runs?instance={child}")).await;
    assert!(packed(&rig, "shop").await.runs >= 2, "the parent's runs and its child's");
    assert!(is_packed(&rig, runs["runs"][0]["id"].as_str().unwrap()).await);

    // Called again as it was, the child runs nothing and what it last gave is handed back, from its row.
    let run = poked(&rig, &instance).await;
    assert_eq!(run["status"], "ok", "{run}");
    assert_eq!(run["steps"][0]["output"], first, "{run}");
    let now = rig.read(&format!("/api/runs?instance={child}")).await;
    assert_eq!(now["runs"].as_array().unwrap().len(), 1, "{now}");
    assert_eq!(now["runs"][0]["id"], runs["runs"][0]["id"]);
}

#[tokio::test]
async fn a_wait_on_a_child_that_ended_reads_how_it_ended_and_what_it_gave_once_its_run_was_packed() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    inner(&rig).await;
    let parent = "blueprint: parent\npermissions: [blueprints]\nsteps:\n  kid: { do: start, with: { blueprint: inner, as: kid } }\non:\n  poke:\n    event: s.poke\n    steps:\n      all: { do: wait, with: { ended: [kid] } }\n";
    let applied = rig.send("/api/apply", json!({ "source": parent, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let instance = applied["instance"].as_str().unwrap().to_string();
    // The child is over, stopped, before its run is packed.
    let listed = rig.read("/api/processes?project=shop&limit=100").await;
    let all = listed["instances"].as_array().unwrap();
    let kid =
        all.iter().find(|one| one["parent"] == instance.as_str()).cloned().expect("the child it started");
    let kid_id = kid["id"].as_str().unwrap().to_string();
    rig.send(&format!("/api/processes/{kid_id}/stop"), json!({})).await;
    let stopped = rig.read(&format!("/api/processes/{kid_id}")).await;
    assert_eq!(stopped["instance"]["status"], "stopped", "{stopped}");
    assert!(packed(&rig, "shop").await.runs >= 2);
    let kids = rig.read(&format!("/api/runs?instance={}", kid["id"].as_str().unwrap())).await;
    assert!(is_packed(&rig, kids["runs"][0]["id"].as_str().unwrap()).await, "{kids}");

    let run = poked(&rig, &instance).await;
    let waited = &run["steps"][0]["output"];
    assert_eq!(
        (&waited["ended"]["kid"], &waited["gave"][0]["said"]),
        (&json!("stopped"), &json!("hello")),
        "{run}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_process_that_had_stood_and_whose_runs_were_packed_is_told_when_it_fails() {
    let (mut rig, data) = rig("api-packed-told").await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
    // The project's bot speaks in its channel, so its conductor may say there what failed: else the word is kept
    // as owed and nothing is told (`owedwords.rs`).
    crate::projectbots::said_by_a_step(&rig, "shop", Some("shop"), "The shop is open.").await;
    let applied = rig.send("/api/apply", json!({ "source": COUNTER, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let (counter, run) =
        (applied["instance"].as_str().unwrap().to_string(), applied["run"].as_str().unwrap());
    crate::conductors::listened(&rig, "shop").await;
    assert!(packed(&rig, "shop").await.runs >= 1);
    assert!(is_packed(&rig, run).await);

    // It fails at the next start: it had stood, which its packed run's row says, and so it is told.
    rig.stop().await;
    its_text_gone(&data, &counter);
    let mark = rig.mark();
    rig.start().await;
    let told = rig
        .event("process.told", |event| event.seq > mark && event.data["process"] == counter.as_str())
        .await;
    assert_eq!(told.data["process"], counter.as_str());
}
