//! A project's captured exports through `mw` (card 1120, O6): switched on with `mw api` in its setting, and a window
//! downloaded with `mw api GET`, printed as it came, a request a line, never read as one value and printed again, so
//! that what it prints is the file a tool that replays OTLP's JSON reads.

use serde_json::Value;

use crate::Rig;

#[tokio::test]
async fn a_window_of_captures_is_printed_by_mw_api_a_request_a_line_as_it_came() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "shop"]).await.ok();
    let on = rig.run(&["api", "PUT", "/api/projects/shop/telemetry", "--body", r#"{"on": true}"#]).await.ok();
    let on: Value = serde_json::from_str(&on).unwrap_or_else(|_| panic!("{on}"));
    let token = on["token"].as_str().unwrap_or_else(|| panic!("{on}")).to_string();
    let set = rig.run(&["api", "PUT", "/api/otlp/shop", "--body", r#"{"capture": {"on": true}}"#]).await.ok();
    assert!(set.contains("\"capture\""), "{set}");
    for body in ["disk full", "disk still full"] {
        let record = serde_json::json!({ "timeUnixNano": "1700000000000000000", "severityNumber": 17, "body": { "stringValue": body } });
        let sent = serde_json::json!({ "resourceLogs": [{ "scopeLogs": [{ "scope": { "name": "app" }, "logRecords": [record] }] }] });
        let answer = crate::client()
            .post(format!("{}/api/otlp/shop/v1/logs", rig.url))
            .header("content-type", "application/json")
            .bearer_auth(&token)
            .body(serde_json::to_vec(&sent).unwrap())
            .send()
            .await
            .unwrap();
        assert!(answer.status().is_success());
        // One request kept: printed as the one line it is.
        let printed =
            rig.run(&["api", "GET", "/api/projects/shop/telemetry/captured?signal=logs"]).await.ok();
        assert!(printed.ends_with('\n') && !printed.ends_with("\n\n"), "{printed:?}");
        let last: Value = serde_json::from_str(printed.lines().last().unwrap()).unwrap();
        assert_eq!(last["resourceLogs"][0]["scopeLogs"][0]["logRecords"][0]["body"]["stringValue"], body);
    }
    let printed = rig.run(&["api", "GET", "/api/projects/shop/telemetry/captured?signal=logs"]).await.ok();
    assert_eq!(printed.lines().count(), 2, "{printed}");
    let said = rig.run(&["api", "GET", "/api/otlp/shop"]).await.ok();
    let said: Value = serde_json::from_str(&said).unwrap();
    assert_eq!(
        (&said["captured"]["on"], &said["captured"]["files"]),
        (&Value::Bool(true), &Value::from(1)),
        "{said}"
    );
}
