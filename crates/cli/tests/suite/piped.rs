//! `pipeline`: a project's pipelines that fill a table, set from a file,
//! listed with their steps, shown with their contract and versions, a
//! round's diff printed, paused and removed; and `emit --from`, whose name
//! the pipeline's first step shows.

use crate::Rig;

const BUILDS: &str = r#"name = "Builds"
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

#[tokio::test(flavor = "multi_thread")]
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
        "Builds  fills builds  on",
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
    assert!(rig.run(&["pipeline", "list", "shop"]).await.ok().contains("Builds  fills builds  paused"));
    let gone = rig.run(&["pipeline", "remove", "shop", "Builds"]).await.ok();
    assert_eq!(gone.trim(), "Builds is in the Trash; its table and its rows stay.");
    let none = rig.run(&["pipeline", "list", "shop"]).await.ok();
    assert!(none.contains("shop has no pipeline that fills a table"), "{none}");
}
