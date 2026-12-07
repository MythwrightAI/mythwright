//! What a pipeline that fills a table says it read and wrote is what it
//! did (cards 996 and 1000): a value of a choice whose words have spaces
//! in them is kept, as the table writes its choices, and the Writes step
//! of a pipeline fed by events counts every row its rounds wrote to
//! whoever may read the table, though the events are not theirs to hear.

use reqwest::Method;
use serde_json::{Value, json};

use crate::filled::{key, said, set, shop};

/// What was measured at rest, each said as an event, `what` a choice whose options have spaces in them.
const RESTS: &str = r#"
name = "Rest rates"
fills = "rest-rates"

[source]
kind = "event"
topic = "rest.measured"

[sync]
when = "each"
history = true

[[fields]]
from = "title"
to = "title"
kind = "text"

[[fields]]
from = "what"
to = "what"
kind = "choice"
of = ["daemon", "daemon with a page", "page"]

[[fields]]
from = "ms_a_minute"
to = "ms_a_minute"
kind = "number"
"#;

/// The one pipeline of the shop, as the list of its pipelines says it to `token` since a day before now.
async fn listed(rig: &crate::Rig, token: &str) -> Value {
    let since = rig.node().app.journal.now_ms() - 86_400_000;
    let path = format!("/api/fills?project=shop&since={since}");
    let (status, read) = rig.call(Method::GET, &path, Some(token), None).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{read}");
    read["pipelines"][0].clone()
}

/// A key that reads and writes rows and the board and reads channels, and may hear no blueprint's events: as an
/// agent from outside is enrolled (`mw agent enrol`), the one that listed the owner's pipelines (card 1000).
async fn rows_reader(rig: &crate::Rig) -> String {
    crate::told::key(rig, &["board", "records", "channels:read"]).await
}

#[tokio::test]
async fn a_choice_whose_words_have_spaces_is_kept_in_the_row_and_nothing_is_refused() {
    let rig = shop().await;
    let (status, made) = set(&rig, RESTS).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{made}");
    let token = key(&rig, "rest.measured").await;
    let measured = json!({ "title": "a page open", "what": "daemon with a page", "ms_a_minute": 120 });
    let round = said(&rig, &token, "rest.measured", "restmeasures.py", measured).await;
    assert_eq!(round["status"], "ok", "{round}");
    let read = rig.read("/api/collections/shop/rest-rates/records").await;
    let rows: Vec<Value> =
        read["records"].as_array().unwrap().iter().map(|row| row["data"].clone()).collect();
    assert_eq!(rows.len(), 1, "{rows:?}");
    // Kept as the table writes every choice: lowercase words joined by dashes.
    assert_eq!(rows[0]["what"], json!("daemon-with-a-page"), "{rows:?}\n{round}");
    assert_eq!(round["outputs"]["refused"], json!([]), "{round}");
    let one = listed(&rig, &rig.token).await;
    assert_eq!(
        (
            &one["steps"]["reads"]["today"],
            &one["steps"]["reads"]["refused"],
            &one["steps"]["writes"]["added"]
        ),
        (&json!(1), &json!(0), &json!(1)),
        "{one}"
    );
    // A value none of the choices is is left out of the row, and counted as refused by whoever reads the table.
    let wrong = json!({ "title": "a window open", "what": "window", "ms_a_minute": 90 });
    let round = said(&rig, &token, "rest.measured", "restmeasures.py", wrong).await;
    assert_eq!(
        round["outputs"]["refused"],
        json!([{ "field": "what", "why": "`window` is none of daemon, daemon with a page, page" }]),
        "{round}"
    );
    for reader in [rig.token.clone(), rows_reader(&rig).await] {
        let one = listed(&rig, &reader).await;
        assert_eq!(
            (
                &one["steps"]["reads"]["today"],
                &one["steps"]["reads"]["refused"],
                &one["steps"]["writes"]["added"]
            ),
            (&json!(2), &json!(1), &json!(2)),
            "{one}"
        );
    }
}

#[tokio::test]
async fn the_writes_of_a_pipeline_fed_by_events_count_each_row_its_rounds_wrote_to_whoever_reads_the_table() {
    let rig = shop().await;
    let (status, made) = set(&rig, RESTS).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{made}");
    let token = key(&rig, "rest.measured").await;
    for (at, what) in ["daemon", "page", "daemon", "page"].into_iter().enumerate() {
        let measured = json!({ "title": format!("measure {at}"), "what": what, "ms_a_minute": 100 + at });
        let round = said(&rig, &token, "rest.measured", "restmeasures.py", measured).await;
        assert_eq!(round["outputs"]["added"], json!(1), "{round}");
    }
    // Said alike to the owner and to whoever reads the table and may not hear the events that filled it.
    for reader in [rig.token.clone(), rows_reader(&rig).await] {
        let one = listed(&rig, &reader).await;
        let steps = &one["steps"];
        assert_eq!(
            (&steps["reads"]["today"], &steps["writes"]["added"], &steps["writes"]["changed"]),
            (&json!(4), &json!(4), &json!(0)),
            "{one}"
        );
    }
}
