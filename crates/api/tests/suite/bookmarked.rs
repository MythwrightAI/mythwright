//! A page's bookmarks (card 967): a paragraph that is only a link outside, drawn as a card of what the page it links
//! to says of itself, which the factory fetched once as the bookmark was first written, with the same setting as
//! links' icons on; never as a page is viewed. The sites here answer on the machine's own loopback, as the `offline`
//! gate lets nothing else be asked.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use reqwest::{Method, StatusCode};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use crate::Rig;

/// A small PNG, as an article's picture.
const PICTURE: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 1];

/// What a site was asked, by path, and how many times.
pub(crate) type Asked = Arc<Mutex<HashMap<String, usize>>>;

/// An article's page, saying what it is as Open Graph has it, and then more than is ever read of it.
fn article() -> Vec<u8> {
    let head = r#"<!doctype html><html><head>
<title>Plain title | Example</title>
<meta property="og:title" content="Queues &amp; their tails">
<meta property="og:description" content="Why the slowest one sets the pace.">
<meta property="og:site_name" content="Example Journal">
<meta property="og:image" content="/picture.png">
<meta property="article:published_time" content="2026-12-05T08:00:00+01:00">
</head><body>"#;
    let mut page = head.as_bytes().to_vec();
    page.extend(std::iter::repeat_n(b'x', 1024 * 1024));
    page.extend_from_slice(b"</body></html>");
    page
}

/// A site on the loopback: `/article` an article that may not be framed, `/framed` the same that may, `/picture.png`
/// its picture, `/bare` a page that says nothing of
/// itself, anything else not found; and what it was asked.
pub(crate) async fn site() -> (String, Asked) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let asked: Asked = Arc::default();
    let counted = asked.clone();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let counted = counted.clone();
            tokio::spawn(async move {
                let mut read = [0u8; 4096];
                let got = stream.read(&mut read).await.unwrap_or(0);
                let request = String::from_utf8_lossy(&read[..got]).to_string();
                let path = request.split_whitespace().nth(1).unwrap_or("/").to_string();
                *counted.lock().unwrap().entry(path.clone()).or_default() += 1;
                let (status, kind, body) = match path.as_str() {
                    "/article" => ("200 OK", "text/html; charset=utf-8", article()),
                    "/framed" => ("200 OK", "text/html", article()),
                    "/picture.png" => ("200 OK", "image/png", PICTURE.to_vec()),
                    "/bare" => ("200 OK", "text/html", b"<html><body>Nothing</body></html>".to_vec()),
                    _ => ("404 Not Found", "text/plain", b"no".to_vec()),
                };
                // The article refuses to be framed elsewhere, as most news sites do.
                let framing = if path == "/article" { "x-frame-options: DENY\r\n" } else { "" };
                let head = format!(
                    "HTTP/1.1 {status}\r\ncontent-type: {kind}\r\n{framing}content-length: {}\r\nconnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(head.as_bytes()).await;
                let _ = stream.write_all(&body).await;
            });
        }
    });
    (address, asked)
}

pub(crate) fn count(asked: &Asked, path: &str) -> usize {
    asked.lock().unwrap().get(path).copied().unwrap_or(0)
}

/// Everything a site was asked for its bookmarks: all but its icon, which links' icons ask for on their own.
fn bookmarked(asked: &Asked) -> usize {
    asked.lock().unwrap().iter().filter(|(path, _)| *path != "/favicon.ico").map(|(_, times)| times).sum()
}

pub(crate) async fn page(rig: &Rig, title: &str, body: &str) -> String {
    let made = rig.send("/api/pages", json!({ "title": title, "body": body })).await;
    made["id"].as_str().expect("the page was made").to_string()
}

