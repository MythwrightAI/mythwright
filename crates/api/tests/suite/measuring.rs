//! A project's measuring key (card 950): made as its insights are switched on, by whoever switched them on, able to say
//! the project's own measure topics and refused every other, kept where `measure` and the project's agents find it,
//! and withdrawn with its file once every insight of the project is off.

use reqwest::{Method, StatusCode};
use serde_json::json;

use crate::filled::shop;
use crate::insights::switch;

#[tokio::test]
async fn the_measuring_key_says_its_projects_measure_topics_and_is_refused_every_other() {
    let rig = shop().await;
    rig.send("/api/projects", json!({ "name": "Yard", "bare": true, "set_up": false })).await;
    let on = switch(&rig, true, &[]).await;
    assert_eq!(on["key"], true, "{on}");
    assert_eq!(on["topics"], json!(["build.ran.shop", "test.ran.shop", "deploy.ran.shop"]));
    let file = rig.node().app.agents.measure_key_path("shop");
    let key = std::fs::read_to_string(&file).unwrap();
    for topic in ["build.ran.shop", "test.ran.shop", "deploy.ran.shop"] {
        let (status, said) =
            rig.call(Method::POST, &format!("/api/emit/{topic}"), Some(&key), Some(json!({}))).await;
        assert_eq!(status, StatusCode::OK, "{topic}: {said}");
    }
    for topic in ["build.ran.yard", "shop.paid", "build.ran"] {
        let (status, said) =
            rig.call(Method::POST, &format!("/api/emit/{topic}"), Some(&key), Some(json!({}))).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{topic}: {said}");
    }
    // Nothing else either: not even reading the project it measures.
    let (status, _) = rig.call(Method::GET, "/api/projects/shop", Some(&key), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Switched on again, it is the same key; with one insight still on, it stays.
    switch(&rig, true, &["builds"]).await;
    assert_eq!(std::fs::read_to_string(&file).unwrap(), key);
    switch(&rig, false, &["builds", "deploys"]).await;
    assert!(file.is_file());
    // With every one off it is withdrawn, and its file is gone.
    let off = switch(&rig, false, &[]).await;
    assert_eq!(off["key"], false, "{off}");
    assert!(!file.exists());
    let (status, _) = rig.call(Method::POST, "/api/emit/build.ran.shop", Some(&key), Some(json!({}))).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn an_agent_cannot_switch_a_projects_insights_on_since_that_makes_a_key() {
    let rig = shop().await;
    let asked = json!({ "name": "helper", "project": "shop", "scopes": ["blueprints", "records", "emit"] });
    let (status, invited) = rig.call(Method::POST, "/api/agent/invite", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{invited}");
    let (status, joined) = rig
        .call(Method::POST, "/api/agent/join", None, Some(json!({ "invitation": invited["invitation"] })))
        .await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    let token = joined["token"].as_str().unwrap().to_string();
    let (status, answer) =
        rig.call(Method::PUT, "/api/projects/shop/insights", Some(&token), Some(json!({ "on": true }))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");
    assert!(
        answer["error"]["message"].as_str().unwrap().contains("only a signed-in person can make a key"),
        "{answer}"
    );
}
