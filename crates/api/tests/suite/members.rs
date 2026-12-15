//! Who opens which project and workspace, through the API (decision 0012, M5): said and read by whoever manages the
//! factory alone, of a project, a workspace and an agent there are, and a slot made named on its project and `whole` in
//! every workspace in the write that makes it.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// Somebody invited who does not manage the factory: their account's actor and token.
pub(crate) async fn grace(rig: &Rig) -> (String, String) {
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let code = rig.send("/api/invites", json!({})).await["code"].as_str().unwrap().to_string();
    let grace =
        json!({ "email": "grace@example.com", "name": "Grace", "password": "correct horse", "invite": code });
    let (status, grace) = rig.call(Method::POST, "/api/auth/register", None, Some(grace)).await;
    assert_eq!(status, StatusCode::OK, "{grace}");
    (
        format!("user:{}", grace["account"]["id"].as_str().unwrap()),
        grace["token"].as_str().unwrap().to_string(),
    )
}

async fn asked(
    rig: &Rig,
    token: &str,
    method: Method,
    path: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    rig.call(method, path, Some(token), body).await
}

#[tokio::test]
async fn who_opens_what_is_said_and_read_by_whoever_manages_the_factory_alone() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let (me, theirs) = grace(&rig).await;
    let owner = rig.token.clone();
    let home = rig.read("/api/workspaces").await["usual"].as_str().unwrap().to_string();
    let named = format!("/api/projects/shop/members/{me}");
    let put = format!("/api/workspaces/{home}/members/{me}");

    // Grace, who does not manage the factory, neither reads nor says any of it.
    for (method, path, body) in [
        (Method::GET, "/api/members".to_string(), None),
        (Method::PATCH, "/api/members".to_string(), Some(json!({ "new_workspaces_open": false }))),
        (Method::PUT, named.clone(), None),
        (Method::PATCH, "/api/projects/shop/reach".to_string(), Some(json!({ "open_to_workspace": false }))),
        (Method::PUT, put.clone(), Some(json!({ "reach": "named" }))),
        (Method::PATCH, format!("/api/workspaces/{home}/reach"), Some(json!({ "new_projects_open": false }))),
    ] {
        let (status, said) = asked(&rig, &theirs, method.clone(), &path, body).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{method} {path}: {said}");
    }
    // Of a project that is not there she is told so first, as of one she does not open (decision 0012, D1).
    let (status, _) =
        asked(&rig, &theirs, Method::PUT, "/api/projects/nowhere/members/agent:nobody", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Whoever does: she is `whole` in the workspace, as an account invited with nothing said is.
    let kept = rig.read("/api/members").await;
    assert_eq!(kept["workspaces"][&home][&me], "whole", "{kept}");
    let (status, said) = asked(&rig, &owner, Method::PUT, &put, Some(json!({ "reach": "named" }))).await;
    assert_eq!((status, said["reach"].as_str()), (StatusCode::OK, Some("named")), "{said}");
    let (status, said) = asked(&rig, &owner, Method::PUT, &named, None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let (status, said) = asked(
        &rig,
        &owner,
        Method::PATCH,
        "/api/projects/shop/reach",
        Some(json!({ "open_to_workspace": false })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let kept = rig.read("/api/members").await;
    assert_eq!(kept["workspaces"][&home][&me], "named");
    assert!(kept["projects"]["shop"].as_array().unwrap().contains(&json!(me)), "{kept}");
    assert_eq!(kept["closed"], json!(["shop"]));
    let said = rig.event("identity.member.named", |_| true).await;
    assert_eq!(said.source.actor.as_deref(), rig.read("/api/me").await["actor"].as_str(), "said as theirs");

    // Of a project, a workspace, an agent and a reach there are.
    for (method, path, body, status) in [
        (Method::PUT, format!("/api/projects/nowhere/members/{me}"), None, StatusCode::NOT_FOUND),
        (
            Method::PUT,
            format!("/api/workspaces/nowhere/members/{me}"),
            Some(json!({})),
            StatusCode::NOT_FOUND,
        ),
        (Method::PUT, "/api/projects/shop/members/agent:nobody".to_string(), None, StatusCode::NOT_FOUND),
        (Method::PUT, "/api/projects/shop/members/nobody-at-all".to_string(), None, StatusCode::BAD_REQUEST),
        (Method::PUT, put.clone(), Some(json!({ "reach": "most" })), StatusCode::BAD_REQUEST),
    ] {
        let (got, said) = asked(&rig, &owner, method.clone(), &path, body).await;
        assert_eq!(got, status, "{method} {path}: {said}");
    }

    let (status, _) = asked(&rig, &owner, Method::DELETE, &named, None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = asked(&rig, &owner, Method::DELETE, &put, None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = asked(&rig, &owner, Method::DELETE, &put, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "she is a member no longer");
}

#[tokio::test]
async fn a_slot_made_is_named_on_its_project_and_whole_in_every_workspace_and_one_written_over_is_given_nothing_again()
 {
    let rig = Rig::new().await;
    rig.send("/api/workspaces", json!({ "name": "Lab" })).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/agents", json!({ "name": "builder", "project": "shop" })).await;
    let kept = rig.read("/api/members").await;
    assert!(kept["projects"]["shop"].as_array().unwrap().contains(&json!("agent:builder")), "{kept}");
    for (workspace, members) in kept["workspaces"].as_object().unwrap() {
        assert_eq!(members["agent:builder"], "whole", "{workspace}: {kept}");
    }
    // Taken out of one by whoever manages the factory, a change of the slot gives it nothing back.
    rig.call(Method::DELETE, "/api/workspaces/lab/members/agent:builder", Some(&rig.token), None).await;
    let puts = rig.count_of("identity.member.put").await;
    rig.call(Method::PATCH, "/api/agents/builder", Some(&rig.token), Some(json!({ "project": null }))).await;
    assert_eq!(rig.count_of("identity.member.put").await, puts);
    assert!(rig.read("/api/members").await["workspaces"]["lab"].get("agent:builder").is_none());
}
