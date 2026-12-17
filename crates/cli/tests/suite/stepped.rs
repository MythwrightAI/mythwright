//! A process and a pipeline in detail from the terminal: every definition a process was applied with and its steps
//! with what each came to, a pipeline's rounds a window at a time, and what a pipeline the project runs came to lately.

use serde_json::Value;

use crate::Rig;

const DAYS: &str = "blueprint: days
steps:
  days:
    do: collection.ensure
    with: { name: days, fields: { title: { type: text, required: true } } }
";

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_processs_versions_and_steps_and_a_pipelines_rounds_and_runs_are_said_from_the_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();

    // A blueprint applied twice: two versions, and its one step ended in each run.
    let file = rig.dir.join("days.bp");
    std::fs::write(&file, DAYS).unwrap();
    let applied = rig.run(&["apply", file.to_str().unwrap(), "--project", "shop", "--json"]).await.ok();
    let applied: Value = serde_json::from_str(&applied).unwrap();
    let process = applied["instance"].as_str().unwrap_or_else(|| panic!("{applied}")).to_string();
    std::fs::write(&file, DAYS.replace("required: true", "required: false")).unwrap();
    rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok();
    let versions = rig.run(&["process", "versions", &process]).await.ok();
    assert!(versions.starts_with("version") && versions.contains("Ada"), "{versions}");
    assert_eq!(versions.lines().count(), 3, "two versions under the heads: {versions}");
    let steps = rig.run(&["process", "steps", &process]).await.ok();
    assert!(steps.starts_with("over its latest") && steps.contains("  days"), "{steps}");
    let ran = rig.run(&["pipeline", "ran", "shop", "days"]).await.ok();
    assert!(ran.starts_with("days: last began") && ran.contains("2 times since, 0 failed"), "{ran}");
    let unnamed = rig.run(&["pipeline", "ran", "shop"]).await;
    assert!(unnamed.code != 0 && unnamed.err.contains("say which pipelines"), "{}", unnamed.err);

    // A pipeline that fills a table, its round, read in its window.
    let contract = rig.dir.join("builds.toml");
    std::fs::write(&contract, crate::piped::BUILDS).unwrap();
    rig.run(&["pipeline", "set", "shop", contract.to_str().unwrap()]).await.ok();
    assert!(rig.run(&["pipeline", "rounds", "shop", "Builds"]).await.ok().contains("has had no round yet"));
    let key = rig.run(&["key", "builder", "--scope", "emit:build.ran"]).await.ok();
    let token = key.lines().next().unwrap().to_string();
    rig.run(&["--token", &token, "emit", "build.ran", "name=cli", "secs=201"]).await.ok();
    rig.run(&["--token", &token, "emit", "build.ran", "name=ui", "secs=20"]).await.ok();
    let mut rounds = String::new();
    for _ in 0..200 {
        rounds = rig.run(&["pipeline", "rounds", "shop", "Builds"]).await.ok();
        if rounds.matches("1 added").count() == 2 {
            break;
        }
        rig.run(&["status"]).await.ok();
    }
    assert_eq!(rounds.matches("1 added, 0 changed, 0 removed").count(), 2, "{rounds}");
    let one = rig.run(&["pipeline", "rounds", "shop", "Builds", "--limit", "1"]).await.ok();
    assert!(one.lines().count() == 2 && one.contains("(more: --after "), "{one}");
}