pub(crate) async fn turn(rig: &Rig, on: bool) {
    let (status, body) =
        rig.call(Method::PUT, "/api/icons/fetching", Some(&rig.token), Some(json!({ "on": on }))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

pub(crate) fn asked_of(url: &str) -> String {
    format!("/api/bookmarks?url={}", urlencoding(url))
}

fn urlencoding(url: &str) -> String {
    url.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

#[tokio::test]
async fn a_bookmark_is_fetched_once_as_it_is_written_and_read_from_the_factory_with_its_picture() {
    let rig = Rig::new().await;
    let (site, asked) = site().await;
    let url = format!("http://{site}/article");
    let bare = format!("http://{site}/bare");

    // Off, as a new factory is: nothing is handed out.
    assert_eq!(rig.read(&asked_of(&url)).await["kept"], false);
    turn(&rig, true).await;

    // A daily note as LifeOS writes one: each pick a line that is only a link, with the reader's summary as its
    // title. A link inside a sentence is no bookmark, and its page is not asked.
    let note = format!(
        "## Reading\n\n### Systems\n\n[Queues]({url} \"The reader's own line\")\n\n[Bare]({bare})\n\n\
         A sentence with [a link]({url}?inline) in it.\n"
    );
    let viewed = page(&rig, "Daily note", &note).await;
    rig.event("bookmark.picture.kept", |event| event.data["url"] == url).await;
    rig.event("bookmark.missing", |event| event.data["url"] == bare).await;
    assert_eq!(count(&asked, "/article"), 1);
    assert_eq!(count(&asked, "/picture.png"), 1);
    assert_eq!(count(&asked, "/article?inline"), 0, "a link inside a sentence was fetched as a bookmark");
    let written_off = bookmarked(&asked);

    // What it said of itself, read from the factory: Open Graph's words over the page's title, entities read.
    let read = rig.read(&asked_of(&url)).await;
    assert_eq!(read["title"], "Queues & their tails");
    assert_eq!(read["summary"], "Why the slowest one sets the pace.");
    assert_eq!(read["site"], "Example Journal");
    assert_eq!(read["picture"], true);
    let picture = crate::client()
        .get(format!("{}/api/bookmarks/picture?url={}", rig.url, urlencoding(&url)))
        .bearer_auth(&rig.token)
        .send()
        .await
        .unwrap();
    assert_eq!(picture.status(), StatusCode::OK);
    assert_eq!(picture.headers()["content-type"], "image/png");
    assert_eq!(&picture.bytes().await.unwrap()[..], PICTURE);
    // A page that said nothing of itself has nothing kept: its bookmark stays a plain card.
    assert_eq!(read["kept"], true);
    assert_eq!(rig.read(&asked_of(&bare)).await["kept"], false);

    // Viewed, and written again in another page: nothing more is asked of the site.
    rig.read(&format!("/api/pages/{viewed}")).await;
    page(&rig, "Another note", &format!("[Again]({url})")).await;
    let (later, later_asked) = self::site().await;
    let last = format!("http://{later}/bare");
    page(&rig, "A later note", &format!("[Later]({last})")).await;
    rig.event("bookmark.missing", |event| event.data["url"] == last).await;
    assert_eq!(count(&later_asked, "/bare"), 1);
    assert_eq!(bookmarked(&asked), written_off, "a bookmark's site was asked again");

    // Turned off: nothing is handed out.
    turn(&rig, false).await;
    let off = rig.read(&asked_of(&url)).await;
    assert_eq!((&off["url"], &off["kept"]), (&json!(url), &json!(false)), "{off}");
    assert!(
        off["why"].as_str().unwrap().contains("fetches no pages"),
        "a plain card says nothing of why: {off}"
    );
    let (status, _) = rig
        .call(
            Method::GET,
            &format!("/api/bookmarks/picture?url={}", urlencoding(&url)),
            Some(&rig.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// A blueprint that writes a daily note into the project's library, as LifeOS's does: through the runner's file action.
const DAILY: &str = r#"
var meta = { name: "daily", takes: [{ name: "note", kind: "text" }], does: ["fs.write"], ends: ["written"] };
function next(view) {
  if ((view.done || []).length) return { end: "written" };
  return { do: [{ key: "note", do: "fs.write", with: { path: "docs/days/sunday.md", content: view.about.note } }] };
}
"#;

#[tokio::test]
async fn a_bookmark_in_a_document_a_blueprint_writes_is_fetched_once_as_it_is_written_with_its_sites_icon() {
    let rig = Rig::new().await;
    let (site, asked) = site().await;
    let url = format!("http://{site}/article");
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let docs = json!({ "blueprint": "std/docs", "project": "shop", "wait": true });
    assert_eq!(rig.send("/api/apply", docs).await["finished"]["status"], "ok");
    let loaded = rig.send("/api/blueprints", json!({ "source": DAILY, "file": "daily.js" })).await;
    let named = format!("daily@{}", loaded["version"].as_str().unwrap());

    // Written with the setting off, as a new factory has it: its site is asked nothing, then or later.
    let (quiet, quiet_asked) = self::site().await;
    let unasked = format!("# Saturday\n\n[Quiet](http://{quiet}/article)\n");
    let applied =
        json!({ "blueprint": named, "project": "shop", "params": { "note": unasked }, "wait": true });
    assert_eq!(rig.send("/api/apply", applied).await["finished"]["status"], "ok");
    turn(&rig, true).await;

    // The note, written by a blueprint and by nobody's edit: its bookmark and its site's icon are fetched, once each.
    let note = format!("# Sunday\n\n## Reading\n\n[Queues]({url} \"The reader's own line\")\n");
    let applied = json!({ "blueprint": named, "project": "shop", "params": { "note": note }, "wait": true });
    assert_eq!(rig.send("/api/apply", applied).await["finished"]["status"], "ok");
    // Once a page written after it is heard, the note was too.
    let (later, _) = self::site().await;
    let last = format!("http://{later}/bare");
    page(&rig, "A later note", &format!("[Later]({last})")).await;
    rig.event("bookmark.missing", |event| event.data["url"] == last).await;
    assert_eq!(count(&asked, "/article"), 1, "a bookmark a blueprint wrote was not fetched");
    assert!(quiet_asked.lock().unwrap().is_empty(), "a note written with the setting off asked its site");
    rig.event("bookmark.picture.kept", |event| event.data["url"] == url).await;
    rig.event("site.icon.**", |event| event.data["site"] == site).await;
    let read = rig.read(&asked_of(&url)).await;
    assert_eq!((&read["title"], &read["published"]), (&json!("Queues & their tails"), &json!("2026-12-05")));
    assert_eq!(read["framed"], false, "a page that refuses frames was said to let itself be framed");

    // Written again the same: nothing more is asked of the site.
    let again = json!({ "blueprint": named, "project": "shop", "params": { "note": format!("{note}\nMore.\n") }, "wait": true });
    assert_eq!(rig.send("/api/apply", again).await["finished"]["status"], "ok");
    let (latest, _) = self::site().await;
    let latest = format!("http://{latest}/bare");
    page(&rig, "The latest note", &format!("[Latest]({latest})")).await;
    rig.event("bookmark.missing", |event| event.data["url"] == latest).await;
    assert_eq!(count(&asked, "/article"), 1, "a bookmark's site was asked again");
    assert_eq!(count(&asked, "/favicon.ico"), 1, "a site's icon was asked again");
}

#[tokio::test]
async fn a_link_of_a_librarys_document_is_read_beside_it_and_framed_only_where_its_page_lets_itself_be() {
    let rig = Rig::new().await;
    let (site, asked) = site().await;
    let (refuses, framed) = (format!("http://{site}/article"), format!("http://{site}/framed"));
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let docs = json!({ "blueprint": "std/docs", "project": "shop", "wait": true });
    assert_eq!(rig.send("/api/apply", docs).await["finished"]["status"], "ok");
    turn(&rig, true).await;
    // Written by a person through the factory: a bookmark of a page that lets itself be framed, and a link in words.
    let body = format!("# Monday\n\n[Framed]({framed})\n\nA sentence with [the article]({refuses}) in it.\n");
    let written = json!({ "path": "docs/days/monday.md", "content": body });
    let (status, said) =
        rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(written)).await;
    assert_eq!(status, StatusCode::OK, "{said}");

    // The link in its words, read beside the document: nothing of it is asked as a page of a wiki is.
    let asking = json!({ "url": refuses, "page": "shop-docs:days:monday" });
    let (status, read) = rig.post("/api/articles", asking).await;
    assert_eq!(status, StatusCode::OK, "a link of a library's document was not read beside it: {read}");
    assert_eq!((&read["framed"], &read["published"]), (&json!(false), &json!("2026-12-05")), "{read}");
    assert_eq!(count(&asked, "/article"), 1);
    rig.event("bookmark.kept", |event| event.data["url"] == framed).await;
    assert_eq!(rig.read(&asked_of(&framed)).await["framed"], true);
    // Only an address the document says.
    let (status, _) = rig
        .post(
            "/api/articles",
            json!({ "url": format!("http://{site}/bare"), "page": "shop-docs:days:monday" }),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Framed by the factory's own page where the page lets itself be, and nowhere else; nothing fetched for it.
    let before = bookmarked(&asked);
    let framing = |url: &str| format!("{}/api/bookmarks/framed?url={}", rig.url, urlencoding(url));
    let page = crate::client().get(framing(&framed)).bearer_auth(&rig.token).send().await.unwrap();
    assert_eq!(page.status(), StatusCode::OK);
    assert_eq!(page.headers()["content-security-policy"], kernel::sites::FRAMING_POLICY);
    assert!(page.text().await.unwrap().contains(&format!("<iframe src=\"{framed}\"")));
    let refused = crate::client().get(framing(&refuses)).bearer_auth(&rig.token).send().await.unwrap();
    assert_eq!(refused.status(), StatusCode::NOT_FOUND);
    assert_eq!(bookmarked(&asked), before, "the site was asked as its page was framed");
    turn(&rig, false).await;
    let off = crate::client().get(framing(&framed)).bearer_auth(&rig.token).send().await.unwrap();
    assert_eq!(off.status(), StatusCode::NOT_FOUND);
}
