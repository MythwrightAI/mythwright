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
        rig.send("/api/projects", json!({ "name": name, "workspace": workspace, "set_up": false })).await;
        let project = name.to_lowercase();
        rig.board(&project).await;
        rig.send("/api/agents", json!({ "name": format!("builder-{project}"), "project": project })).await;
    }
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
    // The turns of one she is not listed are none, as a name's that is nobody's (card 1804).
    let of_b = asked(&rig, &grace, "/api/agents/builder-b/turns").await;
    assert_eq!(of_b, (StatusCode::OK, json!({ "turns": [] })));
    assert_eq!(of_b, asked(&rig, &grace, "/api/agents/nobody/turns").await);
}

/// A table `leads` of `project` asking a name, with a form `Talk` of it shared and let in to every member: its id.
async fn leads_form(rig: &Rig, project: &str) -> String {
    let leads = r#"
blueprint: leads-opened
steps:
  leads:
    do: collection.ensure
    with: { name: leads, fields: { name: { type: text, required: true } } }
"#;
    let made = rig.send("/api/apply", json!({ "source": leads, "project": project, "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    let form = json!({ "questions": [{ "field": "name", "required": true }] });
    let views = format!("/api/collections/{project}/leads/views");
    rig.send(&views, json!({ "name": "Talk", "kind": "form", "form": form })).await;
    let shared = rig.send(&format!("{views}/Talk/share"), json!({})).await;
    let view =
        shared["views"].as_array().unwrap().iter().find(|view| view["name"] == "Talk").unwrap().clone();
    let id = view["form"]["id"].as_str().unwrap().to_string();
    let senders = json!({ "senders": ["members"] });
    let at = format!("/api/forms/{project}/leads/{id}/senders");
    let (status, said) = rig.call(Method::PUT, &at, Some(&rig.token), Some(senders)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    id
}

#[tokio::test]
async fn a_form_of_a_project_not_opened_is_the_forms_one_miss_as_one_not_there_is() {
    let rig = Rig::new().await;
    let grace = given_a(&rig).await;
    let (of_a, of_b) = (leads_form(&rig, "a").await, leads_form(&rig, "b").await);
    let (status, said) = asked(&rig, &grace, &format!("/api/forms/a/{of_a}")).await;
    assert_eq!((status, &said["table"]), (StatusCode::OK, &json!("leads")), "of a, which she opens: {said}");
    // The form's senders let every member in, and still she is not let at one of a project she does not open: each
    // door of it answers as a form that is not there does, in its one sentence (card 926, S6), nothing of the project.
    let misses = [
        (Method::GET, format!("/api/forms/b/{of_b}"), None),
        (Method::GET, format!("/api/forms/b/leads/{of_b}"), None),
        (Method::POST, format!("/api/forms/b/leads/{of_b}"), Some(json!({ "answers": { "name": "Grace" } }))),
        (Method::PUT, format!("/api/forms/b/leads/{of_b}/senders"), Some(json!({ "senders": [] }))),
        (Method::GET, format!("/api/forms/nowhere/{of_b}"), None),
    ];
    for (method, path, body) in misses {
        let (status, said) = rig.call(method, &path, Some(&grace), body).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}: {said}");
        let message = said["error"]["message"].as_str().unwrap_or_default();
        assert!(message.contains("is not yours to send") && !message.contains("project"), "{path}: {said}");
    }
    let rows = rig.read("/api/collections/b/leads/records").await;
    assert_eq!(rows["records"].as_array().map(Vec::len), Some(0), "nothing sent: {rows}");
}
