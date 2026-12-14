//! What a page reads as it starts, in as few requests and bytes as it can (card 1296): several reads asked together
//! (`GET /api/together`), each answered as its own route answers it alone, and the processes alive read with only the
//! fields asked.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::held::key;

/// `paths` asked together with `token`: its status and what it answered.
async fn together(rig: &Rig, token: &str, paths: &[&str]) -> (StatusCode, Value) {
    let asked: Vec<String> = paths.iter().map(|path| format!("get={}", encoded(path))).collect();
    rig.call(Method::GET, &format!("/api/together?{}", asked.join("&")), Some(token), None).await
}

/// `path` as a value of a query.
fn encoded(path: &str) -> String {
    path.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

#[tokio::test]
async fn reads_asked_together_are_each_answered_as_their_own_route_answers_them_alone() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let paths = [
        "/projects/shop/tree",
        "/collections?project=shop",
        "/projects/shop/outline",
        "/projects/shop/environments",
        "/projects/nowhere/tree",
        "/no-such-route",
    ];
    let (status, answer) = together(&rig, &rig.token, &paths).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let answers = answer["answers"].as_array().unwrap();
    assert_eq!(answers.len(), paths.len(), "{answer}");
    for (path, one) in paths.iter().zip(answers) {
        let (alone, body) = rig.get(&format!("/api{path}")).await;
        assert_eq!(one["get"], *path, "in the order asked");
        assert_eq!(one["status"], alone.as_u16(), "{path}: {one}");
        assert_eq!(one["body"], body, "{path}");
    }
    assert_eq!(answers[4]["status"], 404, "a project that is not there is not, together or alone");

    // Nobody signed in is asked nothing.
    let (status, _) = rig.call(Method::GET, "/api/together?get=%2Fprojects", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_key_is_answered_together_only_what_it_would_be_alone() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let narrow = key(&rig, &["board:read"]).await;
    let paths = ["/projects/shop/tree", "/agents", "/collections?project=shop"];
    let (status, answer) = together(&rig, &narrow, &paths).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    for (path, one) in paths.iter().zip(answer["answers"].as_array().unwrap()) {
        let (alone, body) = rig.call(Method::GET, &format!("/api{path}"), Some(&narrow), None).await;
        assert_eq!(one["status"], alone.as_u16(), "{path}: {one}");
        assert_eq!(one["body"], body, "{path}");
    }
    let tree = &answer["answers"][0];
    assert_eq!(
        tree["status"], 403,
        "a key that may not read projects is not handed one's files together: {tree}"
    );
}

#[tokio::test]
async fn only_reads_of_the_api_are_asked_together_and_never_a_stream_or_a_togetherness() {
    let rig = Rig::new().await;
    let (status, answer) = together(&rig, &rig.token, &["/together?get=%2Fme", "/events", "me", "/me"]).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let said = |at: usize| {
        answer["answers"][at]["body"]["error"]["message"].as_str().unwrap_or_default().to_string()
    };
    assert_eq!(answer["answers"][0]["status"], 400);
    assert!(said(0).contains("never asked together again"), "{answer}");
    assert_eq!(answer["answers"][1]["status"], 400, "the event stream never ends: {answer}");
    assert!(said(1).contains("stream"), "{answer}");
    assert_eq!(answer["answers"][2]["status"], 400);
    assert!(said(2).contains("not a path of the API"), "{answer}");
    assert_eq!(answer["answers"][3]["status"], 200, "{answer}");

    // Nothing asked, and too many, are refused whole.
    let (status, refused) = rig.call(Method::GET, "/api/together", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let many: Vec<&str> = std::iter::repeat_n("/me", 201).collect();
    let (status, refused) = together(&rig, &rig.token, &many).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused["error"]["message"].as_str().unwrap().contains("at most 200"), "{refused}");
}

#[tokio::test]
async fn the_processes_alive_are_read_with_only_the_fields_asked() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let only = rig.read("/api/processes?live=true&limit=5000&fields=id,project,blueprint").await;
    let whole = rig.read("/api/processes?live=true&limit=5000").await;
    let (only, whole) = (only["instances"].as_array().unwrap(), whole["instances"].as_array().unwrap());
    assert!(!only.is_empty());
    let mut matched = 0;
    for said in only {
        let fields: Vec<&String> = said.as_object().unwrap().keys().collect();
        assert!(
            fields.iter().all(|field| ["id", "project", "blueprint"].contains(&field.as_str())),
            "{said}"
        );
        // One that came alive between the two reads is in the second alone; each in both is the same.
        let Some(one) = whole.iter().find(|one| one["id"] == said["id"]) else { continue };
        matched += 1;
        assert_eq!(said["blueprint"], one["blueprint"]);
        assert_eq!(said.get("project"), one.get("project"));
        assert!(
            said.to_string().len() * 4 < one.to_string().len(),
            "a fraction of each whole: {said} of {one}"
        );
    }
    assert!(matched > 0, "{only:?}");
}
