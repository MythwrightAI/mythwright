//! A pipeline with a key on a table larger than a blueprint's memory (card
//! 843): the round finds the row its key names a window at a time, through
//! the daemon (`rows.keyed`), and never has the table whole in hand. A
//! round that read every row into the script was stopped for asking more
//! than its memory (64 MB) once the rows together came to more.

use kernel::Principal;
use serde_json::{Map, Value, json};

use crate::filled::{key, said, set, shop};

/// Builds, each known by its name, each with what it printed.
const LOGS: &str = r#"
name = "Logs"
fills = "logs"

[source]
kind = "event"
topic = "test.ran"

[sync]
when = "each"
key = "name"

[[fields]]
from = "name"
to = "name"
kind = "text"

[[fields]]
from = "printed"
to = "printed"
kind = "text"
"#;

/// How many rows, and how much each printed: together more than a blueprint may hold (64 MB).
const ROWS: usize = 1_200;
const PRINTED: usize = 60_000;

#[tokio::test]
async fn a_keyed_pipeline_changes_the_row_its_key_names_in_a_table_larger_than_a_blueprints_memory() {
    let rig = shop().await;
    let token = key(&rig, "test.ran").await;
    let (status, made) = set(&rig, LOGS).await;
    assert_eq!(status.as_u16(), 200, "{made}");
    // The table the pipeline made, filled as many rounds would have filled it.
    let records = &rig.node().app.studio.records;
    let printed = "x".repeat(PRINTED);
    for nth in 0..ROWS {
        let mut fields = Map::new();
        fields.insert("name".into(), json!(format!("test {nth:05}")));
        fields.insert("printed".into(), json!(printed));
        records.add("shop", "logs", fields, &Principal::system(), None).await.unwrap();
    }
    let round =
        said(&rig, &token, "test.ran", "tests.sh", json!({ "name": "test 00600", "printed": "passed" }))
            .await;
    assert_eq!(round["status"], "ok", "{}", Value::String(round["error"].to_string()));
    let outputs = &round["outputs"];
    assert_eq!((&outputs["added"], &outputs["changed"]), (&json!(0), &json!(1)), "{outputs}");
    // And one its key names nowhere is added.
    let round =
        said(&rig, &token, "test.ran", "tests.sh", json!({ "name": "test new", "printed": "ok" })).await;
    assert_eq!(round["outputs"]["added"], json!(1), "{}", round["error"]);
}
