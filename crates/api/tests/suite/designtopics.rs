//! A topic or a wiki of the factory's as pages of a project's site (card
//! 713): a route of `design/site.json` that names one, drawn in the
//! template that ships with the library by the client's own renderer of a
//! topic, run in the daemon's engine; the same page published as files and
//! served live; a page of a project run among its words in a frame of its
//! own; its pictures beside it; and nothing of a topic for whoever may not
//! read it.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

fn id(made: &Value) -> String {
    made["id"].as_str().unwrap_or_else(|| panic!("no id: {made}")).to_string()
}

async fn put(rig: &Rig, path: &str, content: &str) {
    let body = json!({ "path": path, "content": content });
    let (status, said) =
        rig.call(Method::PUT, "/api/projects/ponds/file", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{path}: {said}");
}

async fn read(rig: &Rig, path: &str) -> String {
    rig.read(&format!("/api/projects/ponds/file?path={path}")).await["content"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

/// A simulation as an agent makes one: a page that stands alone, with a script of its own beside it.
const SIM: &str = "<!doctype html><html><body><canvas id=\"pond\"></canvas><script src=\"flow.js\"></script></body></html>\n";

struct Ponds {
    rig: Rig,
    guide: String,
    setup: String,
    about: String,
}

/// A project with the library that ships, a simulation among its files, a
/// page about it with a picture and the simulation run among its words, and
/// a wiki of two pages; and a site of a home screen, the page and the wiki.
async fn ponds() -> Ponds {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Ponds", "set_up": false })).await;
    let init = rig
        .send("/api/apply", json!({ "blueprint": "std/design-library", "project": "ponds", "wait": true }))
        .await;
    assert_eq!(init["finished"]["status"], "ok", "{init}");
    put(&rig, "sims/flow.html", SIM).await;
    put(&rig, "sims/flow.js", "document.getElementById('pond').dataset.flowing = 'yes';\n").await;
    let guide = id(&rig.send("/api/pages", json!({ "title": "Pond guide", "body": "Start here." })).await);
    let setup = id(&rig
        .send("/api/pages", json!({ "title": "Setting up", "body": "Dig, then fill.", "under": guide }))
        .await);
    let body = format!(
        "# How water moves\n\nIt flows from [the guide](topic:{guide}) downhill.[^1]\n\n![A pond](attachment:PICTURE)\n\n[Simulation: flow](/ponds/repo/sims/flow.html?h=420)\n\n- a list\n- of two\n\n[^1]: Seen at the pond."
    );
    let about = id(&rig
        .send("/api/pages", json!({ "title": "About ponds", "body": body, "project": "ponds" }))
        .await);
    let attached = rig
        .client
        .post(format!("{}/api/records/{about}/attachments?name=pond.png", rig.url))
        .bearer_auth(&rig.token)
        .header("content-type", "image/png")
        .body(b"\x89PNG a pond".to_vec())
        .send()
        .await
        .unwrap();
    let picture: Value = attached.json().await.unwrap();
    let picture = id(&picture);
    let body = body.replace("attachment:PICTURE", &format!("attachment:{picture}"));
    let saved = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{about}"),
            Some(&rig.token),
            Some(json!({ "fields": { "body": body } })),
        )
        .await;
    assert_eq!(saved.0, StatusCode::OK, "{}", saved.1);
    put(&rig, "design/screens/home.json", &json!({ "name": "home", "device": "desktop", "root": {
        "id": "page", "kind": "frame", "children": [{ "id": "title", "kind": "text", "props": { "tag": "h1", "text": "Ponds" } }]
    } }).to_string()).await;
    let site = json!({
        "title": "Ponds", "url": "https://ponds.example",
        "pages": [
            { "route": "/", "screen": "home" },
            { "route": "/about", "page": about, "template": "article-page", "description": "How a pond's water moves." },
            { "route": "/guide", "wiki": guide, "template": "article-page" }
        ],
        "nav": [{ "label": "Home", "to": "/" }, { "label": "About", "to": "/about" }, { "label": "Guide", "to": "/guide" }]
    });
    put(&rig, "design/site.json", &site.to_string()).await;
    Ponds { rig, guide, setup, about }
}

#[tokio::test]
async fn a_route_that_names_a_topic_or_a_wiki_is_refused_where_it_names_no_template_with_a_slot() {
    let Ponds { rig, about, .. } = ponds().await;
    let site = json!({ "pages": [{ "route": "/about", "page": about, "template": "button" }] });
    let body = json!({ "path": "design/site.json", "content": site.to_string() });
    let (status, said) =
        rig.call(Method::PUT, "/api/projects/ponds/file", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert_eq!(
        said["error"]["message"],
        "The page `/about` is drawn in `button`, which has no slot for the page's words: give the component a slot, or choose another.",
        "{said}"
    );
    // A title is no id: a page of a wiki is `@-topics-` and its number, a library's a project and library in small letters.
    let site = json!({ "pages": [{ "route": "/about", "page": "About ponds" }] });
    let body = json!({ "path": "design/site.json", "content": site.to_string() });
    let (status, said) =
        rig.call(Method::PUT, "/api/projects/ponds/file", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said["error"]["message"].as_str().unwrap().contains("which is no page's id"), "{said}");
}

#[tokio::test]
async fn a_route_written_before_pages_says_topic_is_read_as_a_page_once_and_its_file_says_page_from_then_on()
{
    let Ponds { rig, about, .. } = ponds().await;
    // As a site was written while pages were called topics, a key spaced and the page's other words as they were.
    let before = format!(
        "{{\n  \"title\": \"Ponds\",\n  \"pages\": [\n    {{ \"route\": \"/\", \"screen\": \"home\" }},\n    {{ \"route\": \"/about\", \"topic\" : \"{about}\", \"template\": \"article-page\", \"title\": \"The \\\"topic\\\": ponds\" }}\n  ]\n}}\n"
    );
    put(&rig, "design/site.json", &before).await;
    let published = rig.send("/api/projects/ponds/design/publish", json!({})).await;
    let files: Vec<&str> = published["files"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(files.contains(&"site/about/index.html"), "the page is drawn as it was: {files:?}");
    let now = read(&rig, "design/site.json").await;
    let expected = before.replace("\"topic\" :", "\"page\" :");
    assert_eq!(now, expected, "the key alone is renamed, the rest written as it was");
    let site: Value = serde_json::from_str(&now).unwrap();
    assert_eq!(site["pages"][1]["page"], json!(about), "{now}");
    assert_eq!(
        site["pages"][1]["title"],
        json!("The \"topic\": ponds"),
        "words that say it are words: {now}"
    );
    // Read so once, it is read as it is from then on.
    rig.send("/api/projects/ponds/design/publish", json!({})).await;
    assert_eq!(read(&rig, "design/site.json").await, expected);
}

#[tokio::test]
async fn a_topic_is_published_as_a_page_of_the_site_in_its_template_drawn_as_the_client_draws_it() {
    let Ponds { rig, guide, setup, about } = ponds().await;
    let published = rig.send("/api/projects/ponds/design/publish", json!({})).await;
    let files: Vec<&str> = published["files"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    for file in [
        "site/about/index.html",
        "site/guide/index.html",
        "site/guide/setting-up/index.html",
        "site/_frames/ponds/sims/flow.html",
        "site/_frames/ponds/sims/flow.js",
    ] {
        assert!(files.contains(&file), "{file} in {files:?}");
    }
    let picture = files
        .iter()
        .find(|file| file.starts_with("site/assets/_topics/"))
        .expect("the picture is written beside the page");
    assert!(picture.ends_with("/pond.png"), "{picture}");
    let page = read(&rig, "site/about/index.html").await;
    assert!(page.contains("<title>About ponds</title>"), "{page}");
    assert!(page.contains("<meta name=\"description\" content=\"How a pond's water moves.\">"), "{page}");
    assert!(page.contains("data-component=\"article-page\""), "drawn in the template that ships: {page}");
    assert!(
        page.contains("<strong class=\"n3\" data-of=\"page\" data-path=\"name\">Ponds</strong>"),
        "the template's name is the site's: {page}"
    );
    // The topic is drawn by the client's renderer: its blocks as the client marks them.
    assert!(page.contains(&format!("<article class=\"topic-article\" data-topic=\"{about}\">")), "{page}");
    assert!(page.contains("<h1 class=\"topic-title\">About ponds</h1>"), "{page}");
    assert!(
        page.contains(
            "<div class=\"prose-heading level-1\" role=\"heading\" aria-level=\"3\">How water moves</div>"
        ),
        "{page}"
    );
    assert!(page.contains("<div class=\"prose-list\" role=\"list\">"), "{page}");
    assert!(
        page.contains(&format!(
            "<a class=\"page-link\" href=\"../guide/\" data-topic=\"{guide}\">the guide</a>"
        )),
        "{page}"
    );
    assert!(page.contains("<li value=\"1\" id=\"source-1\" data-note=\"1\">"), "its References: {page}");
    let src = picture.trim_start_matches("site/");
    assert!(
        page.contains(&format!(
            "<img class=\"picture-drawn\" src=\"../{src}\" alt=\"A pond\" loading=\"lazy\">"
        )),
        "{page}"
    );
    // What plays keeps playing: the simulation runs in a frame of its own place, and the page holds no script.
    assert!(
        page.contains("<iframe class=\"live-frame\" title=\"sims/flow.html running\" sandbox=\"allow-scripts allow-forms allow-modals\" src=\"../_frames/ponds/sims/flow.html\" loading=\"lazy\" style=\"height: 420px\"></iframe>"),
        "{page}"
    );
    assert!(!page.contains("<script"), "{page}");
    assert!(!page.contains("allow-same-origin"), "{page}");
    // Given the one import map that names three by a path from where it is (card 910), and otherwise as written.
    let framed = read(&rig, "site/_frames/ponds/sims/flow.html").await;
    assert!(framed.contains("\"three\":\"../../../_app/three/three.module.js\""), "{framed}");
    assert_eq!(kernel::importmap::unmapped(&framed), SIM);
    // A wiki: each page at its address, the tree in the template's slot for it, the one shown marked.
    let setting_up = read(&rig, "site/guide/setting-up/index.html").await;
    assert!(setting_up.contains("<title>Setting up</title>"), "{setting_up}");
    assert!(setting_up.contains(&format!("data-topic=\"{setup}\"")), "{setting_up}");
    assert!(
        setting_up.contains("<a href=\"../../guide/setting-up/\" aria-current=\"page\">Setting up</a>"),
        "{setting_up}"
    );
    let guide_page = read(&rig, "site/guide/index.html").await;
    assert!(guide_page.contains("<a class=\"topic-pages-line\" href=\"../guide/setting-up/\"><span class=\"topic-pages-title\">Setting up</span></a>"), "{guide_page}");
    let css = read(&rig, "site/site.css").await;
    assert!(css.contains(".prose-heading { font-weight: 700;"), "{css}");
    let map = read(&rig, "site/sitemap.xml").await;
    assert!(map.contains("<loc>https://ponds.example/guide/setting-up</loc>"), "{map}");
    let notes: Vec<&str> = published["notes"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(notes.is_empty(), "{notes:?}");
}

/// What a page of a site served live under `way` says: its status, its kind, its policy and what it holds.
async fn live(rig: &Rig, way: &str, path: &str) -> (StatusCode, String, String, String) {
    let answer = rig.client.get(format!("{}{way}{path}", rig.url)).send().await.unwrap();
    let header = |name: &str| {
        answer.headers().get(name).map(|said| said.to_str().unwrap().to_string()).unwrap_or_default()
    };
    let (kind, policy) = (header("content-type"), header("content-security-policy"));
    (answer.status(), kind, policy, answer.text().await.unwrap())
}

#[tokio::test]
async fn the_live_preview_draws_a_topic_and_a_wiki_with_their_frames_and_pictures_in_places_of_their_own() {
    let Ponds { rig, about, .. } = ponds().await;
    let way = rig.send("/api/sites/way", json!({ "project": "ponds" })).await;
    let way = way["path"].as_str().unwrap().to_string();
    let (status, _, _, page) = live(&rig, &way, "about/").await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert!(page.contains(&format!("data-topic=\"{about}\"")), "{page}");
    let src = page
        .split("<img class=\"picture-drawn\" src=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("the picture");
    let (status, kind, _, bytes) = live(&rig, &way, &format!("about/{src}")).await;
    assert_eq!((status, kind.as_str(), bytes.as_str()), (StatusCode::OK, "image/png", "\u{fffd}PNG a pond"));
    let (status, kind, policy, sim) = live(&rig, &way, "_frames/ponds/sims/flow.html").await;
    let sim = kernel::importmap::unmapped(&sim);
    assert_eq!((status, kind.as_str(), sim.as_str()), (StatusCode::OK, "text/html; charset=utf-8", SIM));
    assert!(policy.starts_with("sandbox allow-scripts"), "a place of its own: {policy}");
    assert!(
        !policy.contains("frame-ancestors"),
        "framed by a site's page, itself in a place of its own: {policy}"
    );
    let (status, _, _, page) = live(&rig, &way, "guide/setting-up/").await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert!(page.contains("<title>Setting up</title>"), "{page}");
    let (status, _, _, _) = live(&rig, &way, "guide/nothing/").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn whoever_may_not_read_the_topics_is_drawn_none_of_them_and_publishing_says_why() {
    let Ponds { rig, about, .. } = ponds().await;
    let made =
        rig.send("/api/credentials", json!({ "name": "designs only", "scopes": ["projects:read"] })).await;
    let narrow = made["token"].as_str().unwrap().to_string();
    let (status, way) =
        rig.call(Method::POST, "/api/sites/way", Some(&narrow), Some(json!({ "project": "ponds" }))).await;
    assert_eq!(status, StatusCode::OK, "{way}");
    let (status, _, _, page) = live(&rig, way["path"].as_str().unwrap(), "about/").await;
    assert_eq!(status, StatusCode::OK, "the page of the site is there: {page}");
    assert!(page.contains("There is nothing here."), "{page}");
    assert!(!page.contains("How water moves"), "{page}");
    let (status, _, _, _) = live(&rig, way["path"].as_str().unwrap(), "_frames/ponds/sims/flow.html").await;
    assert_eq!(status, StatusCode::OK, "the project's own pages are theirs to read");
    // Published by somebody who may write the project and not read the topics.
    let made = rig
        .send(
            "/api/credentials",
            json!({ "name": "files only", "scopes": ["projects:read", "projects:write"] }),
        )
        .await;
    let files = made["token"].as_str().unwrap().to_string();
    let (status, published) =
        rig.call(Method::POST, "/api/projects/ponds/design/publish", Some(&files), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{published}");
    let notes: Vec<&str> = published["notes"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(
        notes.contains(&format!("The page `/about` draws the topic `{about}`, which is not there, or not yours to read: it says so.").as_str()),
        "{notes:?}"
    );
}

#[tokio::test]
async fn a_route_names_a_librarys_document_or_the_library_and_what_of_it_is_marked_public_is_published_as_any_pages_are()
 {
    let Ponds { rig, .. } = ponds().await;
    let applied =
        rig.send("/api/apply", json!({ "blueprint": "std/docs", "project": "ponds", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    put(
        &rig,
        "docs/liners.md",
        "---\npublic: true\n---\n\n# Liners\n\nA liner keeps the water in.\n\n![A blue liner](liners/blue.png)\n",
    )
    .await;
    put(&rig, "docs/liners/blue.png", "not really a picture").await;
    put(&rig, "docs/guides/digging.md", "<!-- public -->\n# Digging\n\nDig deeper at the middle.\n").await;
    // Not marked public, as every other way a library is published reads it (card 1404): neither named nor in the wiki.
    put(&rig, "docs/guides/costs.md", "# Costs\n\nUNMARKED-COSTS-7.\n").await;
    put(&rig, "docs/plans.md", "---\npublic: false\n---\n\n# Plans\n\nUNMARKED-PLANS-8.\n").await;
    // A document is a page (card 735): a route names it by its id, and a library as the wiki it is.
    let site = json!({
        "title": "Ponds",
        "pages": [
            { "route": "/liners", "page": "ponds-docs:liners", "template": "article-page" },
            { "route": "/docs", "wiki": "ponds-docs", "template": "article-page" },
            { "route": "/plans", "page": "ponds-docs:plans", "template": "article-page" }
        ]
    });
    put(&rig, "design/site.json", &site.to_string()).await;
    let published = rig.send("/api/projects/ponds/design/publish", json!({})).await;
    let files: Vec<&str> = published["files"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(!files.iter().any(|file| file.contains("costs")), "{files:?}");
    for file in files.iter().filter(|file| file.ends_with(".html")) {
        let page = read(&rig, file).await;
        assert!(!page.contains("UNMARKED-"), "{file}: {page}");
    }
    let left_out: Vec<&str> =
        published["left_out"].as_array().unwrap().iter().filter_map(|one| one["which"].as_str()).collect();
    for which in ["ponds-docs:plans", "ponds-docs:guides:costs"] {
        assert!(left_out.contains(&which), "{which} in {left_out:?}");
    }
    for file in [
        "site/liners/index.html",
        "site/docs/index.html",
        "site/docs/guides/index.html",
        "site/docs/guides/digging/index.html",
        // The picture kept beside the document's file, put out with it.
        "site/_frames/ponds/docs/liners/blue.png",
    ] {
        assert!(files.contains(&file), "{file} in {files:?}");
    }
    let page = read(&rig, "site/liners/index.html").await;
    assert!(page.contains("<h1 class=\"topic-title\">Liners</h1>"), "{page}");
    assert!(page.contains("A liner keeps the water in."), "{page}");
    assert!(
        page.contains("src=\"../_frames/ponds/docs/liners/blue.png\" alt=\"A blue liner\""),
        "its picture: {page}"
    );
    let digging = read(&rig, "site/docs/guides/digging/index.html").await;
    assert!(digging.contains("Dig deeper at the middle."), "{digging}");
}
