//! Who made a project, and a name that is taken (card 1462): a project's row keeps who made it (a person, an agent,
//! a key or a conductor) and through which door, its making says both, and a name that is a project's already is
//! refused in a sentence that names that project, never made into another with a number after it, by any door.

use axum::http::{Method, StatusCode};
use serde_json::json;

use crate::Rig;

#[tokio::test]
async fn a_project_says_who_made_it_and_through_which_door_and_a_taken_name_is_refused_naming_whose_it_is() {
    let rig = Rig::new().await;
    let owner = rig.read("/api/me").await["actor"].as_str().unwrap().to_string();
    let made = rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    assert_eq!(
        (made["made_by"].as_str(), made["made_through"].as_str()),
        (Some(owner.as_str()), Some("the API"))
    );
    let said = rig.event("project.created", |event| event.data["project"] == "shop").await;
    assert_eq!(
        (said.data["by"].as_str(), said.data["through"].as_str()),
        (Some(owner.as_str()), Some("the API"))
    );
    let listed = rig.read("/api/projects").await;
    let shop = listed["projects"].as_array().unwrap().iter().find(|one| one["id"] == "shop").unwrap().clone();
    assert_eq!(shop["made_by"], json!(owner), "{shop}");

    // Asked again, by its name or another way of writing it, nothing is made and the sentence says whose it is.
    for name in ["Shop", "shop", "  SHOP "] {
        let (status, refused) = rig.post("/api/projects", json!({ "name": name, "set_up": false })).await;
        assert_eq!(status, StatusCode::CONFLICT, "{refused}");
        let said = refused["error"]["message"].as_str().unwrap_or_default();
        assert!(said.contains("there is already a project Shop (`shop`, made by "), "{said}");
    }
    let listed = rig.read("/api/projects").await;
    let ids: Vec<&str> =
        listed["projects"].as_array().unwrap().iter().filter_map(|one| one["id"].as_str()).collect();
    assert_eq!(ids.iter().filter(|id| id.starts_with("shop")).count(), 1, "{ids:?}");

    // A key that makes one is said to be who made it, by its id.
    let key = crate::kept::key(&rig, &rig.token, &["projects"]).await;
    let (status, garden) = rig
        .call(Method::POST, "/api/projects", Some(&key), Some(json!({ "name": "Garden", "set_up": false })))
        .await;
    assert_eq!(status, StatusCode::OK, "{garden}");
    assert!(garden["made_by"].as_str().is_some_and(|by| by.starts_with("key:")), "{garden}");
}

#[tokio::test]
async fn a_blueprint_that_begins_a_project_whose_name_is_taken_is_refused_and_one_it_makes_says_it_made_it() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let begin = |name: &str, key: &str| json!({ "blueprint": "std/starter", "key": key, "params": { "name": name, "set_up": ["board"] }, "wait": true });
    let came = rig.send("/api/apply", begin("Shop", "again")).await;
    let why = came["finished"]["outputs"]["why"].as_str().unwrap_or_default().to_string();
    assert!(why.contains("there is already a project Shop (`shop`"), "{came}");
    let listed = rig.read("/api/projects").await;
    assert_eq!(listed["projects"].as_array().unwrap().len(), 1, "no `shop-2`: {listed}");

    let came = rig.send("/api/apply", begin("Garden", "garden")).await;
    assert_eq!(came["finished"]["outputs"]["project"], "garden", "{came}");
    let garden = rig.read("/api/projects/garden").await;
    assert_eq!(garden["made_through"], "blueprint std/starter", "{garden}");
}
