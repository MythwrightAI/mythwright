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

/// The classic client's entry page as its build writes it (a copy kept here), but for the
/// addresses of what it loads.
const PAGE: &str = include_str!("../fixtures/client-index.html");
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

/// The lines the page served says under the mark, in the order it says them.
fn lines_in(served: &str) -> Vec<String> {
    let Some(at) = served.find("<p id=\"booting-lines\" aria-hidden=\"true\">") else { return Vec::new() };
    let said = &served[at..at + served[at..].find("</p>").unwrap()];
    said.split("<span style=\"--n:")
        .skip(1)
        .map(|one| one[one.find('>').unwrap() + 1..one.find("</span>").unwrap()].to_string())
        .collect()
}

#[tokio::test]
async fn the_loading_screen_says_its_lines_under_the_mark_as_text_and_none_where_it_is_told_none() {
    let (rig, folder) = new_factory().await;
    let shipped = kernel::booting::shipped();

    // The lines that ship, as the workspace was given them: each in the screen, after the mark and before its end,
    // with the style that shows them in turn in the head; the page's policy as it always is.
    let (served, policy) = page(&rig, "/").await;
    assert_eq!(policy, api::ui::CLIENT_POLICY);
    let said = lines_in(&served);
    let mut sorted = said.clone();
    sorted.sort();
    let mut expected = shipped.clone();
    expected.sort();
    assert_eq!(sorted, expected, "every line that ships, once: {served}");
    let screen = served.find("id=\"booting\"").unwrap();
    let lines_at = served.find("id=\"booting-lines\"").unwrap();
    assert!(screen < served.find(MARK).unwrap() && served.find(MARK).unwrap() < lines_at);
    assert!(!served[screen..lines_at].contains("</div>"), "the lines are in the screen: {served}");
    let sheet_at = served.find("<style id=\"booting-lines-sheet\">").expect("the lines' style in the page");
    assert!(sheet_at < served.find("</head>").unwrap() && sheet_at > served.find("app-one.css").unwrap());
    assert!(!served.contains("data-own") && !served.contains(SHEET), "the usual mark: {served}");
    // Which comes first is picked page by page: of a dozen pages, more than one begins with another line.
    let mut firsts = std::collections::BTreeSet::new();
    for _ in 0..12 {
        firsts.insert(lines_in(&page(&rig, "/").await.0)[0].clone());
    }
    assert!(firsts.len() > 1, "{firsts:?}");
    let stands = rig.read("/api/parts/booting").await;
    assert_eq!(
        stands["lines"],
        json!({ "path": "start/booting.txt", "standing": "shipped", "count": shipped.len(), "shown": true, "why": null }),
        "{stands}"
    );

    // The factory's own: said as text, never read as HTML; a remark and a line too long left out, the second said.
    write(
        &folder,
        "start/booting.txt",
        format!(
            "# Our own.\n<b>Bold</b> & \"brave\" </p><script>alert(1)</script>\n\n  Oiling   the gears \n{}\n",
            "x".repeat(81)
        ),
    );
    let (served, _) = page(&rig, "/").await;
    let mut said = lines_in(&served);
    said.sort();
    assert_eq!(
        said,
        [
            "&lt;b&gt;Bold&lt;/b&gt; &amp; &quot;brave&quot; &lt;/p&gt;&lt;script&gt;alert(1)&lt;/script&gt;",
            "Oiling the gears"
        ]
    );
    assert!(!served.contains("<b>Bold") && !served.contains("alert(1)</script>"), "{served}");
    let stands = rig.read("/api/parts/booting").await;
    assert_eq!(
        (&stands["lines"]["standing"], &stands["lines"]["count"]),
        (&json!("own"), &json!(2)),
        "{stands}"
    );
    assert!(
        stands["left"]
            .as_array()
            .unwrap()
            .contains(&json!("start/booting.txt: line 5 is longer than 80 letters, so it is left out")),
        "{stands}"
    );

    // With a sheet of the factory's own, the lines' style comes before it, so the sheet may place them elsewhere.
    write(&folder, "start/booting.css", "#booting-lines { top: auto; bottom: 10vh; }");
    let (served, _) = page(&rig, "/").await;
    assert!(
        served.find("<style id=\"booting-lines-sheet\">").unwrap() < served.find(SHEET).unwrap(),
        "{served}"
    );
    std::fs::remove_file(folder.join("start/booting.css")).unwrap();

    // Out of a window by `?nocss`, and off with the stylesheet: the screen says nothing.
    for path in ["/?nocss", "/shop/board?nocss=1"] {
        let (served, _) = page(&rig, path).await;
        assert!(lines_in(&served).is_empty() && !served.contains("id=\"booting-lines"), "{path}: {served}");
    }
    rig.call(Method::PUT, "/api/parts/css", Some(&rig.token), Some(json!({ "on": false }))).await;
    let (served, _) = page(&rig, "/").await;
    assert!(!served.contains("id=\"booting-lines"), "{served}");
    assert_eq!(rig.read("/api/parts/booting").await["lines"]["shown"], json!(false));
    rig.call(Method::PUT, "/api/parts/css", Some(&rig.token), Some(json!({ "on": true }))).await;

    // An empty file says none: the page as the client's build wrote it.
    write(&folder, "start/booting.txt", "# Nothing said while it loads.\n\n");
    let (served, _) = page(&rig, "/").await;
    assert!(!served.contains("id=\"booting-lines") && usual(&served), "{served}");
    assert_eq!(rig.read("/api/parts/booting").await["lines"]["count"], json!(0));

    // One a merge still marks says the lines that ship until it is put right, and why.
    write(
        &folder,
        "start/booting.txt",
        format!(
            "{}\nOurs\n{}\nTheirs\n{}\n",
            kernel::merged::MINE,
            kernel::merged::BETWEEN,
            kernel::merged::NOW
        ),
    );
    let (served, _) = page(&rig, "/").await;
    assert_eq!(lines_in(&served).len(), shipped.len(), "{served}");
    let stands = rig.read("/api/parts/booting").await;
    assert_eq!(stands["lines"]["standing"], json!("refused"), "{stands}");

    // Taken away: the lines that ship.
    std::fs::remove_file(folder.join("start/booting.txt")).unwrap();
    let (served, _) = page(&rig, "/").await;
    assert_eq!(lines_in(&served).len(), shipped.len(), "{served}");
}
