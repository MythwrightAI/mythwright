//! A link to somewhere outside read in the drawer (card 966): the article of the page it leads to, fetched once by the
//! factory as somebody first reads it there, from a link of a page they may read, and kept; never with the setting
//! off. The sites here answer on the machine's own loopback, as the `offline` gate lets nothing else be asked.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use crate::Rig;

/// The row a link is, beside the page (card 1048).
mod rowed;

pub(crate) type Asked = Arc<Mutex<HashMap<String, usize>>>;

const ARTICLE: &str = r#"<!doctype html><html><head><title>Queues | Example</title>
<meta property="og:title" content="Queues and their tails"><meta property="og:site_name" content="Example Journal"></head>
<body><nav><a href="/">Home</a></nav><article><h1>Queues and their tails</h1>
<p>The slowest server sets the pace of a queue, and the tail is where it shows, as <a href="/notes">the notes</a> say.</p>
<p>A second paragraph, which says the rest of it, long enough to be read as part of the article, which it is.</p>
<p>A third, so that there is enough of it to be called an article at all, with a comma or two, and a full stop.</p>
<p>And a fourth paragraph to close it, with enough words in it to count, so that nothing is left in doubt.</p>
</article><footer>The footer of the site</footer></body></html>"#;

const KEPT: &str = r#"<html><head><script type="application/ld+json">{"isAccessibleForFree": false}</script></head>
<body><article><p>The first lines, which anybody may read before the wall comes down over the rest.</p></article></body></html>"#;

/// A site: `/queues` an article, `/kept` one for subscribers, `/broken` an error, and what it was asked.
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
                let (status, body) = match path.as_str() {
                    "/queues" => ("200 OK", ARTICLE),
                    "/kept" => ("200 OK", KEPT),
                    _ => ("500 Internal Server Error", "broken"),
                };
                let head = format!(
                    "HTTP/1.1 {status}\r\ncontent-type: text/html\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(head.as_bytes()).await;
                let _ = stream.write_all(body.as_bytes()).await;
            });
        }
    });
    (format!("http://{address}"), asked)
}

async fn read(rig: &Rig, url: &str, page: &str) -> (StatusCode, Value) {
    rig.call(Method::POST, "/api/articles", Some(&rig.token), Some(json!({ "url": url, "page": page }))).await
}

#[tokio::test]
async fn a_links_article_is_fetched_once_as_it_is_first_read_in_the_drawer_and_kept() {
    let rig = Rig::new().await;
    let (site, asked) = site().await;
    let (queues, kept, broken) = (format!("{site}/queues"), format!("{site}/kept"), format!("{site}/broken"));
    let body = format!("Reading: [queues]({queues}), [kept]({kept}) and [broken]({broken}).");
    let made = rig.send("/api/pages", json!({ "title": "Reading", "body": body })).await;
    let page = made["id"].as_str().unwrap().to_string();

    // Off, as a new factory is: nothing is fetched, and the drawer is told why.
    let (status, said) = read(&rig, &queues, &page).await;
    assert_eq!(status, StatusCode::CONFLICT, "{said}");
    rig.call(Method::PUT, "/api/icons/fetching", Some(&rig.token), Some(json!({ "on": true }))).await;

    let (status, article) = read(&rig, &queues, &page).await;
    assert_eq!(status, StatusCode::OK, "{article}");
    assert_eq!(article["said"], "read");
    assert_eq!(article["title"], "Queues and their tails");
    assert_eq!(article["site"], "Example Journal");
    let blocks = article["blocks"].as_array().unwrap();
    assert_eq!(
        blocks[0],
        json!({ "is": "heading", "level": 2, "spans": [{ "text": "Queues and their tails" }] })
    );
    assert_eq!(blocks[1]["spans"][1], json!({ "text": "the notes", "href": format!("{site}/notes") }));
    assert!(
        !article.to_string().contains("footer of the site"),
        "the page round the article was read: {article}"
    );

    // Read again: what was kept, and the site asked nothing more.
    let (_, again) = read(&rig, &queues, &page).await;
    assert_eq!(again, article);
    assert_eq!(asked.lock().unwrap().get("/queues"), Some(&1));

    // A page kept for subscribers says so; one that does not answer is said to be out of reach, and not asked again.
    assert_eq!(read(&rig, &kept, &page).await.1["said"], "kept");
    assert_eq!(read(&rig, &broken, &page).await.1["said"], "unreachable");
    assert_eq!(read(&rig, &broken, &page).await.1["said"], "unreachable");
    assert_eq!(asked.lock().unwrap().get("/broken"), Some(&1));
}

#[tokio::test]
async fn only_an_address_a_page_links_to_is_fetched_and_only_for_whoever_may_read_the_page() {
    let rig = Rig::new().await;
    let (site, asked) = site().await;
    rig.call(Method::PUT, "/api/icons/fetching", Some(&rig.token), Some(json!({ "on": true }))).await;
    let made = rig.send("/api/pages", json!({ "title": "Plain", "body": "No links here." })).await;
    let page = made["id"].as_str().unwrap().to_string();
    let (status, said) = read(&rig, &format!("{site}/queues"), &page).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said.to_string().contains("has no link to"), "{said}");
    let (status, _) = read(&rig, &format!("{site}/queues"), "no-such-page").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = read(&rig, "file:///etc/passwd", &page).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(asked.lock().unwrap().is_empty(), "a site was asked for an address no page links to");
}
