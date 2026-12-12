//! A model on a page of a site (card 910, C8): its frame names the program's own viewer, which a way in serves as a
//! frame's page (with its own `blob:` and `data:` read), the model and what a glTF names beside it are answered by
//! the live preview under `assets/_files/<project>/` as whoever reads it may read them, and an export writes them
//! there, the viewer and the parts of three it imports, and notes that say what a site cannot draw.

use std::path::Path;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

fn write(dir: &Path, path: &str, text: &str) {
    let file = dir.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

/// A client of its own, holding the viewer and three as the build puts them.
fn client(dir: &Path) {
    write(dir, "index.html", "<!doctype html><meta name=\"build\" content=\"b1\"><title>client</title>");
    write(
        dir,
        "_app/model/index.html",
        "<!doctype html><script type=\"module\" src=\"viewer.js\"></script>\n",
    );
    write(
        dir,
        "_app/model/viewer.js",
        "import{Color}from\"three\";import{GLTFLoader}from\"three/addons/loaders/GLTFLoader.js\";\n",
    );
    write(dir, "_app/three/three.module.js", "export * from './three.core.js';\n");
    write(dir, "_app/three/three.core.js", "export const REVISION = '187';\n");
    write(
        dir,
        "_app/three/addons/loaders/GLTFLoader.js",
        "import { Loader } from 'three';\nexport class GLTFLoader {}\n",
    );
    write(dir, "_app/three/addons/loaders/Unused.js", "export const unused = 1;\n");
    write(dir, "_app/three/LICENSE", "The MIT License\n");
    write(dir, "_app/three/NOTICES.txt", "What three carries besides its own work\n");
}

async fn rig() -> Rig {
    let rig = Rig::with("api-modelblock", |config, dir| {
        client(&dir.join("client"));
        config.ui_dir = Some(dir.join("client"));
    })
    .await;
    Rig::owned(rig).await
}

async fn put(rig: &Rig, project: &str, path: &str, content: &str) {
    let body = json!({ "path": path, "content": content });
    let route = format!("/api/projects/{project}/file");
    let (status, said) = rig.call(Method::PUT, &route, Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{path}: {said}");
}

async fn fetch(rig: &Rig, path: &str) -> (StatusCode, impl Fn(&str) -> String + use<>, String) {
    let got = crate::client().get(format!("{}{path}", rig.url)).send().await.unwrap();
    let headers = got.headers().clone();
    let header =
        move |name: &str| headers.get(name).map(|one| one.to_str().unwrap().to_string()).unwrap_or_default();
    (got.status(), header, got.text().await.unwrap())
}

const CHAIR: &str =
    r#"{"asset":{"version":"2.0"},"buffers":[{"uri":"chair.bin"}],"images":[{"uri":"textures/wood.png"}]}"#;
const SQUASHED: &str = r#"{"asset":{"version":"2.0"},"extensionsUsed":["KHR_draco_mesh_compression"]}"#;

/// Shop, and a page of Garden (another project) holding `body`, on Shop's site at `/`.
async fn site(rig: &Rig, body: &str) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/projects", json!({ "name": "Garden", "set_up": false })).await;
    let about = rig.send("/api/pages", json!({ "title": "About", "body": body, "project": "garden" })).await;
    let about = about["id"].as_str().unwrap().to_string();
    let init = rig
        .send("/api/apply", json!({ "blueprint": "std/design-library", "project": "shop", "wait": true }))
        .await;
    assert_eq!(init["finished"]["status"], "ok", "{init}");
    let site =
        json!({ "title": "Shop", "pages": [{ "route": "/", "page": about, "template": "article-page" }] });
    put(rig, "shop", "design/site.json", &site.to_string()).await;
}

#[tokio::test]
async fn a_model_block_is_a_frame_of_the_viewer_reading_its_projects_files_live_and_in_an_export() {
    let rig = rig().await;
    site(&rig, "A chair:\n\n```model\nfile: models/chair.gltf\nalt: A wooden chair\nheight: 420\n```\n")
        .await;
    put(&rig, "garden", "models/chair.gltf", CHAIR).await;
    put(&rig, "garden", "models/chair.bin", "bytes").await;
    put(&rig, "garden", "models/textures/wood.png", "png").await;

    // Live: the page frames the viewer, which is sent as a frame's page is; the model is the page's project's.
    let way = rig.send("/api/sites/way", json!({ "project": "shop" })).await;
    let way = way["path"].as_str().unwrap().to_string();
    let (status, _, page) = fetch(&rig, &way).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert!(
        page.contains("_app/model/index.html#file=garden%2Fmodels%2Fchair.gltf&amp;alt=A%20wooden%20chair")
            || page
                .contains("_app/model/index.html#file=garden%2Fmodels%2Fchair.gltf&alt=A%20wooden%20chair"),
        "{page}"
    );
    let (status, header, _) = fetch(&rig, &format!("{way}_app/model/index.html")).await;
    assert_eq!(status, StatusCode::OK);
    let policy = header("content-security-policy");
    assert!(policy.contains("connect-src blob: data: http://"), "its own pictures and buffers: {policy}");
    assert!(!policy.contains("frame-ancestors"), "framed by a page in a place of its own: {policy}");
    assert!(policy.contains("worker-src 'none'"), "{policy}");
    let (_, header, _) = fetch(&rig, &format!("{way}_app/model/viewer.js")).await;
    assert!(header("content-security-policy").contains("frame-ancestors"), "a script is sent as three's are");
    for (file, holds) in [
        ("models/chair.gltf", "chair.bin"),
        ("models/chair.bin", "bytes"),
        ("models/textures/wood.png", "png"),
    ] {
        let (status, header, body) = fetch(&rig, &format!("{way}assets/_files/garden/{file}")).await;
        assert_eq!((status, body.contains(holds)), (StatusCode::OK, true), "{file}: {body}");
        assert_eq!(header("access-control-allow-origin"), "*");
    }
    let (_, header, _) = fetch(&rig, &format!("{way}assets/_files/garden/models/chair.gltf")).await;
    assert_eq!(header("content-type"), "model/gltf+json");
    let (status, _, _) =
        fetch(&rig, &format!("{way}assets/_files/garden/..%2Fshop%2Fdesign%2Fsite.json")).await;
    assert_ne!(status, StatusCode::OK, "nothing out of the project's own files");

    // Exported: the model and what it names under its project, the viewer and only the three it imports.
    let published = rig.send("/api/projects/shop/design/publish", json!({})).await;
    let files: Vec<&str> = published["files"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    for file in [
        "site/assets/_files/garden/models/chair.gltf",
        "site/assets/_files/garden/models/chair.bin",
        "site/assets/_files/garden/models/textures/wood.png",
        "site/_app/model/index.html",
        "site/_app/model/viewer.js",
        "site/_app/three/three.module.js",
        "site/_app/three/three.core.js",
        "site/_app/three/addons/loaders/GLTFLoader.js",
    ] {
        assert!(files.contains(&file), "{file} in {files:?}");
    }
    assert!(!files.contains(&"site/_app/three/addons/loaders/Unused.js"), "{files:?}");
    let notes: Vec<&str> = published["notes"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(notes.iter().any(|note| note.contains("assets/_files/")), "how it is served: {notes:?}");
    let again = rig.send("/api/projects/shop/design/publish", json!({})).await;
    assert_eq!(again["files"], published["files"], "published twice, the same files");
}

#[tokio::test]
async fn a_model_a_site_cannot_decode_or_that_is_not_there_is_said_in_the_notes() {
    let rig = rig().await;
    let body = "```model\nfile: models/squashed.glb\n```\n\n```model\nfile: private/secret.gltf\n```\n";
    site(&rig, body).await;
    let mut glb = Vec::new();
    for word in [0x4654_6c67u32, 2, (20 + SQUASHED.len()) as u32, SQUASHED.len() as u32, 0x4e4f_534a] {
        glb.extend_from_slice(&word.to_le_bytes());
    }
    glb.extend_from_slice(SQUASHED.as_bytes());
    let text = String::from_utf8(glb).unwrap();
    put(&rig, "garden", "models/squashed.glb", &text).await;
    let published = rig.send("/api/projects/shop/design/publish", json!({})).await;
    let notes: Vec<&str> = published["notes"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(
        notes.iter().any(|note| note.contains("models/squashed.glb") && note.contains("Draco")),
        "{notes:?}"
    );
    assert!(
        notes.iter().any(|note| note.contains("private/secret.gltf") && note.contains("not there")),
        "{notes:?}"
    );
}
