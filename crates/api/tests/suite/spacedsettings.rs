//! Settings list what is the current workspace's (card 1058, decision 0019): each route behind a list of Settings,
//! asked of a workspace (`?workspace=`), answers its projects' things and what is of no project, the factory's, beside
//! them, saying which; asked of one whoever asks is not shown, it answers as for one that is not there. Credentials:
//! an agent by its project, a key by the workspace it was made in, one from before by the project its scopes name,
//! and one naming none as the factory's. Secrets by what names them; the Trash by where each thing was; the record of
//! elevated access by the project each request named.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// A rig with Shop in the usual workspace and Mill in Nephilim's, and the usual one's id.
async fn two() -> (Rig, String) {
    let rig = Rig::new().await;
    let usual = rig.read("/api/workspaces").await["workspaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["usual"] == true)
        .map(|one| one["id"].as_str().unwrap().to_string())
        .unwrap();
    rig.send("/api/workspaces", json!({ "name": "Nephilim" })).await;
    rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "workspace": usual, "set_up": false }))
        .await;
    rig.send(
        "/api/projects",
        json!({ "name": "Mill", "bare": true, "workspace": "nephilim", "set_up": false }),
    )
    .await;
    (rig, usual)
}

/// What a list of `path` says, asked of `workspace`, by name, each with whether it is the factory's.
async fn listed(rig: &Rig, path: &str, workspace: &str, list: &str, called: &str) -> Vec<(String, bool)> {
    let said = rig.read(&format!("{path}?workspace={workspace}")).await;
    let mut all: Vec<(String, bool)> = said[list]
        .as_array()
        .unwrap_or_else(|| panic!("{said}"))
        .iter()
        .map(|one| (one[called].as_str().unwrap_or_default().to_string(), one["factory"] == true))
        .collect();
    all.sort();
    all
}

