//! The insights example's Build-times says whether a measured build began warm or cold (card 1095): builds measured
//! from a warm `target/` and from a cold one are not alike. A build that does not say, and every row from before the
//! column was there, is left empty, which is not cold.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::outside::{key, rows, told};
use crate::rig::Rig;

fn example(file: &str) -> String {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/insights");
    std::fs::read_to_string(folder.join(file)).unwrap()
}

/// Sets a pipeline's contract in the shop: what it answered.
async fn set(rig: &Rig, contract: &str) -> Value {
    let (status, set) = rig
        .call(Method::PUT, "/api/fills/shop", Some(&rig.token), Some(json!({ "contract": contract })))
        .await;
    assert_eq!(status, StatusCode::OK, "{set}");
    set
}

/// The row of Build-times its `run` names.
fn run<'a>(rows: &'a [Value], run: &str) -> &'a Value {
    &rows.iter().find(|row| row["data"]["run"] == run).unwrap_or_else(|| panic!("no row of {run}: {rows:?}"))
        ["data"]
}

#[tokio::test]
async fn a_measured_build_is_kept_warm_or_cold_and_a_row_from_before_the_column_says_neither() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
    rig.board("shop").await;
    rig.send("/api/blueprints", json!({ "source": example("shaping.js"), "file": "shaping.js" })).await;
    // The contract as it was before builds said how they began.
    let now = example("build-times.toml");
    let (before, _) = now.split_once("# Whether a measured build").unwrap();
    set(&rig, before).await;
    let token = key(&rig, &["emit:build.ran"]).await;
    let old = json!({ "run": "r1", "kind": "measured", "built": "everything", "seconds": 600, "result": "passed", "worktree": "main" });
    told(&rig, &token, "build.ran", old, 1).await;

    // Set as it is now, the table is given the column, and the row from before has nothing in it.
    let set_now = set(&rig, &now).await;
    assert!(set_now["said"].to_string().contains("`build-times` was given `warmth`."), "{set_now}");
    for (name, warmth) in [("r2", json!("warm")), ("r3", json!("COLD")), ("r4", json!("lukewarm"))] {
        let said = json!({ "run": name, "kind": "measured", "built": "everything", "seconds": 600, "result": "passed", "worktree": "main", "warmth": warmth });
        told(&rig, &token, "build.ran", said, 1).await;
    }
    let kept = rows(&rig, "build-times").await;
    assert!(run(&kept, "r1").get("warmth").is_none_or(Value::is_null), "{kept:?}");
    assert_eq!(run(&kept, "r1")["title"], "measured everything · main");
    assert_eq!(
        (&run(&kept, "r2")["warmth"], &run(&kept, "r2")["title"]),
        (&json!("warm"), &json!("measured everything · main · warm"))
    );
    assert_eq!(run(&kept, "r3")["warmth"], "cold");
    // Neither warm nor cold is not said, and the row is written.
    assert!(run(&kept, "r4").get("warmth").is_none_or(Value::is_null), "{kept:?}");
    assert_eq!(run(&kept, "r4")["title"], "measured everything · main");
}
