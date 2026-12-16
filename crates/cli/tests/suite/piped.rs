//! `pipeline`: a project's pipelines that fill a table, set from a file,
//! listed with their steps, shown with their contract and versions, a
//! round's diff printed, paused and removed; and `emit --from`, whose name
//! the pipeline's first step shows. Each is listed by what it does, what
//! sets it off and what it writes (`build.ran → builds`), and those the
//! project's triggers run beside them (`by hand → pipelines/gates`).

use crate::Rig;

pub(crate) const BUILDS: &str = r#"name = "Builds"
fills = "builds"

[source]
kind = "event"
topic = "build.ran"

[sync]
when = "each"

[[fields]]
from = "name"
to = "name"
kind = "text"

[[fields]]
from = "secs"
to = "took"
kind = "text"
change = "duration"
"#;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_pipeline_is_set_from_a_file_and_listed_with_where_its_rows_came_from_and_a_round_shows_what_it_wrote()
 {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let file = rig.dir.join("builds.toml");
    std::fs::write(&file, BUILDS).unwrap();
    let set = rig.run(&["pipeline", "set", "shop", file.to_str().unwrap()]).await;
    assert_eq!(set.ok().trim(), "Builds is set.");
    let wrong = rig.dir.join("wrong.toml");
    std::fs::write(&wrong, BUILDS.replace("when = \"each\"", "when = \"every 1h\"")).unwrap();
    let refused = rig.run(&["pipeline", "set", "shop", wrong.to_str().unwrap()]).await;
    assert!(
        refused.code != 0 && refused.err.contains("not yet: a pipeline is filled as each event comes"),
        "{}",
        refused.err
    );

    let key = rig.run(&["key", "builder", "--scope", "emit:build.ran"]).await.ok();
    let token = key.lines().next().unwrap().to_string();
    let mut ended = rig.node.as_ref().unwrap().app.journal.follow_every(Default::default(), "run.finished");
    let said = rig
        .run(&["--token", &token, "emit", "build.ran", "--from", "build.sh", "name=cli", "secs=201"])
        .await;
    assert!(said.ok().starts_with("said build.ran"));
    let round = crate::soon("the round the build began", async {
        loop {
            let run = ended.next().await.unwrap();
            if run.data["flow"] == "on.heard" {
                return run.source.run.clone().unwrap();
            }
        }
    })
    .await;

    let listed = rig.run(&["pipeline", "list", "shop"]).await.ok();
    for line in [
        "Builds  build.ran → builds  on",
        "1 Source  event build.ran, said by Ada (with the key builder), from build.sh on test-device",
        "3 Shapes  contract v1 · 2 fields",
        "4 Writes  +1 added  ~0 changed  -0 removed · 0 failed",
    ] {
        assert!(listed.contains(line), "{line}\n{listed}");
    }
    let shown = rig.run(&["pipeline", "show", "shop", "Builds"]).await.ok();
    assert!(shown.contains("topic = \"build.ran\"") && shown.contains("v1 by Ada"), "{shown}");
    let diff = rig.run(&["pipeline", "round", &round]).await.ok();
    assert!(diff.contains("    name: cli") && diff.contains("    took: 3 min 21 s"), "{diff}");

    assert_eq!(rig.run(&["pipeline", "pause", "shop", "Builds"]).await.ok().trim(), "Builds is paused.");
    assert!(rig.run(&["pipeline", "list", "shop"]).await.ok().contains("Builds  build.ran → builds  paused"));
    let gone = rig.run(&["pipeline", "remove", "shop", "Builds"]).await.ok();
    assert_eq!(gone.trim(), "Builds is in the Trash; its table and its rows stay.");
    let none = rig.run(&["pipeline", "list", "shop"]).await.ok();
    assert!(none.contains("shop has no pipeline yet"), "{none}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_pipelines_a_projects_triggers_run_are_listed_beside_those_that_fill_by_what_sets_each_off_and_what_it_runs()
 {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let applied = rig
        .run(&["apply", "std/pipeline", "--project", "shop", "--param", "project=shop", "--environment", ""])
        .await;
    assert_eq!(applied.code, 0, "{}", applied.err);
    let added = rig.run(&["record", "add", "shop", "triggers", "pipeline=pipelines/gates", "on=hand"]).await;
    assert_eq!(added.code, 0, "{}", added.err);
    let listed = rig.run(&["pipeline", "list", "shop"]).await.ok();
    assert!(listed.contains("gates  by hand → pipelines/gates  on"), "{listed}");
    let file = rig.dir.join("builds.toml");
    std::fs::write(&file, BUILDS).unwrap();
    rig.run(&["pipeline", "set", "shop", file.to_str().unwrap()]).await.ok();
    let listed = rig.run(&["pipeline", "list", "shop"]).await.ok();
    let (fills, runs) = (listed.find("Builds  build.ran → builds  on"), listed.find("gates  by hand"));
    assert!(fills.is_some() && runs.is_some() && fills < runs, "{listed}");
}

const SAMPLES: &str = r#"name = "Samples"

[retain]
table = "builds"
days = 30
when = "every 6h"
"#;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_pipeline_that_keeps_a_table_to_its_last_days_is_set_from_a_file_and_listed_by_what_it_keeps() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let file = rig.dir.join("samples.toml");
    std::fs::write(&file, SAMPLES).unwrap();
    let set = rig.run(&["pipeline", "set", "shop", file.to_str().unwrap()]).await;
    assert_eq!(set.ok().trim(), "Samples is set.");
    let listed = rig.run(&["pipeline", "list", "shop"]).await.ok();
    for line in [
        "Samples  every 6h → builds  on",
        "1 Source  kept every 6h; not kept yet",
        "3 Shapes  contract v1 · its last 30 days, by when each row was made, the rest to the Trash",
        "4 Writes  -0 removed · 0 failed",
    ] {
        assert!(listed.contains(line), "{line}\n{listed}");
    }
    let wrong = rig.dir.join("wrong.toml");
    std::fs::write(&wrong, SAMPLES.replace("every 6h", "watch")).unwrap();
    let refused = rig.run(&["pipeline", "set", "shop", wrong.to_str().unwrap()]).await;
    assert!(refused.code != 0 && refused.err.contains("`[retain] when` is `watch`"), "{}", refused.err);
    let help = rig.run(&["help", "pipeline"]).await.ok();
    assert!(help.contains("[retain]") && help.contains("deletes = \"trash\""), "{help}");
}
