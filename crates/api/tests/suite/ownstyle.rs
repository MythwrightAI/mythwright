//! A factory's own stylesheet (`shaped::styled`): `styles/custom.css` of
//! the application project, served to whoever reads the client's themes,
//! with what it names beside it reached through the daemon; said to every
//! page as it is saved; and switched off for everybody by whoever manages
//! the factory.

use std::path::PathBuf;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::{Rig, soon};

const SHEET: &str = "styles/custom.css";

/// A new factory that gives its workspace, signed in as its owner.
async fn new_factory() -> Rig {
    let mut rig = Rig::with("api-ownstyle", |config, _| {
        config.makes_owner = true;
        config.gives_workspace = true;
    })
    .await;
    rig.token = rig.node().made.as_ref().expect("the start made the owner").token.clone();
    rig
}

/// The application project's id and folder.
async fn application(rig: &Rig) -> (String, PathBuf) {
    let id =
        rig.read("/api/parts").await["application"].as_str().expect("an application project").to_string();
    let project = rig.read(&format!("/api/projects/{id}")).await;
    (id, PathBuf::from(project["path"].as_str().unwrap()))
}

/// What a GET of `path` answers with `token`, if any: its status, its
/// headers and its body as text.
async fn fetched(
    rig: &Rig,
    path: &str,
    token: Option<&str>,
) -> (StatusCode, reqwest::header::HeaderMap, String) {
    let mut asked = reqwest::Client::new().get(format!("{}{path}", rig.url));
    if let Some(token) = token {
        asked = asked.bearer_auth(token);
    }
    let answer = asked.send().await.unwrap();
    let (status, headers) = (answer.status(), answer.headers().clone());
    (status, headers, answer.text().await.unwrap())
}

/// Somebody invited who does not manage the factory: their token.
async fn member(rig: &Rig) -> String {
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let code = rig.send("/api/invites", json!({})).await["code"].as_str().unwrap().to_string();
    let grace =
        json!({ "email": "grace@example.com", "name": "Grace", "password": "correct horse", "invite": code });
    let (status, grace) = rig.call(Method::POST, "/api/auth/register", None, Some(grace)).await;
    assert_eq!(status, StatusCode::OK, "{grace}");
    grace["token"].as_str().unwrap().to_string()
}

/// Waits on `stream` for the next `part.style` it is told, and what it says
/// (each event is a line `data: {"topic": ..., "data": ...}`).
async fn told(stream: &mut reqwest::Response, seen: &mut String) -> Value {
    soon("the stylesheet's change told on the stream", async {
        loop {
            if let Some(at) = seen.find("part.style") {
                let line_start = seen[..at].rfind("data:").expect("an event's data line");
                let line_end = seen[line_start..].find('\n').map(|end| line_start + end);
                if let Some(end) = line_end {
                    let event: Value = serde_json::from_str(seen[line_start + 5..end].trim()).unwrap();
                    seen.replace_range(..end, "");
                    return event["data"].clone();
                }
            }
            let chunk = stream.chunk().await.unwrap().expect("the stream goes on");
            seen.push_str(&String::from_utf8_lossy(&chunk));
        }
    })
    .await
}

