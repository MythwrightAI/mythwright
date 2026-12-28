//! Who made a project, and a name that is taken (card 1462): a project's row keeps who made it (a person, an agent,
//! a key or a conductor) and through which door, its making says both, and a name that is a project's already is
//! refused in a sentence that names that project, never made into another with a number after it, by any door.
//! Whoever does not open that project is told that the name is taken and nothing more (card 1856).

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

/// Grace opens `yard`. Hidden from her are `shop`, `front`, which is called Corner Window, and `store`, which was
/// `depot` before. The whole answer is compared: only the name she said may differ in it.
#[tokio::test]
async fn whoever_does_not_open_the_project_that_has_a_name_is_told_by_each_door_only_that_it_is_taken() {
    let rig = Rig::new().await;
    let grace = crate::following::grace(&rig).await;
    for name in ["Yard", "Shop", "Front", "Store"] {
        rig.send("/api/projects", json!({ "name": name, "set_up": false })).await;
    }
    crate::following::membership(&rig, &grace, "yard", Method::PUT).await;
    let renamed = json!({ "name": "Corner Window" });
    let (status, came) =
        rig.call(Method::PATCH, "/api/projects/front", Some(&rig.token), Some(renamed)).await;
    assert_eq!(status, StatusCode::OK, "{came}");
    // As a start leaves an id once its files were carried (`reidentified` plays it whole): `store` was `depot`.
    let app = &rig.node().app;
    let carried = json!({ "to": "store", "by": "system", "carried": {} });
    app.journal.kv_set(projects::newid::RENAMING, "depot", &carried).await.unwrap();
    assert_eq!(app.studio.projects.finish_new_ids().await.len(), 1);
    let before = rig.read("/api/projects").await;

    let refused = |name: &str| {
        let message = format!("`{}` is taken: call this one something else", name.trim());
        json!({ "error": { "kind": "conflict", "message": message } })
    };
    let asked = |method: Method, path: &'static str, body: serde_json::Value| {
        let (rig, token) = (&rig, &grace.token);
        async move { rig.call(method, path, Some(token), Some(body)).await }
    };
    for name in ["Shop", "shop", "  SHOP ", "Corner Window", "Front", "Depot"] {
        let (status, came) =
            asked(Method::POST, "/api/projects", json!({ "name": name, "set_up": false })).await;
        assert_eq!((status, came), (StatusCode::CONFLICT, refused(name)), "made as {name}");
    }
    for name in ["Shop", "SHOP", "corner window", "Store"] {
        let (status, came) = asked(Method::PATCH, "/api/projects/yard", json!({ "name": name })).await;
        assert_eq!((status, came), (StatusCode::CONFLICT, refused(name)), "called {name}");
    }
    // A brief is a step, whose error is said as a step's: one answer for each of them, with and without `anew`.
    let mut briefs = Vec::new();
    for name in ["Shop", "Front", "Depot"] {
        for anew in [false, true] {
            let body = json!({ "name": name, "brief": "# Mine", "anew": anew });
            let (status, came) = asked(Method::POST, "/api/begin/project.brief", body).await;
            let said = came["error"]["message"].as_str().unwrap_or_default();
            assert_eq!(said, format!("`{name}` is taken: call this one something else"), "{came}");
            briefs.push(format!("{status} {}", came.to_string().replace(name, "It")));
        }
    }
    assert!(!briefs[0].starts_with("200") && briefs.iter().all(|one| *one == briefs[0]), "{briefs:?}");
    assert_eq!(rig.read("/api/projects").await, before, "something was made or changed");

    // The owner, who opens them all, is told which project each is.
    for (name, says) in [
        ("Shop", "there is already a project Shop (`shop`, made by "),
        ("Front", "there is already a project Corner Window (`front`, made by "),
        ("Depot", "`depot` was the id of `store`"),
    ] {
        let (status, came) = rig.post("/api/projects", json!({ "name": name, "set_up": false })).await;
        assert_eq!(status, StatusCode::CONFLICT, "{came}");
        assert!(came["error"]["message"].as_str().unwrap_or_default().contains(says), "{came}");
    }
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
