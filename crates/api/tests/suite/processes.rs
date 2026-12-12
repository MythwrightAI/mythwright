//! Processes, as a person sees what the code calls instances: listed by
//! the label their blueprint gives them (`pipeline`, `conductor`) and by
//! what a person adds and takes away, and by what looks after them; and a
//! conductor applied again from outside, as itself.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::apart::COUNTER;
use crate::conductors::conducted;

fn labels(one: &Value) -> Vec<&str> {
    one["labels"].as_array().unwrap().iter().map(|label| label.as_str().unwrap()).collect()
}

async fn listed(rig: &Rig, query: &str) -> Vec<Value> {
    rig.read(&format!("/api/processes?{query}")).await["instances"].as_array().unwrap().clone()
}

async fn labelled(rig: &Rig, id: &str, body: Value) -> (StatusCode, Value) {
    rig.call(Method::PUT, &format!("/api/processes/{id}/labels"), Some(&rig.token), Some(body)).await
}

#[tokio::test]
async fn a_process_has_the_labels_its_blueprint_gives_and_those_a_person_adds_and_none_they_take_away() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let conductor = conducted(&rig, "shop").await["process"]["id"].as_str().unwrap().to_string();
    // What fills a table and keeps one in sync is labelled a pipeline by its blueprint; what runs a project's
    // pipelines of its triggers is a keeper (`processnamed.rs`).
    for name in ["std/fill", "std/connect", "std/synced"] {
        let meta = rig.node().app.engine.behaviour_meta(name).unwrap_or_else(|| panic!("{name}"));
        assert_eq!(meta.labels, ["pipeline"], "{name}");
    }
    // A conductor, by its own.
    let conductors = listed(&rig, "project=shop&label=conductor").await;
    assert_eq!(
        conductors.iter().map(|one| one["id"].as_str().unwrap()).collect::<Vec<_>>(),
        [conductor.as_str()]
    );
    assert_eq!(labels(&conductors[0]), ["conductor"]);

    // One of a person's own has none, until they give it some.
    let applied = rig.send("/api/apply", json!({ "source": COUNTER, "project": "shop", "wait": true })).await;
    let counter = applied["instance"].as_str().unwrap().to_string();
    assert!(listed(&rig, "project=shop&label=ready").await.is_empty());
    let mark = rig.mark();
    let (status, said) = labelled(&rig, &counter, json!({ "add": ["ready", "night"] })).await;
    assert_eq!((status, labels(&said)), (StatusCode::OK, vec!["ready", "night"]), "{said}");
    let heard = rig.event("instance.labelled", |event| event.seq > mark).await;
    assert_eq!(heard.data["added"], json!(["ready", "night"]));
    let found = listed(&rig, "project=shop&label=ready").await;
    assert_eq!(found.iter().map(|one| one["id"].as_str().unwrap()).collect::<Vec<_>>(), [counter.as_str()]);
    // Taken away, as its blueprint's may be from one process and given back.
    let (_, said) = labelled(&rig, &counter, json!({ "remove": ["night"] })).await;
    assert_eq!(labels(&said), ["ready"]);
    let (_, said) = labelled(&rig, &conductor, json!({ "remove": ["conductor"] })).await;
    assert!(labels(&said).is_empty(), "{said}");
    assert!(listed(&rig, "project=shop&label=conductor").await.is_empty());
    let (_, said) = labelled(&rig, &conductor, json!({ "add": ["conductor"] })).await;
    assert_eq!(labels(&said), ["conductor"]);
    // The same again says nothing more.
    let before = rig.count_of("instance.labelled").await;
    labelled(&rig, &counter, json!({ "add": ["ready"] })).await;
    assert_eq!(rig.count_of("instance.labelled").await, before);
    // A label is a word.
    let (status, refused) = labelled(&rig, &counter, json!({ "add": ["Not a label"] })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
}

#[tokio::test]
async fn what_a_conductor_looks_after_is_listed_by_it_and_a_conductor_is_applied_again_as_itself() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["board"] })).await;
    let shop = conducted(&rig, "shop").await;
    let conductor = shop["process"]["id"].as_str().unwrap().to_string();
    let looked_after = listed(&rig, &format!("supervisor={conductor}&limit=0")).await;
    assert!(!looked_after.is_empty());
    assert!(looked_after.iter().all(|one| one["supervisor"] == conductor.as_str()), "{looked_after:?}");

    // Applied again from outside: found, as itself, and looked after by the factory's.
    let again = rig.send("/api/conductors/shop/apply", json!({})).await;
    assert_eq!(
        (again["process"].as_str(), again["created"].as_bool()),
        (Some(conductor.as_str()), Some(false))
    );
    let factorys = conducted(&rig, "@").await["process"]["id"].as_str().unwrap().to_string();
    let again = rig.send("/api/conductors/@/apply", json!({})).await;
    assert_eq!(again["process"].as_str(), Some(factorys.as_str()));
    let (status, _) = rig.post("/api/conductors/nonesuch/apply", json!({})).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_key_that_only_reads_processes_labels_none_and_applies_no_conductor() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let conductor = conducted(&rig, "shop").await["process"]["id"].as_str().unwrap().to_string();
    let reads = crate::held::key(&rig, &["blueprints:read"]).await;
    let body = Some(json!({ "add": ["mine"] }));
    let (status, _) =
        rig.call(Method::PUT, &format!("/api/processes/{conductor}/labels"), Some(&reads), body).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) =
        rig.call(Method::POST, "/api/conductors/shop/apply", Some(&reads), Some(json!({}))).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = rig.call(Method::GET, "/api/conductors/shop", Some(&reads), None).await;
    assert_eq!(status, StatusCode::OK);
}