#[tokio::test]
async fn the_factorys_own_stylesheet_is_served_to_everybody_signed_in_and_said_as_it_is_saved_or_switched() {
    let rig = new_factory().await;
    let (application, folder) = application(&rig).await;
    let grace = member(&rig).await;

    // None: nothing to wear, and how it stands says where it would be.
    let (status, _, body) = fetched(&rig, "/api/parts/style", Some(&grace)).await;
    assert_eq!((status, body.as_str()), (StatusCode::NO_CONTENT, ""));
    let stands = rig.read("/api/parts/css").await;
    assert_eq!(
        (&stands["path"], &stands["project"], &stands["there"], &stands["on"]),
        (&json!(SHEET), &json!(application), &json!(false), &json!(true)),
        "{stands}"
    );
    // Nobody signed in reads nothing of it.
    for path in ["/api/parts/style", "/api/parts/css", "/api/parts/style/file?path=styles/hud.png"] {
        let (status, _, body) = fetched(&rig, path, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{path}: {body}");
    }

    // Saved through the daemon, as an editor does: said to a member's page, and served to them as it is, with a
    // picture beside it reached through the daemon and an address elsewhere as it was written.
    let opened = reqwest::Client::new().get(format!("{}/api/events", rig.url)).bearer_auth(&grace);
    let mut stream = opened.send().await.unwrap();
    assert_eq!(stream.status(), StatusCode::OK);
    let mut seen = String::new();
    let sheet = ".sidebar::after { border-color: #ff8800; background: url(hud.png); }\n\
                 .rail { background: url(https://example.com/x.png); }\n";
    let body = json!({ "path": SHEET, "content": sheet });
    let (status, written) = rig
        .call(Method::PUT, &format!("/api/projects/{application}/file"), Some(&rig.token), Some(body))
        .await;
    assert_eq!(status, StatusCode::OK, "{written}");
    let said = told(&mut stream, &mut seen).await;
    assert_eq!(
        (&said["there"], &said["on"], &said["path"]),
        (&json!(true), &json!(true), &json!(SHEET)),
        "{said}"
    );
    let version = said["version"].as_str().expect("a version").to_string();
    let (status, headers, served) = fetched(&rig, "/api/parts/style?by=ab12", Some(&grace)).await;
    assert_eq!(status, StatusCode::OK, "{served}");
    assert_eq!(headers["content-type"], "text/css; charset=utf-8");
    assert_eq!(headers["cache-control"], "no-store");
    assert!(
        served.contains("url(\"/api/parts/style/file?path=styles/hud.png&by=ab12\")")
            && served.contains("url(https://example.com/x.png)")
            && served.contains("border-color: #ff8800"),
        "{served}"
    );

    // What it names: a picture of the application project, inert by itself; nothing but a picture or a font.
    std::fs::write(folder.join("styles/hud.png"), b"\x89PNG\r\n\x1a\nnot really").unwrap();
    let (status, headers, _) = fetched(&rig, "/api/parts/style/file?path=styles/hud.png", Some(&grace)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        (&headers["content-type"], &headers["x-content-type-options"]),
        (&"image/png".parse().unwrap(), &"nosniff".parse().unwrap())
    );
    assert!(headers["content-security-policy"].to_str().unwrap().starts_with("sandbox"));
    for path in [SHEET, "README.md", "../outside.png", "styles/../../x.png"] {
        let (status, _, body) =
            fetched(&rig, &format!("/api/parts/style/file?path={path}"), Some(&grace)).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}: {body}");
    }

    // Saved by another program straight into the folder: heard, said, and served as it now is.
    let again = sheet.replace("#ff8800", "#00ccff");
    std::fs::write(folder.join(SHEET), &again).unwrap();
    let said = told(&mut stream, &mut seen).await;
    assert_ne!(said["version"].as_str(), Some(version.as_str()), "{said}");
    let (_, _, served) = fetched(&rig, "/api/parts/style", Some(&grace)).await;
    assert!(served.contains("#00ccff"), "{served}");

    // Switched off: only by whoever manages the factory, said to every page, and served to nobody.
    let (status, refused) =
        rig.call(Method::PUT, "/api/parts/css", Some(&grace), Some(json!({ "on": false }))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let (status, off) =
        rig.call(Method::PUT, "/api/parts/css", Some(&rig.token), Some(json!({ "on": false }))).await;
    assert_eq!((status, &off["on"], &off["there"]), (StatusCode::OK, &json!(false), &json!(true)), "{off}");
    let said = told(&mut stream, &mut seen).await;
    assert_eq!((&said["on"], said["by"].as_str().is_some()), (&json!(false), true), "{said}");
    let (status, _, body) = fetched(&rig, "/api/parts/style", Some(&grace)).await;
    assert_eq!((status, body.as_str()), (StatusCode::NO_CONTENT, ""));
    // And on again; taken away, there is none.
    rig.call(Method::PUT, "/api/parts/css", Some(&rig.token), Some(json!({ "on": true }))).await;
    assert_eq!(told(&mut stream, &mut seen).await["on"], json!(true));
    std::fs::remove_file(folder.join(SHEET)).unwrap();
    let said = told(&mut stream, &mut seen).await;
    assert_eq!((&said["there"], &said["version"]), (&json!(false), &Value::Null), "{said}");
    let (status, _, _) = fetched(&rig, "/api/parts/style", Some(&grace)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(rig.count_of("part.style").await, 5);
}

#[tokio::test]
async fn a_factory_with_no_application_project_wears_no_stylesheet_and_still_keeps_the_switch() {
    let rig = Rig::new().await;
    let (status, _, _) = fetched(&rig, "/api/parts/style", Some(&rig.token)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let stands = rig.read("/api/parts/css").await;
    assert_eq!(
        (&stands["project"], &stands["there"], &stands["on"]),
        (&Value::Null, &json!(false), &json!(true))
    );
    let (status, off) =
        rig.call(Method::PUT, "/api/parts/css", Some(&rig.token), Some(json!({ "on": false }))).await;
    assert_eq!((status, &off["on"]), (StatusCode::OK, &json!(false)), "{off}");
    let (status, refused) = rig.call(Method::PUT, "/api/parts/css", Some(&rig.token), Some(json!({}))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
}
