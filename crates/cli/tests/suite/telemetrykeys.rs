//! A project's service keys through `mw` (card 1121, O7): made, listed and withdrawn with `mw api` as the project's
//! telemetry switch is, the key printed once; one made by hand with `mw key --scope`, holding what one holds, is listed
//! as one; and `mw keys` lists each among its maker's keys.

use serde_json::Value;

use crate::Rig;

#[tokio::test]
async fn a_service_key_is_made_listed_and_withdrawn_through_mw_api_and_one_made_by_hand_is_the_same() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "shop"]).await.ok();
    rig.run(&["api", "PUT", "/api/projects/shop/telemetry", "--body", r#"{"on": true}"#]).await.ok();
    let made = rig
        .run(&["api", "POST", "/api/projects/shop/telemetry/keys", "--body", r#"{"service": "checkout"}"#])
        .await
        .ok();
    let made: Value = serde_json::from_str(&made).unwrap();
    let token = made["token"].as_str().unwrap_or_else(|| panic!("no key printed: {made}")).to_string();
    assert_eq!(made["name"], "otel-shop/checkout", "{made}");
    // By hand, holding what a service's key holds.
    let scopes = ["emit:otel.spans.shop/web", "emit:otel.metrics.shop/web", "emit:otel.logs.shop/web"];
    let mut asked = vec!["key", "web-by-hand"];
    for scope in &scopes {
        asked.extend(["--scope", scope]);
    }
    rig.run(&asked).await.ok();
    let keys = rig.run(&["keys"]).await.ok();
    assert!(keys.contains("otel-shop/checkout") && keys.contains("web-by-hand"), "{keys}");
    let said = rig.run(&["api", "GET", "/api/projects/shop/telemetry"]).await.ok();
    assert!(!said.contains(&token), "the key is printed once: {said}");
    let said: Value = serde_json::from_str(&said).unwrap();
    let services: Vec<&str> =
        said["services"].as_array().unwrap().iter().filter_map(|one| one["service"].as_str()).collect();
    assert_eq!(services, ["checkout", "web"], "{said}");
    // Withdrawn alone; a second time it says there is none.
    rig.run(&["api", "DELETE", "/api/projects/shop/telemetry/keys/checkout"]).await.ok();
    let said: Value =
        serde_json::from_str(&rig.run(&["api", "GET", "/api/projects/shop/telemetry"]).await.ok()).unwrap();
    assert_eq!(said["services"].as_array().map(Vec::len), Some(1), "{said}");
    assert_eq!(said["key"]["out"], true, "the project's key goes on: {said}");
    let again = rig.run(&["api", "DELETE", "/api/projects/shop/telemetry/keys/checkout"]).await;
    assert!(again.code != 0 && again.err.contains("has no key for the service `checkout`"), "{}", again.err);
}
