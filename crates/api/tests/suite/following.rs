//! Following more than a page (`talk::following`): a wiki with every page
//! under it, one added later included; a table and a channel, each one
//! line saying what changed; hourly, one line once the hour is over, and
//! not at all; nothing one may not read; and a digest told once whatever
//! stops.

use std::sync::Arc;
use std::time::Duration;

use kernel::ManualClock;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{self, Person};

/// Somebody of the factory who chose to be told of what they follow,
/// which rings only once chosen (card 760).
async fn person(rig: &Rig, name: &str) -> Person {
    let one = kept::person(rig, name).await;
    kept::wants(rig, &one.token, &["followed", "following"]).await;
    one
}

const TABLES: &str = "blueprint: tables
permissions: [projects, board]
steps:
  stock:
    do: collection.ensure
    with:
      name: stock
      fields: { title: { type: text, required: true } }
      views: { rows: { kind: table } }
  moods:
    do: collection.ensure
    with: { name: moods, reads: private:journal, fields: { title: { type: text, required: true } } }
";

/// A shop with a table anybody reads and one kept private.
async fn shop(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let applied = rig.send("/api/apply", json!({ "source": TABLES, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
}

/// A node on a clock the test moves, with its owner.
async fn ticking() -> (Rig, ManualClock) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::with("api-following", move |config, _| config.clock = Some(Arc::new(moved))).await;
    (Rig::owned(rig).await, clock)
}

/// `who` follows `kind` `thing` as `more` says: the follow, which is to go well.
async fn follows(rig: &Rig, who: &Person, kind: &str, thing: &str, more: Value) -> Value {
    let mut body = json!({ "kind": kind, "thing": thing });
    for (key, value) in more.as_object().cloned().unwrap_or_default() {
        body[key] = value;
    }
    let (status, follow) = rig.call(Method::POST, "/api/following", Some(&who.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{follow}");
    follow
}

/// The lines of `token`'s inbox, every one, of `kind`.
async fn lines(rig: &Rig, token: &str, kind: &str) -> Vec<Value> {
    let (status, found) = rig.call(Method::GET, "/api/inbox?all=true", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{found}");
    found["lines"].as_array().unwrap().iter().filter(|line| line["kind"] == kind).cloned().collect()
}

/// Waits until `owner` is told a line of `kind` about what begins with
/// `about`, raised to `count`, after `mark`.
async fn told(rig: &Rig, mark: u64, owner: &str, kind: &str, about: &str, count: u64) {
    let (owner, kind, about) = (owner.to_string(), kind.to_string(), about.to_string());
    rig.event("inbox.told", move |event| {
        event.seq > mark
            && event.data["owner"] == owner.as_str()
            && event.data["kind"] == kind.as_str()
            && event.data["about"].as_str().is_some_and(|said| said.starts_with(&about))
            && event.data["count"] == count
    })
    .await;
}

fn id(page: &Value) -> String {
    page["id"].as_str().unwrap().to_string()
}

/// Adds a row called `title` to the shop's `table` as `token`.
async fn row(rig: &Rig, table: &str, title: &str) -> String {
    let path = format!("/api/collections/shop/{table}/records");
    id(&rig.send(&path, json!({ "fields": { "title": title } })).await)
}

/// The changes a line told of, oldest first: each what it was, and what it changed.
async fn changes(rig: &Rig, token: &str, line: &Value) -> Vec<(Value, Value, Value)> {
    let path = format!("/api/inbox/{}/changes", line["id"].as_str().unwrap());
    let (status, found) = rig.call(Method::GET, &path, Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{found}");
    found["changes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (one["noun"].clone(), one["verb"].clone(), one["label"].clone()))
        .collect()
}

#[tokio::test]
async fn following_a_wiki_with_its_pages_tells_of_a_page_added_under_it_later_by_the_wikis_one_line() {
    let rig = Rig::new().await;
    let nell = person(&rig, "Nell").await;
    let wiki =
        id(&rig.send("/api/pages", json!({ "discussion": true, "title": "Frogs: a field guide" })).await);
    let path = format!("/api/pages/{wiki}/follow");
    let (status, page) = rig
        .call(Method::POST, &path, Some(&nell.token), Some(json!({ "follows": true, "pages": true })))
        .await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert_eq!(page["data"]["followers"], json!([nell.actor]), "the page says who follows it, as it did");

    // A page made under it after she followed: her one line of the wiki, opening the new page.
    let tree = id(&rig
        .send("/api/pages", json!({ "discussion": true, "title": "Tree frogs", "under": wiki }))
        .await);
    told(&rig, 0, &nell.actor, "followed", &wiki, 1).await;
    let line = lines(&rig, &nell.token, "followed").await;
    assert_eq!(line.len(), 1, "{line:?}");
    assert_eq!((&line[0]["about"], &line[0]["place"]), (&json!(wiki), &json!(tree)));
    // A page under that one, changed: the same line, raised.
    let glass = id(&rig
        .send("/api/pages", json!({ "discussion": true, "title": "Glass frogs", "under": tree }))
        .await);
    told(&rig, 0, &nell.actor, "followed", &wiki, 2).await;
    let (status, _) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{glass}"),
            Some(&rig.token),
            Some(json!({ "fields": { "body": "See-through." } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    told(&rig, 0, &nell.actor, "followed", &wiki, 3).await;
    let line = lines(&rig, &nell.token, "followed").await;
    assert_eq!((line.len(), &line[0]["place"]), (1, &json!(glass)), "{line:?}");
    assert_eq!(line[0]["on_record"]["did"], json!("Revised the page"));

    // Listed as she follows it, and followed alone again by the page's own door as before.
    let (_, listed) = rig.call(Method::GET, "/api/following", Some(&nell.token), None).await;
    let listed = listed["following"].as_array().unwrap().clone();
    assert_eq!(listed.len(), 1, "{listed:?}");
    assert_eq!(
        (
            &listed[0]["kind"],
            &listed[0]["thing"],
            &listed[0]["pages"],
            &listed[0]["often"],
            &listed[0]["title"]
        ),
        (&json!("page"), &json!(wiki), &json!(true), &json!("once"), &json!("Frogs: a field guide"))
    );
    rig.call(Method::POST, &path, Some(&nell.token), Some(json!({ "follows": true, "pages": false }))).await;
    rig.send("/api/pages", json!({ "discussion": true, "title": "Toads", "under": wiki })).await;
    rig.send(&format!("/api/pages/{wiki}/replies"), json!({ "body": "Which is the loudest?" })).await;
    told(&rig, 0, &nell.actor, "followed", &wiki, 4).await;
    let line = lines(&rig, &nell.token, "followed").await;
    assert_eq!(
        (&line[0]["place"], &line[0]["count"]),
        (&json!(wiki), &json!(4)),
        "the page added told her nothing"
    );
}

#[tokio::test]
async fn following_a_table_and_a_channel_is_one_line_each_saying_what_changed_since_it_was_read() {
    let rig = Rig::new().await;
    shop(&rig).await;
    rig.send("/api/channels", json!({ "name": "general" })).await;
    let nell = person(&rig, "Nell").await;
    let stock = follows(&rig, &nell, "table", "shop/stock", json!({})).await;
    assert_eq!((&stock["title"], &stock["often"]), (&json!("stock of Shop"), &json!("once")));
    follows(&rig, &nell, "channel", "general", json!({})).await;

    let basket = row(&rig, "stock", "Basket").await;
    row(&rig, "stock", "Crate").await;
    let (status, _) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{basket}"),
            Some(&rig.token),
            Some(json!({ "fields": { "title": "Big basket" } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    told(&rig, 0, &nell.actor, "following", "table:shop/stock", 3).await;
    rig.send("/api/channels/general/messages", json!({ "body": "Stock is in." })).await;
    told(&rig, 0, &nell.actor, "following", "channel:", 1).await;
    let told_her = lines(&rig, &nell.token, "following").await;
    assert_eq!(told_her.len(), 2, "{told_her:?}");
    let (channel, table) = (&told_her[0], &told_her[1]);
    assert_eq!(table["says"], json!("stock of Shop: 1 row changed, 2 rows added"), "{table}");
    assert_eq!(channel["says"], json!("#general: 1 new message"), "{channel}");
    assert!(!channel.to_string().contains("Stock is in"), "a line keeps no words of a message: {channel}");
    assert_eq!(
        changes(&rig, &nell.token, table).await,
        [
            (json!("row"), json!("added"), json!("Big basket")),
            (json!("row"), json!("added"), json!("Crate")),
            (json!("row"), json!("changed"), json!("Big basket")),
        ]
    );

    // Read, it says what came after.
    let read = format!("/api/inbox/{}/read", table["id"].as_str().unwrap());
    rig.call(Method::POST, &read, Some(&nell.token), None).await;
    row(&rig, "stock", "Sack").await;
    told(&rig, 0, &nell.actor, "following", "table:shop/stock", 4).await;
    let table = lines(&rig, &nell.token, "following")
        .await
        .into_iter()
        .find(|line| line["about"] == "table:shop/stock");
    assert_eq!(table.unwrap()["says"], json!("stock of Shop: 1 row added"));

    // Her own change tells her nothing; unfollowed, nothing more.
    row(&rig, "stock", "Box").await;
    let (status, _) = rig
        .call(
            Method::POST,
            "/api/collections/shop/stock/records",
            Some(&nell.token),
            Some(json!({ "fields": { "title": "Mine" } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    told(&rig, 0, &nell.actor, "following", "table:shop/stock", 5).await;
    follows(&rig, &nell, "table", "shop/stock", json!({ "follows": false })).await;
    row(&rig, "stock", "Bag").await;
    rig.send("/api/channels/general/messages", json!({ "body": "One more." })).await;
    told(&rig, 0, &nell.actor, "following", "channel:", 2).await;
    let table = lines(&rig, &nell.token, "following")
        .await
        .into_iter()
        .find(|line| line["about"] == "table:shop/stock");
    assert_eq!(table.unwrap()["count"], json!(5), "neither hers nor what came after she stopped");
    let (_, listed) = rig.call(Method::GET, "/api/following", Some(&nell.token), None).await;
    assert_eq!(listed["following"].as_array().unwrap().len(), 1, "{listed}");
}

#[tokio::test]
async fn hourly_is_one_line_once_the_hour_is_over_and_off_is_followed_and_told_nothing() {
    let (rig, clock) = ticking().await;
    shop(&rig).await;
    let (nell, mira, rose) =
        (person(&rig, "Nell").await, person(&rig, "Mira").await, person(&rig, "Rose").await);
    let hourly = follows(&rig, &nell, "table", "shop/stock", json!({ "often": "hourly" })).await;
    assert_eq!(hourly["often"], json!("hourly"));
    follows(&rig, &mira, "table", "shop/stock", json!({})).await;
    follows(&rig, &rose, "table", "shop/stock", json!({ "often": "off" })).await;

    for title in ["Basket", "Crate"] {
        row(&rig, "stock", title).await;
    }
    // Told at once, Mira says when the changes were heard: in the same write as what waits for Nell's hour.
    told(&rig, 0, &mira.actor, "following", "table:shop/stock", 2).await;
    assert!(lines(&rig, &nell.token, "following").await.is_empty(), "nothing until the hour is over");

    clock.advance(Duration::from_secs(3600));
    told(&rig, 0, &nell.actor, "following", "table:shop/stock#", 1).await;
    let digest = lines(&rig, &nell.token, "following").await;
    assert_eq!(digest.len(), 1, "{digest:?}");
    assert_eq!(
        (&digest[0]["says"], &digest[0]["why"]),
        (&json!("stock of Shop: 2 rows added"), &json!("digest"))
    );
    assert_eq!(changes(&rig, &nell.token, &digest[0]).await.len(), 2);
    assert!(lines(&rig, &rose.token, "following").await.is_empty(), "off tells nothing");

    // An hour with nothing in it is no line.
    clock.advance(Duration::from_secs(3600));
    row(&rig, "stock", "Sack").await;
    told(&rig, 0, &mira.actor, "following", "table:shop/stock", 3).await;
    assert_eq!(lines(&rig, &nell.token, "following").await.len(), 1);
    let mark = rig.mark();
    clock.advance(Duration::from_secs(3600));
    told(&rig, mark, &nell.actor, "following", "table:shop/stock#", 1).await;
    let digests = lines(&rig, &nell.token, "following").await;
    assert_eq!(digests.len(), 2, "one line an hour: {digests:?}");
    assert_eq!(digests[0]["says"], json!("stock of Shop: 1 row added"));
}

#[tokio::test]
async fn a_digest_that_waits_as_the_daemon_stops_is_told_once_after_it_starts_again() {
    let (mut rig, clock) = ticking().await;
    shop(&rig).await;
    let (nell, mira) = (person(&rig, "Nell").await, person(&rig, "Mira").await);
    follows(&rig, &nell, "table", "shop/stock", json!({ "often": "hourly" })).await;
    follows(&rig, &mira, "table", "shop/stock", json!({})).await;
    row(&rig, "stock", "Basket").await;
    told(&rig, 0, &mira.actor, "following", "table:shop/stock", 1).await;

    // Stopped while it waits, and started again after its hour.
    rig.restart().await;
    clock.advance(Duration::from_secs(3600));
    told(&rig, 0, &nell.actor, "following", "table:shop/stock#", 1).await;
    // Stopped again after it was told, and a while passes: nothing is told twice.
    rig.restart().await;
    clock.advance(Duration::from_secs(2 * 3600));
    row(&rig, "stock", "Crate").await;
    told(&rig, 0, &mira.actor, "following", "table:shop/stock", 2).await;
    let mark = rig.mark();
    clock.advance(Duration::from_secs(3600));
    told(&rig, mark, &nell.actor, "following", "table:shop/stock#", 1).await;
    let digests = lines(&rig, &nell.token, "following").await;
    let said: Vec<&Value> = digests.iter().map(|line| &line["says"]).collect();
    assert_eq!(said, [&json!("stock of Shop: 1 row added"), &json!("stock of Shop: 1 row added")]);
    let first = changes(&rig, &nell.token, &digests[1]).await;
    assert_eq!(first, [(json!("row"), json!("added"), json!("Basket"))], "the first told Basket alone, once");
}

#[tokio::test]
async fn nobody_follows_what_they_may_not_read_or_is_told_of_it_once_they_may_not() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let nell = person(&rig, "Nell").await;
    rig.send("/api/channels", json!({ "name": "Pay review", "kept": true })).await;
    let general = id(&rig.send("/api/channels", json!({ "name": "general" })).await);
    let refuse = |kind: &'static str, thing: &'static str| {
        let token = nell.token.clone();
        let rig = &rig;
        async move {
            let body = json!({ "kind": kind, "thing": thing });
            let (status, refused) = rig.call(Method::POST, "/api/following", Some(&token), Some(body)).await;
            assert!(
                status == StatusCode::FORBIDDEN || status == StatusCode::NOT_FOUND,
                "{kind} {thing}: {status} {refused}"
            );
        }
    };
    refuse("table", "shop/moods").await;
    refuse("channel", "pay-review").await;
    let (status, refused) = rig
        .call(
            Method::POST,
            "/api/following",
            Some(&nell.token),
            Some(json!({ "kind": "folder", "thing": "x" })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let (_, listed) = rig.call(Method::GET, "/api/following", Some(&nell.token), None).await;
    assert_eq!(listed["following"], json!([]));

    // A key of hers that reads no projects follows none.
    let narrow = crate::kept::key(&rig, &nell.token, &["inbox"]).await;
    let body = json!({ "kind": "project", "thing": "shop" });
    let (status, refused) = rig.call(Method::POST, "/api/following", Some(&narrow), Some(body)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");

    // A channel she followed, kept to its members without her: what is said there tells her nothing.
    follows(&rig, &nell, "channel", "general", json!({})).await;
    rig.send("/api/channels/general/messages", json!({ "body": "Before." })).await;
    told(&rig, 0, &nell.actor, "following", "channel:", 1).await;
    let (status, kept) =
        rig.call(Method::POST, &format!("/api/channels/{general}/keep"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    rig.send(&format!("/api/channels/{general}/messages"), json!({ "body": "After." })).await;
    let elsewhere = id(&rig.send("/api/channels", json!({ "name": "elsewhere" })).await);
    follows(&rig, &nell, "channel", "elsewhere", json!({})).await;
    rig.send("/api/channels/elsewhere/messages", json!({ "body": "Here." })).await;
    told(&rig, 0, &nell.actor, "following", &format!("channel:{elsewhere}"), 1).await;
    let lines = lines(&rig, &nell.token, "following").await;
    assert_eq!(lines.len(), 1, "the line of a channel she may not read is passed over: {lines:?}");
    assert_eq!(lines[0]["says"], json!("#elsewhere: 1 new message"));
}

#[tokio::test]
async fn a_page_is_followed_or_no_longer_by_whoever_may_do_both_its_writes_and_a_key_that_may_do_one_changes_nothing()
 {
    let rig = Rig::new().await;
    let nell = person(&rig, "Nell").await;
    let page = id(&rig.send("/api/pages", json!({ "discussion": true, "title": "Newts" })).await);
    let followed = async |follows: bool| {
        let (_, listed) = rig.call(Method::GET, "/api/following", Some(&nell.token), None).await;
        let (_, shown) = rig.call(Method::GET, &format!("/api/pages/{page}"), Some(&nell.token), None).await;
        let kept = listed["following"].as_array().unwrap().iter().any(|one| one["thing"] == json!(page));
        let on_page =
            shown["page"]["data"]["followers"].as_array().is_some_and(|all| all.contains(&json!(nell.actor)));
        assert_eq!((kept, on_page), (follows, follows), "{listed} {shown}");
    };
    let asked = async |token: &str, follows: bool| {
        let body = json!({ "kind": "page", "thing": page, "follows": follows });
        let (status, refused) = rig.call(Method::POST, "/api/following", Some(token), Some(body)).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
        refused.to_string()
    };

    // A key of hers that changes her box and no page is refused before
    // her follow is written; and one that changes pages and not her box
    // is refused before the page is changed.
    let no_page = crate::kept::key(&rig, &nell.token, &["inbox", "records:read"]).await;
    let mark = rig.mark();
    assert!(asked(&no_page, true).await.contains("`records:write`"));
    followed(false).await;
    let said = journal::EventQuery { after: mark, topics: "inbox.*".into(), ..Default::default() };
    assert!(rig.said(said).await.is_empty(), "no follow was written");
    follows(&rig, &nell, "page", &page, json!({})).await;
    followed(true).await;
    let no_box = crate::kept::key(&rig, &nell.token, &["records"]).await;
    assert!(asked(&no_box, false).await.contains("`inbox:write`"));
    followed(true).await;
}

#[tokio::test]
async fn the_event_closing_a_table_already_refuses_its_inbox_changes() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let nell = person(&rig, "Nell").await;
    follows(&rig, &nell, "table", "shop/stock", json!({})).await;
    row(&rig, "stock", "Basket").await;
    told(&rig, 0, &nell.actor, "following", "table:shop/stock", 1).await;
    let line = lines(&rig, &nell.token, "following").await.pop().unwrap();
    assert_eq!(changes(&rig, &nell.token, &line).await.len(), 1);
    let path = format!("/api/inbox/{}/changes", id(&line));
    let recent = rig.read("/api/events/recent?topics=collection.ensured").await;
    let cursor = recent["cursor"].as_str().unwrap();
    let url = format!("{}/api/events?topics=collection.ensured&since={cursor}", rig.url);
    let mut stream =
        crate::client().get(url).bearer_auth(&nell.token).send().await.unwrap().error_for_status().unwrap();
    let source = TABLES.replace("name: stock", "name: stock\n      reads: private:stock");
    let close = rig.send("/api/apply", json!({"project":"shop","source":source,"wait":true}));
    let read = async {
        crate::followed::frames(&mut stream, |_, event| event["data"]["name"] == "stock").await;
        rig.call(Method::GET, &path, Some(&nell.token), None).await
    };
    let (applied, (status, body)) = tokio::join!(close, crate::soon("the stock declaration", read));
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert_eq!(
        body,
        json!({"error":{"kind":"inbox_closed","message":"What this line is about is no longer open to you."}})
    );
    for (token, line) in [(&rig.token, id(&line)), (&nell.token, "inb_nothing".into())] {
        let path = format!("/api/inbox/{line}/changes");
        let (status, body) = rig.call(Method::GET, &path, Some(token), None).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(
            body,
            json!({"error":{"kind":"not_found","message":format!("there is no line `{line}` in your inbox")}})
        );
    }
}

pub(crate) async fn grace(rig: &Rig) -> Person {
    let token = crate::opening::given_a(rig).await;
    let (status, me) = rig.call(Method::GET, "/api/me", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    kept::wants(rig, &token, &["following", "named"]).await;
    Person { token, actor: format!("user:{}", me["account"]["id"].as_str().unwrap()) }
}

pub(crate) async fn membership(rig: &Rig, grace: &Person, project: &str, method: Method) {
    let path = format!("/api/projects/{project}/members/{}", grace.actor);
    let (status, said) = rig.call(method, &path, Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
}

async fn message(rig: &Rig, project: &str) {
    let name = format!("news-{project}");
    rig.send("/api/channels", json!({"name":name,"project":project})).await;
    rig.send(&format!("/api/channels/{name}/messages"), json!({"body":"shipment"})).await;
}

#[tokio::test]
async fn following_an_unopened_project_answers_as_for_a_missing_one() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    for thing in ["nowhere", "b"] {
        let body = json!({"kind":"project","thing":thing});
        let (status, answer) = rig.call(Method::POST, "/api/following", Some(&grace.token), Some(body)).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{answer}");
        assert_eq!(
            answer,
            json!({"error":{"kind":"not_found","message":format!("there is no project `{thing}`")}})
        );
    }
    follows(&rig, &grace, "project", "a", json!({})).await;
    // Both messages are in the same journal. Wait for the listener to pass the first.
    message(&rig, "b").await;
    message(&rig, "a").await;
    told(&rig, 0, &grace.actor, "following", "project:a", 1).await;
    let seen = lines(&rig, &grace.token, "following").await;
    assert_eq!(seen.len(), 1, "{seen:?}");
    assert_eq!(seen[0]["place"], "project:a");
}

#[tokio::test]
async fn leaving_a_project_hides_the_follow_and_the_line_and_its_changes() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    follows(&rig, &grace, "project", "a", json!({})).await;
    message(&rig, "a").await;
    told(&rig, 0, &grace.actor, "following", "project:a", 1).await;
    let line = lines(&rig, &grace.token, "following").await.pop().unwrap();
    assert_eq!(changes(&rig, &grace.token, &line).await.len(), 1);
    membership(&rig, &grace, "a", Method::DELETE).await;
    let path = format!("/api/inbox/{}", id(&line));
    for one in [path.clone(), format!("{path}/changes")] {
        let (status, answer) = rig.call(Method::GET, &one, Some(&grace.token), None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");
        assert_eq!(answer["error"]["kind"], "inbox_closed");
    }
    for (path, key) in [("/api/inbox", "lines"), ("/api/following", "following")] {
        let (status, answer) = rig.call(Method::GET, path, Some(&grace.token), None).await;
        assert_eq!(status, StatusCode::OK, "{answer}");
        assert_eq!(answer[key], json!([]), "{answer}");
        if key == "lines" {
            assert_eq!(answer["unread"], 0);
        }
    }
}