#[tokio::test]
async fn credentials_are_listed_in_the_workspace_they_are_of_and_the_factorys_in_every_one() {
    let (rig, usual) = two().await;
    rig.send("/api/credentials", json!({ "name": "shop-ci", "workspace": usual, "scopes": ["board:read"] }))
        .await;
    rig.send(
        "/api/credentials",
        json!({ "name": "mill-ci", "workspace": "nephilim", "scopes": ["board:read"] }),
    )
    .await;
    // Made as before, in no workspace: by the project its events name, and the factory's where they name none.
    rig.send("/api/credentials", json!({ "name": "mill-builds", "scopes": ["emit:build.ran.mill"] })).await;
    rig.send("/api/credentials", json!({ "name": "anywhere", "scopes": ["board:read"] })).await;
    rig.send("/api/agents", json!({ "name": "miller", "project": "mill" })).await;
    let shop = listed(&rig, "/api/credentials", &usual, "credentials", "name").await;
    let mill = listed(&rig, "/api/credentials", "nephilim", "credentials", "name").await;
    let named = |all: &[(String, bool)]| all.iter().map(|(name, _)| name.clone()).collect::<Vec<_>>();
    for (here, not) in [(&shop, ["mill-ci", "mill-builds", "miller"]), (&mill, ["shop-ci", "", ""])] {
        for one in not.iter().filter(|one| !one.is_empty()) {
            assert!(!named(here).contains(&one.to_string()), "{one} listed in {here:?}");
        }
    }
    assert!(shop.contains(&("shop-ci".into(), false)), "{shop:?}");
    assert!(
        mill.contains(&("mill-ci".into(), false)) && mill.contains(&("mill-builds".into(), false)),
        "{mill:?}"
    );
    assert!(named(&mill).contains(&"miller".to_string()), "an agent by its project: {mill:?}");
    for here in [&shop, &mill] {
        assert!(here.contains(&("anywhere".into(), true)), "the factory's in every one: {here:?}");
    }
    // Asked whole, as before; asked of a workspace that is not there, as for nothing there.
    assert!(rig.read("/api/credentials").await["credentials"].as_array().unwrap().len() >= 5);
    let (status, _) =
        rig.call(Method::GET, "/api/credentials?workspace=elsewhere", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, refused) = rig
        .call(
            Method::POST,
            "/api/credentials",
            Some(&rig.token),
            Some(json!({ "name": "x", "workspace": "elsewhere" })),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
}

#[tokio::test]
async fn secrets_are_listed_where_something_names_them_and_those_named_by_no_project_everywhere() {
    let (rig, usual) = two().await;
    for name in ["mill-db", "loose"] {
        let (status, _) = rig
            .call(
                Method::PUT,
                &format!("/api/secrets/{name}"),
                Some(&rig.token),
                Some(json!({ "value": "v" })),
            )
            .await;
        assert_eq!(status, StatusCode::OK);
    }
    rig.send("/api/agents", json!({ "name": "miller", "project": "mill", "secrets": ["DB=mill-db"] })).await;
    let shop = listed(&rig, "/api/secrets", &format!("{usual}&named=true"), "secrets", "name").await;
    let mill = listed(&rig, "/api/secrets", "nephilim&named=true", "secrets", "name").await;
    assert_eq!(shop, vec![("loose".to_string(), true)]);
    assert_eq!(mill, vec![("loose".to_string(), true), ("mill-db".to_string(), false)]);
    let names: Vec<Value> = rig.read(&format!("/api/secrets?workspace={usual}")).await["secrets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["name"].clone())
        .collect();
    assert_eq!(names, vec![json!("loose")], "asked by name alone, the same");
}

#[tokio::test]
async fn the_trash_lists_what_was_of_the_workspace_and_a_project_forgotten_where_it_was() {
    let (rig, usual) = two().await;
    rig.send("/api/projects", json!({ "name": "Shed", "bare": true, "workspace": usual, "set_up": false }))
        .await;
    rig.send(
        "/api/projects",
        json!({ "name": "Barn", "bare": true, "workspace": "nephilim", "set_up": false }),
    )
    .await;
    for project in ["shed", "barn"] {
        let (status, gone) =
            rig.call(Method::DELETE, &format!("/api/projects/{project}"), Some(&rig.token), None).await;
        assert_eq!(status, StatusCode::OK, "{gone}");
    }
    let shop = listed(&rig, "/api/trash", &usual, "trash", "thing").await;
    let mill = listed(&rig, "/api/trash", "nephilim", "trash", "thing").await;
    assert_eq!(shop.iter().map(|(thing, _)| thing.as_str()).collect::<Vec<_>>(), ["shed"], "{shop:?}");
    assert_eq!(mill.iter().map(|(thing, _)| thing.as_str()).collect::<Vec<_>>(), ["barn"], "{mill:?}");
}

#[tokio::test]
async fn the_record_of_elevated_access_keeps_in_each_workspace_what_was_done_of_its_projects() {
    let (rig, usual) = two().await;
    let body = json!({ "password": "correct horse", "why": "a test" });
    let (status, made) = rig.call(Method::POST, "/api/me/elevate", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    rig.read("/api/projects/shop").await;
    rig.read("/api/projects/mill").await;
    rig.read("/api/me").await;
    let did = |record: &Value| -> Vec<String> {
        record["elevations"][0]["did"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| one["path"].as_str().unwrap().to_string())
            .collect()
    };
    let shop = did(&rig.read(&format!("/api/elevations?workspace={usual}")).await);
    let mill = did(&rig.read("/api/elevations?workspace=nephilim").await);
    assert!(
        shop.contains(&"/api/projects/shop".to_string()) && !shop.contains(&"/api/projects/mill".to_string()),
        "{shop:?}"
    );
    assert!(
        mill.contains(&"/api/projects/mill".to_string()) && !mill.contains(&"/api/projects/shop".to_string()),
        "{mill:?}"
    );
    assert!(
        shop.contains(&"/api/me".to_string()) && mill.contains(&"/api/me".to_string()),
        "what named no project, in each: {shop:?}"
    );
}
