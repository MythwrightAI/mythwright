//! A page's discussion (card 733): what was a topic is a page, and its
//! replies, its answer, its status and its followers are a discussion it
//! has or is without. Made without one unless asked (New page and New
//! discussion), switched at the door any field is, refused with a sentence
//! where it is off, and the forum's views listing the pages that have one.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

fn id(made: &Value) -> String {
    made["id"].as_str().unwrap_or_else(|| panic!("no id: {made}")).to_string()
}

async fn switched(rig: &Rig, page: &str, on: bool) -> Value {
    let (status, now) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{page}"),
            Some(&rig.token),
            Some(json!({ "fields": { "discussion": on } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{now}");
    now
}

/// What is asked of a page, as the owner asks it: its status and what was said.
async fn asked(rig: &Rig, method: Method, path: &str, body: Value) -> (StatusCode, String) {
    let (status, said) = rig.call(method, path, Some(&rig.token), Some(body)).await;
    (status, said["error"]["message"].as_str().map_or_else(|| said.to_string(), str::to_string))
}

#[tokio::test]
async fn a_page_with_its_discussion_off_takes_no_reply_answer_or_follow_and_says_how_to_switch_it_on() {
    let rig = Rig::new().await;
    let made =
        rig.send("/api/pages", json!({ "title": "How we name branches", "body": "After the card." })).await;
    assert_eq!(made["data"]["discussion"], json!(false), "a new page has none unless asked: {made}");
    let page = id(&made);
    let refused = [
        (Method::POST, format!("/api/pages/{page}/replies"), json!({ "body": "Why?" })),
        (Method::POST, format!("/api/records/{page}/comments"), json!({ "body": "Why?" })),
        (Method::POST, format!("/api/pages/{page}/answer"), json!({ "reply": 1 })),
        (Method::POST, format!("/api/pages/{page}/follow"), json!({ "follows": true })),
        (Method::POST, "/api/following".to_string(), json!({ "kind": "page", "thing": page })),
    ];
    for (method, path, body) in refused {
        let (status, said) = asked(&rig, method, &path, body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{path}: {said}");
        assert!(said.contains("`How we name branches` has no discussion"), "{path}: {said}");
        assert!(
            said.contains(&format!("page discussion {page} on")),
            "{path} says how to switch it on: {said}"
        );
    }
    // Nothing of a follow refused is left half made.
    assert_eq!(rig.read("/api/following").await["following"], json!([]));
    // A comment on a few of its words is the page's own, and so is what answers it.
    let path = format!("/api/records/{page}/comments");
    rig.send(&path, json!({ "body": "Which card?", "anchor": { "quote": "the card" } })).await;
    let read = rig.read(&format!("/api/pages/{page}")).await;
    let on_words =
        read["replies"].as_array().unwrap().iter().find(|one| one["body"] == "Which card?").cloned();
    let on_words = on_words.unwrap_or_else(|| panic!("what was said on its words: {read}"));
    let (status, said) =
        asked(&rig, Method::POST, &path, json!({ "body": "This one.", "parent": on_words["seq"] })).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    // Unfollowing asks nothing of its discussion.
    let (status, said) =
        asked(&rig, Method::POST, &format!("/api/pages/{page}/follow"), json!({ "follows": false })).await;
    assert_eq!(status, StatusCode::OK, "{said}");
}

#[tokio::test]
async fn a_pages_discussion_switched_on_takes_replies_and_follows_and_off_again_keeps_what_was_said() {
    let rig = Rig::new().await;
    let page = id(&rig.send("/api/pages", json!({ "title": "Why the build is slow" })).await);
    let mark = rig.mark();
    let now = switched(&rig, &page, true).await;
    assert_eq!(now["data"]["discussion"], json!(true), "{now}");
    let on = rig.event("topic.discussion.on", |event| event.seq > mark).await;
    assert_eq!(on.data["record"], json!(page));
    let reply = rig.send(&format!("/api/pages/{page}/replies"), json!({ "body": "Linking." })).await;
    rig.send(&format!("/api/pages/{page}/follow"), json!({ "follows": true })).await;
    let (status, said) = asked(
        &rig,
        Method::PATCH,
        &format!("/api/records/{page}"),
        json!({ "fields": { "status": "open" } }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let read = rig.read(&format!("/api/pages/{page}")).await;
    assert_eq!(read["page"]["data"]["status"], json!("open"), "{read}");
    let following = rig.read("/api/following").await;
    assert_eq!(following["following"].as_array().map(Vec::len), Some(1), "{following}");

    let mark = rig.mark();
    switched(&rig, &page, false).await;
    rig.event("topic.discussion.off", |event| event.seq > mark).await;
    let read = rig.read(&format!("/api/pages/{page}")).await;
    assert_eq!(
        read["page"]["data"]["status"],
        Value::Null,
        "how a question stands is its discussion's: {read}"
    );
    let kept = read["replies"].as_array().unwrap();
    assert!(kept.iter().any(|one| one["seq"] == reply["seq"]), "what was said is kept: {read}");
    assert_eq!(rig.read("/api/following").await["following"], json!([]), "followed no more while it is off");
    let (status, said) =
        asked(&rig, Method::POST, &format!("/api/pages/{page}/replies"), json!({ "body": "Still?" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");

    // On again, it is as it was.
    switched(&rig, &page, true).await;
    let read = rig.read(&format!("/api/pages/{page}")).await;
    assert_eq!(read["page"]["data"]["status"], json!("open"), "{read}");
    assert_eq!(rig.read("/api/following").await["following"].as_array().map(Vec::len), Some(1));
}

#[tokio::test]
async fn a_new_discussion_is_a_page_made_with_its_discussion_on_and_so_is_a_question() {
    let rig = Rig::new().await;
    let wiki = id(&rig.send("/api/pages", json!({ "title": "Handbook" })).await);
    let cases = [
        (json!({ "title": "Which store", "discussion": true }), true),
        (json!({ "title": "Which linker", "status": "open" }), true),
        (json!({ "title": "Deploying", "under": wiki }), false),
        (json!({ "title": "Rolling back", "under": wiki, "discussion": true }), true),
        (json!({ "title": "Naming", "discussion": false }), false),
    ];
    for (body, on) in cases {
        let made = rig.send("/api/pages", body.clone()).await;
        assert_eq!(made["data"]["discussion"], json!(on), "{body}: {made}");
        let path = format!("/api/pages/{}/replies", id(&made));
        let (status, said) = asked(&rig, Method::POST, &path, json!({ "body": "Here." })).await;
        assert_eq!(status == StatusCode::OK, on, "{body}: {said}");
    }
    let (status, said) =
        asked(&rig, Method::POST, "/api/pages", json!({ "title": "Odd", "discussion": "yes" })).await;
    assert_eq!((status, said.as_str()), (StatusCode::BAD_REQUEST, "`discussion` is true or false"));
}

#[tokio::test]
async fn the_forums_views_list_only_pages_whose_discussion_is_on() {
    let rig = Rig::new().await;
    let made = |title: &str, more: Value| {
        let mut body = more;
        body["title"] = json!(title);
        let rig = &rig;
        async move { id(&rig.send("/api/pages", body).await) }
    };
    let asked_one = made("Which store", json!({ "status": "open" })).await;
    let answered = made("Which linker", json!({ "status": "open" })).await;
    let thread = made("What we know of the build", json!({ "discussion": true })).await;
    let quiet = made("How we name branches", json!({})).await;
    let switched_off = made("An old question", json!({ "status": "open" })).await;
    let said = rig.send(&format!("/api/pages/{answered}/replies"), json!({ "body": "The fast one." })).await;
    rig.send(&format!("/api/pages/{answered}/answer"), json!({ "reply": said["seq"] })).await;
    rig.send(&format!("/api/pages/{thread}/follow"), json!({ "follows": true })).await;
    rig.send(&format!("/api/pages/{switched_off}/follow"), json!({ "follows": true })).await;
    switched(&rig, &switched_off, false).await;

    let ids = |listed: Value| -> Vec<String> {
        let mut ids: Vec<String> = listed["pages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| one["id"].as_str().unwrap().to_string())
            .collect();
        ids.sort();
        ids
    };
    let sorted = |mut all: Vec<&String>| -> Vec<String> {
        all.sort();
        all.into_iter().cloned().collect()
    };
    assert_eq!(ids(rig.read("/api/pages").await).len(), 5, "every page, with a discussion or not");
    assert_eq!(
        ids(rig.read("/api/pages?discussion=on").await),
        sorted(vec![&asked_one, &answered, &thread]),
        "the pages with a discussion"
    );
    assert_eq!(ids(rig.read("/api/pages?discussion=off").await), sorted(vec![&quiet, &switched_off]));
    assert_eq!(ids(rig.read("/api/pages?status=open").await), vec![asked_one.clone()], "what is asked");
    assert_eq!(
        ids(rig.read("/api/pages?status=answered").await),
        vec![answered.clone()],
        "what was answered"
    );
    assert_eq!(
        ids(rig.read("/api/pages?followed=true").await),
        vec![thread.clone()],
        "what whoever asks follows"
    );
    for (query, says) in [
        ("discussion=yes", "`discussion` is `on` or `off`, not `yes`"),
        ("words=perhaps", "`words` is `on` or `off`, not `perhaps`"),
        ("status=asked", "`status` is one of open, answered, closed, standing, not `asked`"),
        ("by=ada", "pages are narrowed by `discussion`, `status`, `followed` and `words`, not `by`"),
    ] {
        let (status, said) = rig.get(&format!("/api/pages?{query}")).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{query}: {said}");
        assert_eq!(said["error"]["message"], json!(says), "{query}");
    }
}

#[tokio::test]
async fn topics_a_program_from_before_left_with_replies_and_followers_come_through_as_pages_with_their_discussion_on()
 {
    let mut rig = Rig::new().await;
    let question = id(&rig.send("/api/pages", json!({ "title": "Which store", "status": "open" })).await);
    let gathered = id(&rig.send("/api/pages", json!({ "title": "What we know", "discussion": true })).await);
    let said = rig.send(&format!("/api/pages/{question}/replies"), json!({ "body": "The quiet one." })).await;
    rig.send(&format!("/api/pages/{gathered}/follow"), json!({ "follows": true })).await;
    rig.stop().await;
    // As a program from before topics were pages left them: no word of a discussion in their rows, and the step
    // that writes one not yet taken, nor any made after it (the answers to pages' questions, card 1237; the branch a
    // revision was chosen from, card 1221).
    let database = rusqlite::Connection::open(rig.dir.join("data/journal.db")).unwrap();
    database
        .execute_batch(
            "UPDATE records SET data = json_remove(data, '$.discussion') WHERE project = '@' AND collection = 'topics';
             DROP TABLE topic_decided;
             ALTER TABLE topic_revisions DROP COLUMN branch;
             ALTER TABLE topic_revisions DROP COLUMN branch_name;
             UPDATE schema_versions SET version = 3 WHERE namespace = 'topics';",
        )
        .unwrap();
    drop(database);
    rig.start().await;

    let on = ids_of(rig.read("/api/pages?discussion=on").await);
    assert_eq!(on.len(), 2, "both have their discussion: {on:?}");
    let read = rig.read(&format!("/api/pages/{question}")).await;
    assert_eq!(read["page"]["data"]["discussion"], json!(true), "{read}");
    assert_eq!(read["page"]["data"]["status"], json!("open"), "{read}");
    assert!(read["replies"].as_array().unwrap().iter().any(|one| one["seq"] == said["seq"]), "{read}");
    let following = rig.read("/api/following").await;
    assert_eq!(following["following"][0]["thing"], json!(gathered), "{following}");
    let kept = rusqlite::Connection::open(rig.dir.join("data/journal.db")).unwrap();
    let written: i64 = kept
        .query_row(
            "SELECT count(*) FROM records WHERE project = '@' AND collection = 'topics' AND json_extract(data, '$.discussion') = 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(written, 2, "each row says so, as a table's view shows it");
    rig.send(&format!("/api/pages/{question}/replies"), json!({ "body": "Still the quiet one." })).await;
}

fn ids_of(listed: Value) -> Vec<String> {
    listed["pages"].as_array().unwrap().iter().map(|one| one["id"].as_str().unwrap().to_string()).collect()
}

#[tokio::test]
async fn page_lists_leave_out_words_only_when_asked() {
    let rig = Rig::new().await;
    let question =
        id(&rig.send("/api/pages", json!({"title":"Why", "body":"Details", "status":"open"})).await);
    rig.send("/api/pages", json!({"title":"Other"})).await;
    let (status, message) = asked(
        &rig,
        Method::PATCH,
        &format!("/api/records/{question}"),
        json!({"fields":{"summary":"In short"}}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{message}");
    let all = rig.read("/api/pages").await;
    assert_eq!(all, rig.read("/api/pages?words=on").await);
    let mut open = rig.read("/api/pages?status=open").await;
    assert_eq!(ids_of(open.clone()), [question]);
    let data = open["pages"][0]["data"].as_object_mut().unwrap();
    assert_eq!(data.remove("body"), Some(json!("Details")));
    assert_eq!(data.remove("summary"), Some(json!("In short")));
    assert_eq!(rig.read("/api/pages?status=open&words=off").await, open);
    assert_eq!(ids_of(rig.read("/api/pages?words=off").await), ids_of(all));
}

#[tokio::test]
async fn a_thousand_pages_without_words_fit_in_six_hundred_and_fifty_kilobytes() {
    let rig = Rig::new().await;
    let first = rig.send("/api/pages", json!({"title":"Guide", "body":"x".repeat(7000)})).await;
    // Copy the real row in one statement so only listing is exercised at scale.
    let first = id(&first);
    rig.node().app.journal.records_of(None).db().call(move |connection| {
        connection.execute(
            "WITH RECURSIVE n(i) AS (SELECT 2 UNION ALL SELECT i + 1 FROM n WHERE i < 1000)
             INSERT INTO records (id, project, collection, number, data, position, created_by, created, updated)
             SELECT '@-topics-' || i, project, collection, i, data, i, created_by, created, updated
             FROM records, n WHERE id = ?1", [first])
    }).await.unwrap();
    for query in ["", "?words=off"] {
        let response = rig
            .client
            .get(format!("{}/api/pages{query}", rig.url))
            .bearer_auth(&rig.token)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = response.bytes().await.unwrap();
        let listed: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(listed["pages"].as_array().unwrap().len(), 1000);
        if query.is_empty() {
            assert!(bytes.len() >= 7_000_000, "{} bytes with words", bytes.len());
        } else {
            // 608,690 bytes as it was first measured, against more than seven million with their words.
            assert!(bytes.len() < 650_000, "{} bytes without words", bytes.len());
        }
    }
}
