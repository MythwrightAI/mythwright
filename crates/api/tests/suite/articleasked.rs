//! Words of an article read beside a page commented on (card 1272): kept on the page whose link opened it, on the
//! part of it that names the article (`article:` and its key, which `POST /api/articles` says), listed with the
//! page's comments to whoever may read the page; an agent named there is asked as on any of the page's words, given
//! the article as the factory keeps it, the words quoted and the thread, and none of the page's own words, answers
//! in the thread, and the ask is a row of Agent requests from the article, saying its address; one that may not read
//! the page is not asked and the page says why. What is kept of the article is read again by the page and the article
//! (card 1289). The article's site answers on the machine's own loopback (`articled::site`).

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::agentrequests::row_at;
use crate::articled::site;

/// What only the page says, which nobody asked on the article's words is given.
const PAGE_ONLY: &str = "Only the page says the shelf is oak.";

/// A page that links to the stand-in site's article, the factory fetching links' pages: the page, the article's
/// address, and the part its words are.
async fn reading(rig: &Rig) -> (String, String, String) {
    let (site, _) = site().await;
    let queues = format!("{site}/queues");
    let body = format!("{PAGE_ONLY} See [queues]({queues}).");
    let made = rig.send("/api/pages", json!({ "title": "Reading", "body": body, "discussion": true })).await;
    let page = made["id"].as_str().unwrap().to_string();
    rig.call(Method::PUT, "/api/icons/fetching", Some(&rig.token), Some(json!({ "on": true }))).await;
    let article = rig.send("/api/articles", json!({ "url": queues, "page": page })).await;
    assert_eq!(article["said"], "read", "{article}");
    let part = article["part"].as_str().expect("the part its words are").to_string();
    assert_eq!(part, kernel::onarticle::part_of(&queues));
    (page, queues, part)
}

/// The anchor of the words quoted of the article.
fn on(part: &str) -> Value {
    json!({ "quote": "the tail is where it shows", "before": "pace of a queue, and ", "after": ", as", "part": part })
}

/// The page's replies, once there are `count`.
async fn replies(rig: &Rig, page: &str, count: usize) -> Vec<Value> {
    loop {
        let mark = rig.mark();
        let read = rig.read(&format!("/api/pages/{page}")).await;
        let replies = read["replies"].as_array().cloned().unwrap_or_default();
        if replies.len() >= count {
            return replies;
        }
        rig.event("collection.history", |event| event.seq > mark).await;
    }
}

#[tokio::test]
async fn an_agent_named_on_an_articles_words_is_given_the_article_and_answers_in_their_thread() {
    let rig = Rig::with("api-articleasked", |config, _| {
        // Says back what it was handed: what it was given is what it answers.
        config.adapters.push(("echo".into(), crate::standin::argv(&["cat"])));
    })
    .await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/agents", json!({ "name": "scout", "adapter": "echo", "template": "helper" })).await;
    let (page, queues, part) = reading(&rig).await;
    let words = "@scout can you confirm this?";
    rig.send(&format!("/api/records/{page}/comments"), json!({ "body": words, "anchor": on(&part) })).await;
    rig.event("agent.turn.finished", |event| event.data["slot"] == "scout").await;
    let replies = replies(&rig, &page, 2).await;
    let asking = replies.iter().find(|reply| reply["body"] == words).expect("the comment, among the page's");
    assert_eq!(asking["on"]["part"], json!(part), "kept on the article's words: {asking}");
    let asked = asking["seq"].clone();
    let answer = replies.iter().find(|reply| reply["by"] == json!("agent:scout")).expect("scout answered");
    assert_eq!(answer["parent"], asked, "in the thread of what asked it");
    let said = answer["body"].as_str().unwrap();
    for given in [
        "Queues and their tails",
        queues.as_str(),
        "The slowest server sets the pace of a queue",
        "> the tail is where it shows",
        "can you confirm this?",
        "\"Reading\"",
    ] {
        assert!(said.contains(given), "it was given {given}: {said}");
    }
    assert!(!said.contains(PAGE_ONLY), "it was given the page's own words: {said}");
    assert_eq!(rig.count_of("agent.turn.queued").await, 1, "asked once, and not by its own answer");
    // The ask is a row of the factory's Agent requests, asked from the article, which it says (card 1289).
    let row = row_at(&rig, "answered", |row| row["words"] == words).await;
    assert_eq!((&row["agent"], &row["from"]), (&json!("agent:scout"), &json!("article")), "{row}");
    assert_eq!(row["article"], json!(queues), "{row}");

    // A reply in the thread, naming it again, hands it the thread so far.
    let again = json!({ "body": "@scout and the second paragraph?", "anchor": on(&part), "parent": asked });
    rig.send(&format!("/api/records/{page}/comments"), again).await;
    let replies = self::replies(&rig, &page, 4).await;
    let last = replies.iter().rfind(|reply| reply["by"] == json!("agent:scout")).unwrap();
    let said = last["body"].as_str().unwrap();
    assert!(said.contains("can you confirm this?") && said.contains("and the second paragraph?"), "{said}");
    let second = replies.iter().find(|reply| reply["body"] == "@scout and the second paragraph?").unwrap();
    assert_eq!((&second["parent"], &last["parent"]), (&asked, &second["seq"]), "in the same thread");
}

