//! A scope that writes a project's files and nothing else of it (card 1379, decision 0040): `files:write` writes,
//! makes, moves and removes a project's files and folders, by every route that does, and reaches none of what says
//! how the factory works there: its settings files and its own blueprints however they are written or linked to,
//! the factory's place for its own, the application project's files, its settings and the project itself. Whoever
//! holds `projects:write`, as every key made before it, writes every file as before.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::held::{key, said};

/// Writes `content` at `path` of shop with `token`: how it went, and what was said.
async fn write(rig: &Rig, token: &str, path: &str, content: &str) -> (StatusCode, Value) {
    let asked = json!({ "path": path, "content": content });
    rig.call(Method::PUT, "/api/projects/shop/file", Some(token), Some(asked)).await
}

/// What shop's file at `path` holds, read by its owner; nothing where it is not there.
async fn reads(rig: &Rig, path: &str) -> Option<String> {
    let (status, read) =
        rig.call(Method::GET, &format!("/api/projects/shop/file?path={path}"), Some(&rig.token), None).await;
    status.is_success().then(|| read["content"].as_str().unwrap_or_default().to_string())
}

/// Writes `bytes` as they are at `path` of shop with `token`.
async fn put_raw(rig: &Rig, token: &str, path: &str, bytes: &[u8]) -> StatusCode {
    let asked =
        crate::client().put(format!("{}/api/projects/shop/raw?path={path}", rig.url)).bearer_auth(token);
    asked.body(bytes.to_vec()).send().await.unwrap().status()
}

#[tokio::test]
async fn a_key_of_files_write_writes_a_projects_files_by_every_route_and_nothing_else_of_it() {
    let rig = Rig::owned(Rig::with("api-fileswrite", |_, _| {}).await).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let files = key(&rig, &["files:write", "projects:read"]).await;

    // Its own files, every way they are written: as text, as they are, a folder, brought in, and taken away.
    let (status, written) = write(&rig, &files, "prototype/index.html", "<h1>Tiles</h1>").await;
    assert_eq!(status, StatusCode::OK, "{written}");
    assert_eq!(reads(&rig, "prototype/index.html").await.as_deref(), Some("<h1>Tiles</h1>"));
    assert_eq!(put_raw(&rig, &files, "prototype/tile.png", b"\x89PNG").await, StatusCode::OK);
    let folder = json!({ "path": "prototype/assets" });
    let (status, made) =
        rig.call(Method::POST, "/api/projects/shop/folders", Some(&files), Some(folder)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let brought = crate::client()
        .post(format!("{}/api/projects/shop/files?folder=prototype&name=notes.txt", rig.url))
        .bearer_auth(&files)
        .body("brought")
        .send()
        .await
        .unwrap();
    assert_eq!(brought.status(), StatusCode::OK);
    let (status, gone) = rig
        .call(Method::DELETE, "/api/projects/shop/file?path=prototype/notes.txt", Some(&files), None)
        .await;
    assert_eq!(status, StatusCode::OK, "{gone}");

    // Nothing that says how the factory works there, however it is written.
    let settings = format!("{}/team/shop.toml", brand::ID);
    let shouted = format!("{}/team/shop.toml", brand::ID.to_uppercase());
    for path in [settings.as_str(), &shouted, "./{settings}", "@blueprints/words.md"] {
        let path = path.replace("{settings}", &settings);
        let (status, refused) = write(&rig, &files, &path, "kind = \"team\"\n").await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{path}: {refused}");
        assert!(said(&refused).contains("takes `projects:write`"), "{path}: {refused}");
        assert_eq!(reads(&rig, &path).await, None, "{path} was not written");
    }
    let (status, refused) = rig
        .call(Method::POST, "/api/projects/shop/folders", Some(&files), Some(json!({ "path": brand::ID })))
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    // Nor by a link in the project to the folder of its settings.
    #[cfg(unix)]
    {
        let dir = rig.dir.join("data").join("projects").join("shop");
        std::fs::create_dir_all(dir.join(brand::ID)).unwrap();
        std::os::unix::fs::symlink(dir.join(brand::ID), dir.join("linked")).unwrap();
        let (status, refused) = write(&rig, &files, "linked/team/shop.toml", "kind = \"team\"\n").await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    }

    // Nor its settings, nor the project itself, nor another.
    let text = json!({ "text": "kind = \"board\"\nname = \"shop\"\n", "over": true });
    let (status, refused) =
        rig.call(Method::POST, "/api/projects/shop/settings/board/apply", Some(&files), Some(text)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let (status, refused) =
        rig.call(Method::PATCH, "/api/projects/shop", Some(&files), Some(json!({ "name": "Tiles" }))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let (status, refused) = rig
        .call(Method::POST, "/api/projects", Some(&files), Some(json!({ "name": "Yard", "set_up": false })))
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let (status, refused) = rig.call(Method::DELETE, "/api/projects/shop", Some(&files), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
}

#[tokio::test]
async fn projects_write_writes_every_file_as_before_and_files_write_never_the_application_projects() {
    let rig = Rig::owned(Rig::with("api-fileswrite-whole", |_, _| {}).await).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    // A key made with `projects:write` before `files:write` was: every file, the settings files among them.
    let whole = key(&rig, &["projects:write", "projects:read"]).await;
    let settings = format!("{}/notes/kept.md", brand::ID);
    for path in ["prototype/index.html", settings.as_str(), "@blueprints/words.md"] {
        let (status, written) = write(&rig, &whole, path, "written").await;
        assert_eq!(status, StatusCode::OK, "{path}: {written}");
    }
    assert_eq!(put_raw(&rig, &whole, "prototype/tile.png", b"\x89PNG").await, StatusCode::OK);
    // The application project's files are the factory's own parts: `files:write` writes none of them.
    rig.node().app.studio.projects.parts_in(Some("shop".to_string()));
    let files = key(&rig, &["files:write", "projects:read"]).await;
    let (status, refused) = write(&rig, &files, "prototype/index.html", "over").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("application project"), "{refused}");
    assert_eq!(put_raw(&rig, &files, "prototype/tile.png", b"over").await, StatusCode::FORBIDDEN);
    let (status, written) = write(&rig, &whole, "prototype/index.html", "over").await;
    assert_eq!(status, StatusCode::OK, "{written}");
    // And a key that holds neither is told the scope most would ask for.
    let reader = key(&rig, &["projects:read"]).await;
    let (status, refused) = write(&rig, &reader, "prototype/index.html", "over").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("needs `projects:write`"), "{refused}");
}
