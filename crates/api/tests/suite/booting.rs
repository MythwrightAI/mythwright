//! A factory's own loading screen (`shaped::booted`, card 1205):
//! `start/booting.svg` of the application project, and `start/booting.css`
//! beside it, written by the daemon into the client's page as it serves it,
//! in place of the product's mark, so that it is there from the first frame.
//! Nothing in it runs and nothing it names leaves the machine; none, one
//! that cannot be read, `?nocss` and the stylesheet switched off give the
//! usual mark.

use std::path::{Path, PathBuf};

use base64::Engine;
use reqwest::{Method, StatusCode};
use serde_json::json;

use crate::Rig;

/// The client's own entry page as its build writes it, but for the
/// addresses of what it loads.
const PAGE: &str = include_str!("../../../../ui/index.html");
/// The product's mark, in the page as it ships.
const MARK: &str = "<svg viewBox=\"99 88 360 360\" aria-hidden=\"true\">";
/// The screen's sheet in the page.
const SHEET: &str = "<style id=\"booting-own\">";
/// One pixel, as a picture of the application project.
const PIXEL: &[u8] =
    &[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52];

/// A new factory that gives its workspace and serves the client's page,
/// signed in as its owner; and its application project's folder.
async fn new_factory() -> (Rig, PathBuf) {
    let mut rig = Rig::with("api-booting", |config, dir| {
        config.makes_owner = true;
        config.gives_workspace = true;
        let client = dir.join("client");
        std::fs::create_dir_all(client.join("assets")).unwrap();
        let page = PAGE
            .replace("%APP_JS%", "/assets/app-one.js")
            .replace("%APP_CSS%", "/assets/app-one.css")
            .replace("%BUILD%", "one")
            .replace("%LIVE%", "no");
        std::fs::write(client.join("index.html"), page).unwrap();
        std::fs::write(client.join("assets/app-one.js"), "// one").unwrap();
        config.ui_dir = Some(client);
    })
    .await;
    rig.token = rig.node().made.as_ref().expect("the start made the owner").token.clone();
    let id =
        rig.read("/api/parts").await["application"].as_str().expect("an application project").to_string();
    let project = rig.read(&format!("/api/projects/{id}")).await;
    let folder = PathBuf::from(project["path"].as_str().unwrap());
    (rig, folder)
}

/// The page served at `path` to a browser nobody has signed in yet, and the
/// policy it is sent with.
async fn page(rig: &Rig, path: &str) -> (String, String) {
    let answer = crate::client().get(format!("{}{path}", rig.url)).send().await.unwrap();
    assert_eq!(answer.status(), StatusCode::OK, "{path}");
    let policy = answer.headers()["content-security-policy"].to_str().unwrap().to_string();
    (answer.text().await.unwrap(), policy)
}