#[tokio::test]
async fn words_of_an_article_the_page_does_not_link_to_are_refused_and_only_a_reader_of_the_page_reads_them()
{
    let rig = Rig::new().await;
    let (page, _, part) = reading(&rig).await;
    let elsewhere = kernel::onarticle::part_of("https://example.com/elsewhere");
    let (status, said) = rig
        .call(
            Method::POST,
            &format!("/api/records/{page}/comments"),
            Some(&rig.token),
            Some(json!({ "body": "true?", "anchor": on(&elsewhere) })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said.to_string().contains("names no article"), "{said}");
    let (status, said) = rig
        .call(
            Method::POST,
            &format!("/api/records/{page}/comments"),
            Some(&rig.token),
            Some(json!({ "body": "true?", "anchor": on(&part) })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{said}");
    // Kept with the page: whoever may not read records reads neither it nor the article.
    let made = rig.send("/api/credentials", json!({ "name": "narrow", "scopes": ["agents:read"] })).await;
    let narrow = made["token"].as_str().unwrap();
    let (status, _) = rig.call(Method::GET, &format!("/api/pages/{page}"), Some(narrow), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = rig
        .call(Method::POST, "/api/articles", Some(narrow), Some(json!({ "url": "http://x/y", "page": page })))
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn an_agent_that_may_not_read_the_page_is_not_asked_on_its_articles_words_and_the_page_says_why() {
    let rig = Rig::with("api-articleasked-not", |config, _| {
        config.adapters.push(("echo".into(), crate::standin::argv(&["cat"])));
    })
    .await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shed", "set_up": false })).await;
    // An agent of another project, narrowed to open that project alone.
    rig.send("/api/agents", json!({ "name": "shedder", "adapter": "echo", "project": "shed" })).await;
    rig.send("/api/agents/shedder/narrow", json!({})).await;
    let (page, _, part) = reading(&rig).await;
    let words = "@shedder is this so?";
    rig.send(&format!("/api/records/{page}/comments"), json!({ "body": words, "anchor": on(&part) })).await;
    let replies = replies(&rig, &page, 2).await;
    let note = replies.iter().find(|reply| reply["body"] != words).expect("the page says why");
    assert!(note["body"].as_str().unwrap().starts_with("shedder was not asked:"), "{note}");
    assert_eq!(rig.count_of("agent.turn.queued").await, 0);
    let row = row_at(&rig, "not-asked", |row| row["words"] == words).await;
    assert_eq!(row["agent"], json!("agent:shedder"), "{row}");
}

#[tokio::test]
async fn an_article_a_page_links_is_read_again_by_the_page_and_its_address_key_or_part_fetching_nothing() {
    let rig = Rig::new().await;
    let (page, queues, part) = reading(&rig).await;
    let key = part.strip_prefix(kernel::onarticle::PART).unwrap().to_string();
    let address = queues.replace(':', "%3A").replace('/', "%2F");
    let fetched = rig.count_of("article.kept").await;
    for named in [&address, &key, &part] {
        let read = rig.read(&format!("/api/pages/{page}/articles/{named}")).await;
        assert_eq!((&read["url"], &read["part"]), (&json!(queues), &json!(part)), "{named}: {read}");
        assert_eq!(read["said"], "read", "{read}");
        let words = read["words"].as_str().unwrap_or_default();
        assert!(words.contains("The slowest server sets the pace of a queue"), "{named}: {words}");
    }
    assert_eq!(rig.count_of("article.kept").await, fetched, "nothing fetched again");
    // One the page does not link to, and one never opened, are not there; what names none is refused.
    let call = |path: String, token: Option<String>| {
        let rig = &rig;
        async move { rig.call(Method::GET, &path, Some(token.as_deref().unwrap_or(&rig.token)), None).await }
    };
    let elsewhere = kernel::onarticle::part_of("https://example.com/elsewhere");
    let (status, said) = call(format!("/api/pages/{page}/articles/{elsewhere}"), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{said}");
    assert!(said.to_string().contains("has no link to an article"), "{said}");
    // On the stand-in's own address: with links' pages fetched, a page's links are asked for their icons.
    let (site, _) = site().await;
    let unread = format!("{site}/unread");
    let body = format!("See [it]({unread}).");
    let other = rig.send("/api/pages", json!({ "title": "Unread", "body": body })).await;
    let other = other["id"].as_str().unwrap();
    let (status, said) =
        call(format!("/api/pages/{other}/articles/{}", kernel::onarticle::part_of(&unread)), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{said}");
    assert!(said.to_string().contains("is not kept"), "{said}");
    let (status, said) = call(format!("/api/pages/{page}/articles/not-a-key"), None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    // Held to whoever may read the page.
    let made = rig.send("/api/credentials", json!({ "name": "narrow", "scopes": ["agents:read"] })).await;
    let narrow = made["token"].as_str().unwrap().to_string();
    let (status, _) = call(format!("/api/pages/{page}/articles/{key}"), Some(narrow)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}
