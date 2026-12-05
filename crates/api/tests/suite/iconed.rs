//! A site's small icon before each link to it on a page (card 963): fetched by the factory, once a site, as a link to
//! it is first written into a page, and only with the factory's setting on; never as a page is viewed. The sites here
//! answer on the machine's own loopback, as the `offline` gate lets nothing else be asked.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use reqwest::{Method, StatusCode};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use crate::Rig;

/// A small PNG, as a site's icon.
const ICON: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0];

/// A site on the loopback that answers every request with its icon, and counts what it was asked: its address, as a
/// link names it, and the count.
async fn site() -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let asked = Arc::new(AtomicUsize::new(0));
    let counted = asked.clone();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            counted.fetch_add(1, Ordering::SeqCst);
            tokio::spawn(async move {
                let mut read = [0u8; 2048];
                let _ = stream.read(&mut read).await;
                let head = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: image/png\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                    ICON.len()
                );
                let _ = stream.write_all(head.as_bytes()).await;
                let _ = stream.write_all(ICON).await;
            });
        }
    });
    (address, asked)
}

/// A page linking to `site`, as a person writes one.
async fn page_linking(rig: &Rig, title: &str, site: &str) -> String {
    let body = format!("Reading: [the article](http://{site}/article) and <http://{site}/other>.");
    let made = rig.send("/api/pages", json!({ "title": title, "body": body })).await;
    made["id"].as_str().expect("the page was made").to_string()
}

/// Whether the factory has said what it got of `site`: an icon kept, or none had.
async fn told_of(rig: &Rig, site: &str) {
    rig.event("site.icon.**", |event| event.data["site"] == site).await;
}

#[tokio::test]
async fn a_sites_icon_is_fetched_once_as_a_link_is_written_and_never_with_the_setting_off_or_as_a_page_is_viewed()
 {
    let rig = Rig::new().await;
    let (quiet, quiet_asked) = site().await;
    let (first, first_asked) = site().await;
    let (later, later_asked) = site().await;

    // Off, as a new factory is: a page linking to a site asks it nothing.
    assert_eq!(rig.read("/api/icons").await["fetching"], false);
    page_linking(&rig, "Linked while it is off", &quiet).await;

    // Turned on by whoever manages the factory: a page linking to a site, twice in it, asks it once.
    let (status, body) =
        rig.call(Method::PUT, "/api/icons/fetching", Some(&rig.token), Some(json!({ "on": true }))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let viewed = page_linking(&rig, "Reading list", &first).await;
    told_of(&rig, &first).await;
    rig.event("site.icon.kept", |event| event.data["site"] == first).await;
    // What was written while it was off was heard first, and asked nothing.
    assert_eq!(quiet_asked.load(Ordering::SeqCst), 0, "a link written with the setting off asked its site");
    assert_eq!(first_asked.load(Ordering::SeqCst), 1);

    // Another page linking to the same site, and the first page viewed and read again: nothing more is asked of it.
    page_linking(&rig, "Another list", &first).await;
    rig.read(&format!("/api/pages/{viewed}")).await;
    rig.read(&format!("/api/pages/{viewed}")).await;
    // Once a later site was asked, everything said before it was heard.
    page_linking(&rig, "A later list", &later).await;
    told_of(&rig, &later).await;
    assert_eq!(first_asked.load(Ordering::SeqCst), 1, "a site was asked again");
    assert_eq!(later_asked.load(Ordering::SeqCst), 1);

    // The icon is handed to a page from the factory, as it was kept.
    let icon = crate::client()
        .get(format!("{}/api/icons/{first}", rig.url))
        .bearer_auth(&rig.token)
        .send()
        .await
        .unwrap();
    assert_eq!(icon.status(), StatusCode::OK);
    assert_eq!(icon.headers()["content-type"], "image/png");
    assert_eq!(&icon.bytes().await.unwrap()[..], ICON);

    // Turned off: nothing is handed out, and a page linking to a new site asks it nothing.
    let (status, _) =
        rig.call(Method::PUT, "/api/icons/fetching", Some(&rig.token), Some(json!({ "on": false }))).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = rig.call(Method::GET, &format!("/api/icons/{first}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (unasked, unasked_count) = site().await;
    page_linking(&rig, "Linked after it was turned off", &unasked).await;
    rig.call(Method::PUT, "/api/icons/fetching", Some(&rig.token), Some(json!({ "on": true }))).await;
    let (last, _) = site().await;
    page_linking(&rig, "The last list", &last).await;
    told_of(&rig, &last).await;
    assert_eq!(unasked_count.load(Ordering::SeqCst), 0, "a link written with the setting off asked its site");
}

/// Turning it on is for whoever manages the factory.
#[tokio::test]
async fn only_whoever_manages_the_factory_turns_fetching_icons_on() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let member = crate::kept::person(&rig, "Bea").await;
    let (status, _) =
        rig.call(Method::PUT, "/api/icons/fetching", Some(&member.token), Some(json!({ "on": true }))).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(rig.read("/api/icons").await["fetching"], false);
}
