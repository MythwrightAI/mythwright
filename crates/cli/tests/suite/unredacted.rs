//! What a project's telemetry receives is redacted before anything is kept (card 1122, O8), shown on the daemon as a
//! process of its own: a project's secret and a card number sent over OTLP are in nothing it printed, nothing it said
//! on its error stream and no file of its data folder, once it has stopped; and the rows it made say them masked.
#![cfg(unix)]

use serde_json::Value;

use crate::daemon::Daemon;
use crate::followed::Following;
use crate::scratch;

const SECRET: &str = "sk_live_PLANTED_51Hx9Q";
const CARD: &str = "4111 1111 1111 1111";

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_secret_sent_as_telemetry_is_in_nothing_the_daemon_prints_or_keeps() {
    let mut daemon = Daemon::start("serve").await;
    daemon.run(&["project", "create", "--bare", "Shop"]).await.ok();
    daemon.run(&["project", "environment", "shop", "prod", "add"]).await.ok();
    // The value from a file outside the daemon's folder, taken away once it is kept.
    let outside = scratch("unredacted-secret");
    std::fs::create_dir_all(&outside).unwrap();
    let file = outside.join("stripe");
    std::fs::write(&file, SECRET).unwrap();
    let of = ["--project", "shop", "--environment", "prod"];
    daemon
        .run(&[&["secret", "set", "stripe", "--file", file.to_str().unwrap()][..], &of].concat())
        .await
        .ok();
    std::fs::remove_dir_all(&outside).unwrap();

    let on =
        daemon.run(&["api", "PUT", "/api/projects/shop/telemetry", "--body", r#"{"on":true}"#]).await.ok();
    let on: Value = serde_json::from_str(&on).unwrap_or_else(|_| panic!("{on}"));
    let token = on["token"].as_str().unwrap_or_else(|| panic!("{on}")).to_string();

    // The row is what is waited on: the items' event comes before the fill has written them.
    let mut laid =
        Following::start(&daemon.dir, &daemon.url, &["record", "list", "shop", "logs", "--follow"]);
    let record = serde_json::json!({
        "timeUnixNano": "1700000000000000000", "severityNumber": 17,
        "body": { "stringValue": format!("charge of {CARD} failed with {SECRET}") },
    });
    let body = serde_json::json!({ "resourceLogs": [{ "scopeLogs": [{ "scope": { "name": "app" }, "logRecords": [record] }] }] });
    let answer = crate::client()
        .post(format!("{}/api/otlp/shop/v1/logs", daemon.url))
        .header("content-type", "application/json")
        .bearer_auth(&token)
        .body(serde_json::to_vec(&body).unwrap())
        .send()
        .await
        .unwrap();
    assert!(answer.status().is_success(), "{}", answer.text().await.unwrap_or_default());
    let row = laid.next().await;
    assert!(row.starts_with('+'), "{row}");

    let rows = daemon.run(&["api", "GET", "/api/collections/shop/logs/records"]).await.ok();
    assert!(rows.contains("charge of ‹card› failed with ‹secret›"), "{rows}");

    daemon.stop().await;
    let printed = daemon.printed().await;
    let said = daemon.said();
    for planted in ["PLANTED_51Hx9Q", CARD] {
        assert!(!printed.contains(planted), "printed {planted}:\n{printed}");
        assert!(!said.contains(planted), "said {planted} on its error stream:\n{said}");
        let found = kept_in(&daemon.dir, planted);
        assert!(found.is_empty(), "kept {planted} in:\n{}", found.join("\n"));
    }
}

/// Every file under `dir` holding `planted`. A link is not followed: what
/// it names is read where it is, when that is under `dir`. The one link a
/// daemon makes of its own is its client (`bin`), leading to the program it
/// was started from, which it never writes and does not keep (a copy or a
/// move of a folder carries only the links that were in it); read through it,
/// that program was read and searched once for each planted text, most of
/// what this test took (card 1226). A secret is kept in a file of its own,
/// sealed, which is read here as any file is.
fn kept_in(dir: &std::path::Path, planted: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut left = vec![dir.to_path_buf()];
    while let Some(at) = left.pop() {
        for entry in std::fs::read_dir(&at).into_iter().flatten().flatten() {
            let path = entry.path();
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => left.push(path),
                Ok(kind)
                    if kind.is_file()
                        && std::fs::read(&path)
                            .unwrap_or_default()
                            .windows(planted.len())
                            .any(|window| window == planted.as_bytes()) =>
                {
                    found.push(path.display().to_string());
                }
                _ => {}
            }
        }
    }
    found
}
