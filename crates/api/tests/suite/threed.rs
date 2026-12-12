//! three in a page's frame and in an exported site (card 910, C7 and C9):
//! three as the client's build put it, served under every way in with the
//! headers a page in a place of its own reads it by; one import map in
//! every page a way in sends that has a script, laid under the page's own;
//! a frame of a site given the same; and an exported site given its
//! frame's whole folder, three where a frame imports it, by a path from
//! where each file is, and notes that say how it is to be served.

use std::path::Path;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

fn write(dir: &Path, path: &str, text: &str) {
    let file = dir.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

/// A client of its own, holding three as the build puts it: three, its core, two addons (one importing the other),
/// one no frame names, its licence and notices.
fn client(dir: &Path) {
    write(dir, "index.html", "<!doctype html><meta name=\"build\" content=\"b1\"><title>client</title>");
    write(dir, "_app/three/three.module.js", "export * from './three.core.js';\n");
    write(dir, "_app/three/three.core.js", "export const REVISION = '187';\n");
    write(
        dir,
        "_app/three/addons/controls/OrbitControls.js",
        "import { REVISION } from 'three';\nimport { ease } from '../math/Ease.js';\nexport class OrbitControls {}\n",
    );
    write(dir, "_app/three/addons/math/Ease.js", "export const ease = 1;\n");
    write(dir, "_app/three/addons/loaders/Unused.js", "export const unused = 1;\n");
    write(dir, "_app/three/LICENSE", "The MIT License\n");
    write(dir, "_app/three/NOTICES.txt", "What three carries besides its own work\n");
}

async fn rig() -> Rig {
    let rig = Rig::with("api-three", |config, dir| {
        client(&dir.join("client"));
        config.ui_dir = Some(dir.join("client"));
    })
    .await;
    Rig::owned(rig).await
}

async fn put(rig: &Rig, path: &str, content: &str) {
    let body = json!({ "path": path, "content": content });
    let (status, said) = rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{path}: {said}");
}

async fn read(rig: &Rig, path: &str) -> String {
    rig.read(&format!("/api/projects/shop/file?path={path}")).await["content"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

/// Asks with no credential at all: its status, its headers' values by name, and its body.
async fn fetch(rig: &Rig, path: &str) -> (StatusCode, impl Fn(&str) -> String + use<>, String) {
    let got = crate::client().get(format!("{}{path}", rig.url)).send().await.unwrap();
    let headers = got.headers().clone();
    let header =
        move |name: &str| headers.get(name).map(|one| one.to_str().unwrap().to_string()).unwrap_or_default();
    (got.status(), header, got.text().await.unwrap())
}

const SCENE: &str = "<!doctype html><html><head><title>Hero</title></head><body><canvas></canvas><script type=\"importmap\">{\"imports\":{\"d3\":\"./lib/d3.js\"}}</script><script type=\"module\" src=\"hero.js\"></script></body></html>\n";
const HERO: &str = "import * as THREE from 'three';\nimport { OrbitControls } from 'three/addons/controls/OrbitControls.js';\nconst model = await fetch('./models/chair.glb');\n";

#[tokio::test]
async fn three_is_served_under_every_way_in_and_a_page_with_a_script_is_given_one_import_map() {
    let rig = rig().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    put(&rig, "scenes/hero/index.html", SCENE).await;
    put(&rig, "scenes/hero/hero.js", HERO).await;
    put(&rig, "scenes/hero/plain.html", "<p>No script.</p>\n").await;
    // A folder of the project's own called `_app/` is not what a way in serves there.
    put(&rig, "_app/three/three.module.js", "export const theirs = true;\n").await;
    let (status, way) = rig
        .call(
            Method::POST,
            "/api/livepages/way",
            Some(&rig.token),
            Some(json!({ "project": "shop", "path": "scenes/hero/index.html" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{way}");
    let page = way["path"].as_str().unwrap().to_string();
    let root = page.trim_end_matches("scenes/hero/index.html").to_string();
    let (status, _, html) = fetch(&rig, &page).await;
    assert_eq!(status, StatusCode::OK, "{html}");
    assert_eq!(html.matches("importmap").count(), 1, "one map: {html}");
    let map: Value = serde_json::from_str(
        html.split("<script type=\"importmap\">").nth(1).unwrap().split("</script>").next().unwrap(),
    )
    .unwrap();
    assert_eq!(map["imports"]["three"], format!("{root}_app/three/three.module.js"), "{html}");
    assert_eq!(map["imports"]["three/addons/"], format!("{root}_app/three/addons/"));
    assert_eq!(map["imports"]["d3"], "./lib/d3.js", "the page's own stands");
    assert!(html.find("importmap").unwrap() < html.find("type=\"module\"").unwrap(), "{html}");
    let (_, _, plain) = fetch(&rig, &format!("{root}scenes/hero/plain.html")).await;
    assert_eq!(plain, "<p>No script.</p>\n", "a page with no script is sent as it is");
    let (_, _, script) = fetch(&rig, &format!("{root}scenes/hero/hero.js")).await;
    assert_eq!(script, HERO, "a script is sent as it is");

    for (file, holds) in
        [("three.module.js", "./three.core.js"), ("addons/controls/OrbitControls.js", "OrbitControls")]
    {
        let (status, header, body) = fetch(&rig, &format!("{root}_app/three/{file}")).await;
        assert_eq!(status, StatusCode::OK, "{file}: {body}");
        assert!(body.contains(holds), "the client's, never the project's: {body}");
        assert_eq!(header("access-control-allow-origin"), "*", "read by a page in a place of its own");
        assert_eq!(header("x-content-type-options"), "nosniff");
        assert!(header("content-type").starts_with("text/javascript"), "{}", header("content-type"));
        assert!(
            header("content-security-policy").starts_with("sandbox allow-scripts"),
            "{}",
            header("content-security-policy")
        );
    }
    let (status, _, _) = fetch(&rig, &format!("{root}_app/three/nothing.js")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, _) = fetch(&rig, "/pages/in/no-such-way/_app/three/three.module.js").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "only under a way in there is");
}

/// A site whose home page runs `page` of Shop in a frame, among a topic's words.
async fn site_framing(rig: &Rig, page: &str) {
    let about = rig
        .send("/api/pages", json!({ "title": "About", "body": format!("[Scene](/shop/repo/{page}?h=400)"), "project": "shop" }))
        .await;
    let about = about["id"].as_str().unwrap().to_string();
    let init = rig
        .send("/api/apply", json!({ "blueprint": "std/design-library", "project": "shop", "wait": true }))
        .await;
    assert_eq!(init["finished"]["status"], "ok", "{init}");
    let site =
        json!({ "title": "Shop", "pages": [{ "route": "/", "page": about, "template": "article-page" }] });
    put(rig, "design/site.json", &site.to_string()).await;
}

#[tokio::test]
async fn a_sites_frame_is_given_the_map_live_and_an_export_its_whole_folder_and_three_where_it_imports_it() {
    let rig = rig().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    put(&rig, "scenes/hero/index.html", SCENE).await;
    put(&rig, "scenes/hero/hero.js", HERO).await;
    put(&rig, "scenes/hero/models/chair.glb", "glTF").await;
    put(&rig, "scenes/hero/lib/d3.js", "export const d3 = 1;\n").await;
    site_framing(&rig, "scenes/hero/index.html").await;

    // Live: the frame's page, and three, under the site's way in.
    let way = rig.send("/api/sites/way", json!({ "project": "shop" })).await;
    let way = way["path"].as_str().unwrap().to_string();
    let (status, _, html) = fetch(&rig, &format!("{way}_frames/shop/scenes/hero/index.html")).await;
    assert_eq!(status, StatusCode::OK, "{html}");
    assert!(html.contains(&format!("\"three\":\"{way}_app/three/three.module.js\"")), "{html}");
    let (status, header, _) = fetch(&rig, &format!("{way}_app/three/three.core.js")).await;
    assert_eq!((status, header("access-control-allow-origin")), (StatusCode::OK, "*".to_string()));

    // Exported: the frame's folder whole, each HTML file mapped from where it is, three once at the top.
    let published = rig.send("/api/projects/shop/design/publish", json!({})).await;
    let files: Vec<&str> = published["files"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    for file in [
        "site/_frames/shop/scenes/hero/index.html",
        "site/_frames/shop/scenes/hero/hero.js",
        "site/_frames/shop/scenes/hero/models/chair.glb",
        "site/_frames/shop/scenes/hero/lib/d3.js",
        "site/_app/three/three.module.js",
        "site/_app/three/three.core.js",
        "site/_app/three/addons/controls/OrbitControls.js",
        "site/_app/three/addons/math/Ease.js",
        "site/_app/three/LICENSE",
        "site/_app/three/NOTICES.txt",
    ] {
        assert!(files.contains(&file), "{file} in {files:?}");
    }
    assert!(!files.contains(&"site/_app/three/addons/loaders/Unused.js"), "only what is imported: {files:?}");
    let exported = read(&rig, "site/_frames/shop/scenes/hero/index.html").await;
    assert!(exported.contains("\"three\":\"../../../../_app/three/three.module.js\""), "{exported}");
    let notes: Vec<&str> = published["notes"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(
        notes.iter().any(|note| note.contains("Access-Control-Allow-Origin")),
        "how it is served: {notes:?}"
    );

    // Published again: the same files.
    let again = rig.send("/api/projects/shop/design/publish", json!({})).await;
    assert_eq!(again["files"], published["files"]);
    assert_eq!(again["removed"], json!([]), "{again}");
}

#[tokio::test]
async fn a_site_with_no_frame_that_imports_three_is_given_none_and_a_frame_where_the_site_goes_only_what_it_names()
 {
    let rig = rig().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    // A scene in the folder the site is published into: its folder is never copied whole, and its source stays.
    put(&rig, "site/hero.html", "<script src=\"run.js\"></script>\n").await;
    put(&rig, "site/run.js", "document.title = 'run';\n").await;
    put(&rig, "site/other.js", "export const other = 1;\n").await;
    site_framing(&rig, "site/hero.html").await;
    let published = rig.send("/api/projects/shop/design/publish", json!({})).await;
    let files: Vec<&str> = published["files"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(files.contains(&"site/_frames/shop/site/run.js"), "what its HTML names: {files:?}");
    assert!(!files.contains(&"site/_frames/shop/site/other.js"), "and not its folder: {files:?}");
    assert!(!files.iter().any(|file| file.contains("_app/three")), "no frame imports three: {files:?}");
    let notes: Vec<&str> = published["notes"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(
        notes
            .iter()
            .any(|note| note.contains("`site/hero.html`") && note.contains("is where the site is published")),
        "{notes:?}"
    );
    let again = rig.send("/api/projects/shop/design/publish", json!({})).await;
    assert_eq!(again["files"], published["files"], "published twice, the same files");
}
