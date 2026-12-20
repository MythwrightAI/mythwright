//! `api <METHOD> <path> [--body JSON|-]`: one request of the HTTP API sent
//! as the terminal is signed in, what it answered printed as JSON, and a
//! refusal said as the daemon says it, held by the real binary.

use std::process::Stdio;

use serde_json::Value;
use tokio::io::AsyncWriteExt;

use crate::Rig;

#[tokio::test]
async fn a_request_is_sent_as_the_terminal_is_signed_in_and_its_answer_printed_as_json() {
    let rig = Rig::signed_in().await;
    // What a route answers, whole, as JSON.
    let meta: Value = serde_json::from_str(&rig.run(&["api", "GET", "/api/meta"]).await.ok()).unwrap();
    assert_eq!(meta["signed_in"], true, "{meta}");
    let me: Value = serde_json::from_str(&rig.run(&["api", "get", "/api/me"]).await.ok()).unwrap();
    assert_eq!(me["account"]["name"], "Ada", "{me}");
    // A body is sent as it is given.
    rig.run(&["project", "create", "shop"]).await.ok();
    let added: Value = serde_json::from_str(
        &rig.run(&[
            "api",
            "POST",
            "/api/board/shop/items",
            "--body",
            r#"{"title": "Pack an order", "body": "For Sunday."}"#,
        ])
        .await
        .ok(),
    )
    .unwrap();
    assert_eq!((&added["title"], &added["status"]), (&Value::from("Pack an order"), &Value::from("backlog")));
    // Or read from standard input.
    let mut command = crate::command_in(
        &rig.dir,
        &rig.url,
        &["api", "PATCH", &format!("/api/board/items/{}", added["id"].as_str().unwrap()), "--body", "-"],
    );
    let mut running = command.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut input = running.stdin.take().unwrap();
    input.write_all(br#"{"status": "ready"}"#).await.unwrap();
    drop(input);
    let output = crate::soon("`api PATCH --body -`", running.wait_with_output()).await.unwrap();
    assert!(output.status.success(), "{output:?}");
    let moved: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(moved["status"], "ready", "{moved}");
}

#[tokio::test]
async fn a_request_refused_or_not_sendable_says_why_and_fails() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "shop"]).await.ok();
    // Refused by the daemon: what it said, as a key holding only `board:read` is told it.
    let made = rig.run(&["key", "reader", "--scope", "board:read"]).await.ok();
    let token = made.lines().next().unwrap().to_string();
    let refused = rig
        .run(&["api", "POST", "/api/board/shop/items", "--body", r#"{"title": "No"}"#, "--token", &token])
        .await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains("board:write"), "{}", refused.err);
    // A route the daemon has not, as it says it.
    let missing = rig.run(&["api", "GET", "/api/nowhere"]).await;
    assert!(
        missing.code != 0 && missing.err.contains("this daemon has no `GET /api/nowhere`"),
        "{}",
        missing.err
    );
    // What is not JSON, a method there is not, and a path that is none are refused before anything is sent.
    let unjson = rig.run(&["api", "POST", "/api/board/shop/items", "--body", "{title"]).await;
    assert!(unjson.code != 0 && unjson.err.contains("is not JSON"), "{}", unjson.err);
    let unmethod = rig.run(&["api", "FETCH", "/api/meta"]).await;
    assert!(unmethod.code != 0 && unmethod.err.contains("no method"), "{}", unmethod.err);
    let unpath = rig.run(&["api", "GET", "api/meta"]).await;
    assert!(unpath.code != 0 && unpath.err.contains("is no path"), "{}", unpath.err);
}

#[tokio::test]
async fn a_saved_request_is_listed_by_folder_sent_filled_from_its_environment_and_its_answers_listed() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "shop"]).await.ok();
    rig.run(&["board", "add", "shop", "Pack an order", "--body", "What it is for."]).await.ok();
    rig.run(&["project", "environment", "shop", "dev", "add"]).await.ok();
    rig.run(&["project", "environment", "shop", "dev", "set", "card=shop-1"]).await.ok();
    let saved =
        r#"{"method": "GET", "path": "/api/records/{{card}}", "title": "The card", "folder": "Cards"}"#;
    rig.run(&["api", "POST", "/api/projects/shop/requests", "--body", saved]).await.ok();
    let missing = r#"{"method": "GET", "path": "/api/records/shop-nowhere-1", "title": "Nowhere"}"#;
    rig.run(&["api", "POST", "/api/projects/shop/requests", "--body", missing]).await.ok();

    let listed = rig.run(&["api", "requests", "shop"]).await.ok();
    assert!(listed.contains("Cards\n  shop-requests-1  GET /api/records/{{card}}  The card"), "{listed}");
    assert!(listed.contains("(in no folder)"), "{listed}");
    let sent = rig.run(&["api", "run", "shop", "the card", "--environment", "dev"]).await.ok();
    let first = sent.lines().next().unwrap();
    assert!(first.starts_with("200 OK") && first.contains("(GET /api/records/shop-1)"), "{sent}");
    assert!(sent.contains("\"title\": \"Pack an order\""), "{sent}");
    let answers = rig.run(&["api", "answers", "shop", "shop-requests-1"]).await.ok();
    assert!(answers.starts_with("shop-responses-1  200 OK"), "{answers}");

    // Answered with a refusal, it says so and fails, and the answer is kept all the same.
    let refused = rig.run(&["api", "run", "shop", "Nowhere"]).await;
    assert!(refused.code != 0 && refused.err.contains("it was answered 404"), "{}", refused.err);
    let kept = rig.run(&["api", "answers", "shop", "nowhere"]).await.ok();
    assert!(kept.contains("404 Not Found"), "{kept}");
    // What is not there says how to find what is.
    let none = rig.run(&["api", "run", "shop", "elsewhere"]).await;
    assert!(none.code != 0 && none.err.contains("api requests shop"), "{}", none.err);
}
