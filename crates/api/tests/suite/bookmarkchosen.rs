//! An address pasted into a page and chosen as a bookmark, a mention or an embed (card 1217): the factory fetches its
//! page, its picture and its site's icon once, as it chose to, by whoever may write the page, through the same fetch
//! and behind the same setting as a bookmark written; and a mention or an embed written is fetched as a bookmark is.
//! The sites answer on the machine's own loopback, as the `offline` gate lets nothing else be asked.

use reqwest::{Method, StatusCode};
use serde_json::json;

use crate::Rig;
use crate::bookmarked::{asked_of, count, page, site, turn};

#[tokio::test]
async fn a_bookmark_chosen_is_fetched_once_for_whoever_may_write_the_page_and_answered_whole() {
    let rig = Rig::new().await;
    let (site, asked) = site().await;
    let (url, bare, framed) =
        (format!("http://{site}/article"), format!("http://{site}/bare"), format!("http://{site}/framed"));
    let note = page(&rig, "Daily note", "Notes.").await;
    let choose = |url: &str| json!({ "url": url, "page": note });

    // Off, as a new factory is: nothing is fetched, and the asker is told why; a card says why too.
    let (status, said) = rig.post("/api/bookmarks", choose(&url)).await;
    assert_eq!(status, StatusCode::CONFLICT, "{said}");
    assert!(said.to_string().contains("Settings"), "{said}");
    assert!(rig.read(&asked_of(&url)).await["why"].as_str().unwrap().contains("fetches no pages"));
    assert!(asked.lock().unwrap().is_empty(), "a site was asked with fetching off");
    turn(&rig, true).await;

    // Chosen: its page, its picture and its site's icon, once each, and what it said answered whole at once.
    let (status, card) = rig.post("/api/bookmarks", choose(&url)).await;
    assert_eq!(status, StatusCode::OK, "{card}");
    assert_eq!((&card["kept"], &card["title"]), (&json!(true), &json!("Queues & their tails")), "{card}");
    assert_eq!(
        (&card["picture"], &card["framed"], &card["published"]),
        (&json!(true), &json!(false), &json!("2026-12-05"))
    );
    assert_eq!(
        (count(&asked, "/article"), count(&asked, "/picture.png"), count(&asked, "/favicon.ico")),
        (1, 1, 1)
    );
    rig.event("bookmark.kept", |event| event.data["url"] == url).await;

    // Chosen again, and written into the page: nothing more is asked of the site.
    let (_, again) = rig.post("/api/bookmarks", choose(&url)).await;
    assert_eq!(again, card);
    page(&rig, "Another note", &format!("[Queues]({url})")).await;
    let (_, framing) = rig.post("/api/bookmarks", choose(&framed)).await;
    assert_eq!(framing["framed"], true, "{framing}");
    assert_eq!(count(&asked, "/article"), 1, "a bookmark's page was asked again");

    // A page that says nothing of itself: a plain card, and why.
    let (status, plain) = rig.post("/api/bookmarks", choose(&bare)).await;
    assert_eq!((status, &plain["kept"]), (StatusCode::OK, &json!(false)), "{plain}");
    assert!(plain["why"].as_str().unwrap().contains("asked this page once"), "{plain}");
    assert_eq!(rig.read(&asked_of(&bare)).await["why"], plain["why"]);

    // Only whoever may write the page, only an address of the web, only a page there is.
    let reader = rig.send("/api/credentials", json!({ "name": "reader", "scopes": ["records:read"] })).await;
    let reader = reader["token"].as_str().unwrap().to_string();
    let other = format!("http://{site}/other");
    let (status, said) = rig.call(Method::POST, "/api/bookmarks", Some(&reader), Some(choose(&other))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{said}");
    let (status, _) = rig.post("/api/bookmarks", choose("file:///etc/passwd")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = rig.post("/api/bookmarks", json!({ "url": other, "page": "no-such-page" })).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(count(&asked, "/other"), 0, "a site was asked for somebody who may not write the page");
}

#[tokio::test]
async fn a_mention_and_an_embed_written_into_a_page_are_fetched_once_as_a_bookmark_is() {
    let rig = Rig::new().await;
    let (site, asked) = site().await;
    let (mentioned, embedded) = (format!("http://{site}/article"), format!("http://{site}/framed"));
    turn(&rig, true).await;
    let body = format!(
        "Read @[Queues]({mentioned}) today.\n\n```embed\n{embedded}\n```\n\nAgain @[the same]({mentioned}).\n"
    );
    page(&rig, "Daily note", &body).await;
    rig.event("bookmark.picture.kept", |event| event.data["url"] == mentioned).await;
    rig.event("bookmark.kept", |event| event.data["url"] == embedded).await;
    assert_eq!((count(&asked, "/article"), count(&asked, "/framed")), (1, 1));
    assert_eq!(rig.read(&asked_of(&embedded)).await["framed"], true);
}
