//! The first doors of who opens what (decision 0012, D1 and D8): a route whose path names a project the asker does not
//! open answers as for a project that is not there, and the lists hand out only what they open. Grace is invited to
//! the workspace `home` and given only the project `a` of it; `b` is beside it in `home`, and `c` is in `lab`.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// The owner's factory with `a` and `b` in `home`, `c` in `lab`, each with its fleet, and Grace given `a` alone: her
/// token.
pub(crate) async fn given_a(rig: &Rig) -> String {
    let home = rig.read("/api/workspaces").await["usual"].as_str().unwrap().to_string();
    rig.send("/api/workspaces", json!({ "name": "Lab" })).await;
    for (name, workspace) in [("A", home.as_str()), ("B", home.as_str()), ("C", "lab")] {
        rig.send("/api/projects", json!({ "name": name, "workspace": workspace })).await;
        let project = name.to_lowercase();
        rig.board(&project).await;
        rig.send("/api/agents", json!({ "name": format!("builder-{project}"), "project": project })).await;
    }
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let code = rig.send("/api/invites", json!({})).await["code"].as_str().unwrap().to_string();
    let grace =
        json!({ "email": "grace@example.com", "name": "Grace", "password": "correct horse", "invite": code });
    let (status, grace) = rig.call(Method::POST, "/api/auth/register", None, Some(grace)).await;
    assert_eq!(status, StatusCode::OK, "{grace}");
    let me = format!("user:{}", grace["account"]["id"].as_str().unwrap());
    let token = rig.token.clone();
    // Each project's agent narrowed to its own project first: one that opened more could not work a board for a
    // member who opens less (decision 0012, §3).
    for project in ["a", "b", "c"] {
        rig.send(&format!("/api/agents/builder-{project}/narrow"), json!({})).await;
    }
    for (method, path, body) in [
        (Method::PUT, format!("/api/workspaces/{home}/members/{me}"), Some(json!({ "reach": "named" }))),
        (Method::PUT, format!("/api/projects/a/members/{me}"), None),
        (Method::DELETE, format!("/api/workspaces/lab/members/{me}"), None),
    ] {
        let (status, said) = rig.call(method, &path, Some(&token), body).await;
        assert_eq!(status, StatusCode::OK, "{path}: {said}");
    }
    grace["token"].as_str().unwrap().to_string()
}

async fn asked(rig: &Rig, token: &str, path: &str) -> (StatusCode, Value) {
    rig.call(Method::GET, path, Some(token), None).await
}

fn ids(list: &Value, key: &str) -> Vec<String> {
    let mut ids: Vec<String> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one[key].as_str().unwrap_or_default().to_string())
        .collect();
    ids.sort();
    ids
}

#[tokio::test]
async fn a_route_naming_a_project_not_opened_answers_as_for_one_that_is_not_there() {
    let rig = Rig::new().await;
    let grace = given_a(&rig).await;
    for path in [
        "/api/projects/{}",
        "/api/board/{}",
        "/api/collections/{}/board/rows",
        "/api/projects/{}/outline",
        "/api/projects/{}/tree",
        "/api/projects/{}/visuals",
    ] {
        let (status, said) = asked(&rig, &grace, &path.replace("{}", "a")).await;
        assert_ne!(status, StatusCode::NOT_FOUND, "{path} of a, which she opens: {said}");
        for project in ["b", "c"] {
            let (status, said) = asked(&rig, &grace, &path.replace("{}", project)).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{path} of {project}: {said}");
            assert_eq!(said["error"]["message"], format!("there is no project `{project}`"), "{said}");
        }
        // As a project that is not there at all is answered.
        let (status, _) = asked(&rig, &grace, &path.replace("{}", "nowhere")).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path} of nowhere");
    }
    // A change is refused the same, and changes nothing.
    let (status, _) = rig
        .call(Method::POST, "/api/board/b/items", Some(&grace), Some(json!({ "title": "Mine now" })))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(!rig.read("/api/board/b").await.to_string().contains("Mine now"));
}

#[tokio::test]
async fn the_lists_hand_out_only_what_is_opened() {
    let rig = Rig::new().await;
    let grace = given_a(&rig).await;
    let (_, projects) = asked(&rig, &grace, "/api/projects").await;
    assert_eq!(ids(&projects["projects"], "id"), ["a"]);
    assert_eq!(
        ids(&rig.read("/api/projects").await["projects"], "id"),
        ["a", "b", "c"],
        "the owner, every one"
    );

    // The workspace she is a member of, with only her project; the other is not listed, nor found.
    let (_, workspaces) = asked(&rig, &grace, "/api/workspaces").await;
    let listed = workspaces["workspaces"].as_array().unwrap();
    assert_eq!(listed.len(), 1, "{workspaces}");
    assert_eq!(listed[0]["projects"], json!(["a"]));
    let (status, _) = asked(&rig, &grace, "/api/workspaces/lab").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) =
        rig.call(Method::PATCH, "/api/workspaces/lab", Some(&grace), Some(json!({ "name": "Mine" }))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Processes and agents of the projects she opens, and the factory's.
    let (_, processes) = asked(&rig, &grace, "/api/processes?limit=0").await;
    let theirs: Vec<&str> =
        processes["instances"].as_array().unwrap().iter().filter_map(|one| one["project"].as_str()).collect();
    assert!(theirs.iter().all(|project| *project == "a"), "{theirs:?}");
    let all = rig.read("/api/processes?limit=0").await;
    assert!(all["instances"].as_array().unwrap().iter().any(|one| one["project"] == "b"), "b has its fleet");
    let (_, agents) = asked(&rig, &grace, "/api/agents").await;
    let agents = agents["agents"].as_array().unwrap();
    assert!(agents.iter().all(|one| one["project"].is_null() || one["project"] == "a"), "{agents:?}");
    assert!(agents.iter().any(|one| one["name"] == "builder-a"), "{agents:?}");
    let of_b = "builder-b";
    let (status, _) = asked(&rig, &grace, &format!("/api/agents/{of_b}/turns")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