fn write(folder: &Path, path: &str, text: impl AsRef<[u8]>) {
    let file = folder.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

/// Whether a page shows the usual mark and nothing of the factory's own.
fn usual(served: &str) -> bool {
    served.contains(MARK) && !served.contains("data-own") && !served.contains(SHEET)
}

#[tokio::test]
async fn a_factorys_own_loading_screen_is_in_the_page_served_with_nothing_in_it_that_runs_or_reaches_out() {
    let (rig, folder) = new_factory().await;

    // None: the usual mark, and how it stands says where it would be.
    let (served, _) = page(&rig, "/").await;
    assert!(usual(&served), "{served}");
    let stands = rig.read("/api/parts/booting").await;
    assert_eq!(
        (&stands["path"], &stands["there"], &stands["used"], &stands["on"]),
        (&json!("start/booting.svg"), &json!(false), &json!(false), &json!(true)),
        "{stands}"
    );

    write(&folder, "start/glow.png", PIXEL);
    write(
        &folder,
        "start/booting.svg",
        "<svg viewBox=\"0 0 10 10\" onload=\"alert('svg')\">\
           <script>alert('script')</script>\
           <foreignObject><img xmlns=\"http://www.w3.org/1999/xhtml\" src=\"x\" onerror=\"alert('img')\"/></foreignObject>\
           <circle cx=\"5\" cy=\"5\" r=\"4\" class=\"pulse\" onclick=\"alert('click')\"/>\
           <image href=\"glow.png\" width=\"2\" height=\"2\"/>\
           <image href=\"https://example.com/far.png\" width=\"2\" height=\"2\"/>\
         </svg>",
    );
    write(
        &folder,
        "start/booting.css",
        "#booting > svg { width: 40vmin; background: url(glow.png); }\n\
         #booting { cursor: url(https://example.com/far.cur), auto; }\n\
         .pulse { fill: #ff8800; } /* </style><script>alert('sheet')</script> */",
    );

    // The page as anybody is first served it, at its top and at any address of the client's.
    for path in ["/", "/index.html", "/shop/board"] {
        let (served, policy) = page(&rig, path).await;
        assert_eq!(policy, api::ui::CLIENT_POLICY, "the page's policy is as it always is");
        assert!(!served.contains(MARK), "{path}: the usual mark gives way to the factory's own");
        assert!(served.contains("id=\"booting\" data-own"), "{path}: {served}");
        assert!(
            served.contains("<circle cx=\"5\" cy=\"5\" r=\"4\" class=\"pulse\"></circle>"),
            "{path}: its picture is in the page as it is: {served}"
        );
        assert!(
            served.contains("<image href=\"data:image/png;base64,"),
            "{path}: a picture beside it is put in the page"
        );
        let gone = ["alert('svg')", "alert('script')", "alert('img')", "alert('click')", "</style><script>"];
        for gone in gone.into_iter().chain(["onload", "onclick", "onerror", "foreignObject", "example.com"]) {
            assert!(!served.contains(gone), "{path}: `{gone}` is not in the page: {served}");
        }
        let sheet_at = served.find(SHEET).expect("the screen's sheet in the page");
        assert!(sheet_at < served.find("</head>").unwrap() && sheet_at > served.find("app-one.css").unwrap());
        assert!(served.contains("background: url(\"data:image/png;base64,"), "{served}");
        assert!(served.contains("cursor: none, auto;"), "an address elsewhere is taken out: {served}");
    }
    // What the client loads is as it is.
    let script = crate::client().get(format!("{}/assets/app-one.js", rig.url)).send().await.unwrap();
    assert_eq!(script.text().await.unwrap(), "// one");

    // How it stands says what was left out, each a sentence.
    let stands = rig.read("/api/parts/booting").await;
    assert_eq!(
        (&stands["used"], &stands["sheet_used"], &stands["drawn"]),
        (&json!(true), &json!(true), &json!("inline")),
        "{stands}"
    );
    let left: Vec<&str> = stands["left"].as_array().unwrap().iter().filter_map(|one| one.as_str()).collect();
    for said in [
        "start/booting.svg: `<script>` is left out",
        "start/booting.svg: `onload` is left out",
        "start/booting.svg: `<foreignObject>` is left out",
        "start/booting.svg: a link to `https://example.com/far.png` is left out",
        "start/booting.css: `url(https://example.com/far.cur)` is left out",
    ] {
        assert!(left.iter().any(|one| one.starts_with(said)), "`{said}` in {left:?}");
    }

    // One that moves by its own animations is drawn as an image of its own, which begins them from the first
    // frame where a picture in the page begins them only once the page has loaded; nothing in it as it was.
    write(
        &folder,
        "start/booting.svg",
        "<svg viewBox=\"0 0 10 10\"><script>alert('script')</script>\
           <circle r=\"4\"><animate attributeName=\"r\" values=\"2;4;2\" dur=\"1.2s\" repeatCount=\"indefinite\"/></circle>\
         </svg>",
    );
    let (served, _) = page(&rig, "/").await;
    let image = served.split("<img src=\"data:image/svg+xml;base64,").nth(1).expect("an image of its own");
    let image = base64::engine::general_purpose::STANDARD.decode(&image[..image.find('"').unwrap()]).unwrap();
    assert_eq!(
        String::from_utf8(image).unwrap(),
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 10 10\" aria-hidden=\"true\"><circle r=\"4\">\
         <animate attributeName=\"r\" values=\"2;4;2\" dur=\"1.2s\" repeatCount=\"indefinite\"></animate></circle></svg>"
    );
    assert!(served.contains("id=\"booting\" data-own") && !served.contains(MARK), "{served}");
    assert_eq!(rig.read("/api/parts/booting").await["drawn"], json!("image"));

    // Left out of one window by `?nocss`, however it is said.
    for path in ["/?nocss", "/shop/board?tab=x&nocss=1", "/?no%63ss"] {
        let (served, _) = page(&rig, path).await;
        assert!(usual(&served), "{path}: {served}");
    }

    // Off with the factory's own stylesheet, for everybody, and back.
    let (status, off) =
        rig.call(Method::PUT, "/api/parts/css", Some(&rig.token), Some(json!({ "on": false }))).await;
    assert_eq!(status, StatusCode::OK, "{off}");
    let (served, _) = page(&rig, "/").await;
    assert!(usual(&served), "{served}");
    assert_eq!(rig.read("/api/parts/booting").await["used"], json!(false));
    rig.call(Method::PUT, "/api/parts/css", Some(&rig.token), Some(json!({ "on": true }))).await;
    let (served, _) = page(&rig, "/").await;
    assert!(served.contains("data-own"), "{served}");

    // One that cannot be read: the usual mark, with its sheet still worn, and why.
    write(&folder, "start/booting.svg", "<svg><g></svg>");
    let (served, _) = page(&rig, "/").await;
    assert!(served.contains(MARK) && !served.contains("data-own") && served.contains(SHEET), "{served}");
    let stands = rig.read("/api/parts/booting").await;
    assert_eq!(
        (&stands["there"], &stands["used"], &stands["why"]),
        (
            &json!(true),
            &json!(false),
            &json!("`</svg>` ends `<g>`: it is not well formed, so it is not used")
        ),
        "{stands}"
    );

    // Taken away, both: the usual mark again.
    std::fs::remove_file(folder.join("start/booting.svg")).unwrap();
    std::fs::remove_file(folder.join("start/booting.css")).unwrap();
    let (served, _) = page(&rig, "/").await;
    assert!(usual(&served), "{served}");
}

#[tokio::test]
async fn how_the_loading_screen_stands_is_read_only_by_whoever_reads_themes() {
    let (rig, _) = new_factory().await;
    let (status, said) = rig.call(Method::GET, "/api/parts/booting", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{said}");
}
