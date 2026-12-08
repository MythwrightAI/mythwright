//! What a pipeline that fills a table kept private wrote is read only by
//! whoever may read that table (card 819). A round's run keeps the rows it
//! wrote (its diff, and the row its key named, read by a step), and what
//! set it off may be said in the open: a member who may read runs and not
//! the table reads the round as a run kept from them, by every way a run
//! is read and on the Pipelines page, while a pipeline that fills a table
//! open to them is theirs to read whole.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::filled::{BUILDS, key, said, set, shop};

/// The table `BUILDS` fills, made first and kept to those who hold `private:journal`.
const KEPT: &str = r#"
blueprint: kept-builds
permissions: [projects, records]
steps:
  builds:
    do: collection.ensure
    with:
      name: builds
      reads: private:journal
      fields: { name: { type: text }, seconds: { type: number }, took: { type: text }, result: { type: choice, of: [passed, failed] } }
"#;

/// A pipeline that fills a table open to the project's members.
const DEPLOYS: &str = r#"
name = "Deploys"
fills = "deploys"

[source]
kind = "event"
topic = "deploy.ran"

[sync]
when = "each"

[[fields]]
from = "name"
to = "name"
kind = "text"
"#;

/// What is of the kept rows and nowhere else: a value written, as the table has it.
const MARKED: [&str; 2] = ["3 min 21 s", "\"cli\""];

#[tokio::test]
async fn what_a_pipeline_wrote_to_a_table_kept_private_is_read_whole_only_by_whoever_may_read_that_table() {
    let rig = shop().await;
    let applied = rig.send("/api/apply", json!({ "source": KEPT, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    for contract in [BUILDS, DEPLOYS] {
        let (status, made) = set(&rig, contract).await;
        assert_eq!(status, StatusCode::OK, "{made}");
    }
    let builds = key(&rig, "build.ran").await;
    let first = json!({ "name": "cli", "secs": 201, "result": "passed" });
    said(&rig, &builds, "build.ran", "build.sh", first).await;
    // Said again, its row is found by its key and read by a step, and changed.
    let again = json!({ "name": "cli", "secs": 60, "result": "failed" });
    let round = said(&rig, &builds, "build.ran", "build.sh", again).await;
    let changed = &round["outputs"]["diff"]["changed"][0]["fields"];
    assert_eq!(
        changed["took"],
        json!({ "was": "3 min 21 s", "now": "1 min" }),
        "the owner reads it: {round}"
    );
    let (run, instance) = (round["id"].as_str().unwrap(), round["instance"].as_str().unwrap());
    let deploys = key(&rig, "deploy.ran").await;
    let open = said(&rig, &deploys, "deploy.ran", "deploy.sh", json!({ "name": "web" })).await;

    let member = crate::told::key(&rig, kernel::principal::MEMBER_SCOPES).await;
    let as_member = |path: String| {
        let (rig, member) = (&rig, member.clone());
        async move { rig.call(Method::GET, &path, Some(&member), None).await }
    };
    // Read alone, listed, with its instance, among the project's: when it ran and how, and none of the rows.
    let (status, alone) = as_member(format!("/api/runs/{run}")).await;
    assert_eq!(status, StatusCode::OK, "{alone}");
    assert_eq!((&alone["kept_from"], &alone["outputs"]), (&json!(true), &Value::Null), "{alone}");
    assert_eq!(alone["status"], "ok", "{alone}");
    for path in [
        format!("/api/runs/{run}"),
        format!("/api/runs?instance={instance}"),
        format!("/api/processes/{instance}"),
        "/api/runs?project=shop&limit=100".to_string(),
        "/api/fills?project=shop".to_string(),
        "/api/fills/shop/Builds".to_string(),
        "/api/fills/shop/Builds/rounds".to_string(),
    ] {
        let (status, read) = as_member(path.clone()).await;
        assert_eq!(status, StatusCode::OK, "{path}: {read}");
        for marked in MARKED {
            assert!(!read.to_string().contains(marked), "`{marked}` is read by the member at {path}: {read}");
        }
    }
    // And what a step printed is as a run that is not there.
    let (status, log) = as_member(format!("/api/runs/{run}/steps/had/log")).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{log}");
    // The Pipelines page counts what it may say, and says each round kept.
    let (_, page) = as_member("/api/fills/shop/Builds".to_string()).await;
    assert_eq!(
        page["steps"]["writes"],
        json!({ "added": 0, "changed": 0, "removed": 0, "kept": 2 }),
        "{page}"
    );
    let rounds = page["rounds"].as_array().unwrap();
    assert!(rounds.len() == 2 && rounds.iter().all(|one| one["kept_from"] == true), "{page}");
    // And its Runs, a table of what each round wrote, says when each was and none of the rows (card 1099).
    let (_, window) = as_member("/api/fills/shop/Builds/rounds".to_string()).await;
    let rounds = window["rounds"].as_array().unwrap();
    assert!(
        rounds.len() == 2 && rounds.iter().all(|one| one["kept_from"] == true && one.get("wrote").is_none()),
        "{window}"
    );

    // The open table's round is the member's to read whole.
    let (status, theirs) = as_member(format!("/api/runs/{}", open["id"].as_str().unwrap())).await;
    assert_eq!(status, StatusCode::OK, "{theirs}");
    assert!(theirs.get("kept_from").is_none(), "{theirs}");
    assert_eq!(theirs["outputs"]["diff"]["added"][0]["fields"]["name"], "web", "{theirs}");
    let (_, page) = as_member("/api/fills/shop/Deploys".to_string()).await;
    assert_eq!(page["steps"]["writes"]["added"], 1, "{page}");

    // Given what the table is kept under, a key reads all of it.
    let holds: Vec<&str> =
        kernel::principal::MEMBER_SCOPES.iter().copied().chain(["private:journal"]).collect();
    let trusted = crate::told::key(&rig, &holds).await;
    let (status, whole) = rig.call(Method::GET, &format!("/api/runs/{run}"), Some(&trusted), None).await;
    assert_eq!(status, StatusCode::OK, "{whole}");
    assert_eq!(whole["outputs"]["diff"]["changed"][0]["fields"], *changed, "{whole}");
    let (_, page) = rig.call(Method::GET, "/api/fills/shop/Builds", Some(&trusted), None).await;
    assert_eq!(page["steps"]["writes"]["changed"], 1, "{page}");
}
