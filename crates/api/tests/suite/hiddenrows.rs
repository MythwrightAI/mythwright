//! A row held to a place somebody does not open (decision 0012, D5; card 1850), asked for where no path the layer reads
//! names it: by its address, by what is attached to it, in a list or a count of its table, and in what an ask or an
//! automation says of it. It answers word for word as a number nobody has, and nothing is written. Grace opens `a`
//! alone (`opening::given_a`). A project named in a body is asked the same way.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::following::grace;
use crate::kept::Person;
use crate::pageparts::{settled, table};

/// What only a row Grace does not open says.
const WORD: &str = "Zanzibar";

fn id_of(made: &Value) -> String {
    let id = made["id"].as_str().or_else(|| made["topic"]["id"].as_str());
    id.unwrap_or_else(|| panic!("it has an id: {made}")).to_string()
}

async fn page(rig: &Rig, title: &str, project: &str) -> String {
    let words = format!("{title}, in full.");
    id_of(&rig.send("/api/pages", json!({ "title": title, "body": words, "project": project })).await)
}

/// Whether `text` names the row `id`, and not only one whose id begins with it, as `@-topics-10` does with
/// `@-topics-1`.
pub(crate) fn names_id(text: &str, id: &str) -> bool {
    let longer = |after: &str| after.starts_with(|next: char| next.is_ascii_digit());
    text.match_indices(id).any(|(at, _)| !longer(&text[at + id.len()..]))
}

#[test]
fn a_text_names_an_id_where_it_stands_whole_and_not_where_a_longer_one_begins_with_it() {
    for text in ["@-topics-1", r#"{"id":"@-topics-1"}"#, "@-topics-10, then @-topics-1.", "@-topics-1-2"] {
        assert!(names_id(text, "@-topics-1"), "{text}");
    }
    for text in ["", "@-topics-", r#"{"id":"@-topics-10"}"#, "@-topics-12 @-topics-100"] {
        assert!(!names_id(text, "@-topics-1"), "{text}");
    }
}

/// What `token` is answered, as text: some of these hand out a file.
async fn asked(rig: &Rig, token: &str, path: &str) -> (StatusCode, String) {
    let sent = rig.client.get(format!("{}{path}", rig.url)).bearer_auth(token).send().await.unwrap();
    (sent.status(), sent.text().await.unwrap())
}

/// Keeps a file `name` at `path`, a record's or a channel's attachments, as `token`: its id.
async fn attached(rig: &Rig, token: &str, path: &str, name: &str) -> String {
    let to = format!("{}{path}/attachments?name={name}", rig.url);
    let sent = rig.client.post(to).bearer_auth(token).body(format!("{WORD}\nok\n")).send().await.unwrap();
    assert_eq!(sent.status(), StatusCode::OK, "{path}");
    id_of(&sent.json().await.unwrap())
}

/// An id like `id` that nobody has.
fn nobodys(id: &str) -> String {
    let (kept, last) = id.split_at(id.len() - 1);
    // Longer than any a test comes to: one that makes a hundred pages has a 97th.
    format!("{kept}{}", if last == "9" { "8" } else { "9" }) + "70707"
}

/// Grace is answered the same of `hidden` as of an id nobody has, at each path `at` makes of one.
async fn alike(rig: &Rig, grace: &Person, hidden: &str, at: &[&str]) {
    let none = nobodys(hidden);
    for path in at {
        let (status, said) = asked(rig, &grace.token, &path.replace("{id}", hidden)).await;
        let (missing, words) = asked(rig, &grace.token, &path.replace("{id}", &none)).await;
        assert_eq!((status, said.replace(hidden, &none)), (missing, words), "{path}");
        assert!(status.is_client_error() && !said.contains(WORD), "{path}: {status} {said}");
    }
}

/// An ask of `b`'s agent made on a card of `a`: its row, which Grace does not open.
async fn agents_request(rig: &Rig) -> String {
    let card = id_of(&rig.send("/api/board/a/items", json!({ "title": "Sell mugs" })).await);
    let words = format!("@builder-b the {WORD} numbers?");
    rig.send(&format!("/api/records/{card}/comments"), json!({ "body": words })).await;
    id_of(&crate::agentrequests::row_at(rig, "not-asked", |row| row["words"] == words).await)
}

#[tokio::test]
async fn a_copy_attached_is_made_a_file_of_a_project_only_by_somebody_who_opens_it() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    rig.send("/api/channels", json!({ "name": "a-talk", "project": "a" })).await;
    let id = attached(&rig, &grace.token, "/api/channels/a-talk", "plan.md").await;
    let said = json!({ "body": "The plan.", "attachments": [id] });
    let posted =
        rig.call(Method::POST, "/api/channels/a-talk/messages", Some(&grace.token), Some(said)).await;
    assert_eq!(posted.0, StatusCode::OK, "{}", posted.1);

    let to = format!("/api/attachments/{id}/project");
    for project in ["b", "nowhere"] {
        let body = json!({ "project": project, "path": "taken.md" });
        let (status, refused) = rig.call(Method::POST, &to, Some(&grace.token), Some(body)).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
        assert_eq!(refused["error"]["message"], format!("there is no project `{project}`"));
    }
    let dir = |project: &str| rig.node().app.studio.projects.dir_of(project).unwrap();
    assert!(!dir("b").join("taken.md").exists(), "nothing is written there");
    let body = json!({ "project": "a", "path": "plan.md" });
    let (status, placed) = rig.call(Method::POST, &to, Some(&grace.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{placed}");
    assert!(dir("a").join("plan.md").exists());
}

#[tokio::test]
async fn what_is_attached_to_a_page_or_a_card_somebody_does_not_open_answers_as_nothing_attached() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    let card = id_of(&rig.send("/api/board/b/items", json!({ "title": WORD })).await);
    let paths = ["/api/attachments/{id}", "/api/attachments/{id}/marks", "/api/attachments/{id}/seen"];
    for row in [page(&rig, WORD, "b").await, card] {
        let at = format!("/api/records/{row}");
        let log = attached(&rig, &rig.token, &at, "run.log").await;
        alike(&rig, &grace, &log, &paths).await;
        let drawn = attached(&rig, &rig.token, &at, "plan.html").await;
        alike(&rig, &grace, &drawn, &["/api/attachments/{id}/view"]).await;

        // Nor does she mark a line of it, or take it away.
        for id in [log.clone(), nobodys(&log)] {
            let body = Some(json!({ "lines": "1", "why": "mine" }));
            let path = format!("/api/attachments/{id}/marks");
            let (status, said) = rig.call(Method::POST, &path, Some(&grace.token), body).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{said}");
            assert_eq!(
                said["error"]["message"],
                format!("there is nothing attached called `{id}`"),
                "{said}"
            );
            let path = format!("{at}/attachments/{id}");
            let (status, said) = rig.call(Method::DELETE, &path, Some(&grace.token), None).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{said}");
        }
        let kept = rig.read(&format!("{at}/attachments")).await;
        assert_eq!(kept["attachments"].as_array().unwrap().len(), 2, "{kept}");
    }
    // Of a page she opens, she is handed it as before.
    let hers = page(&rig, "Sheds", "a").await;
    let log = attached(&rig, &rig.token, &format!("/api/records/{hers}"), "run.log").await;
    let (status, said) = asked(&rig, &grace.token, &format!("/api/attachments/{log}")).await;
    assert!(status == StatusCode::OK && said.contains(WORD), "{status} {said}");
    // How it is folded says how long it is, and none of what is in it.
    let (status, said) = asked(&rig, &grace.token, &format!("/api/attachments/{log}/marks")).await;
    assert!(status == StatusCode::OK && said.contains(r#""total":2"#), "{status} {said}");
}

/// What `token` is told of how many rows the pages' table has: the answer whole, and how many.
async fn pages_counted(rig: &Rig, token: &str) -> (String, u64) {
    let (status, said) = asked(rig, token, "/api/collections/@/topics/rows/counted").await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let read: Value = serde_json::from_str(&said).unwrap();
    assert_eq!(read["whole"], true, "every row was gone through: {said}");
    (said, read["of"].as_u64().unwrap())
}

/// Grace is told the same of how many pages there are as `before`, after `what`: where she is not, both answers and
/// the rows she is handed are said.
async fn counted_alike(rig: &Rig, grace: &Person, before: &str, what: &str) {
    let (now, _) = pages_counted(rig, &grace.token).await;
    if now != before {
        let (_, rows) = asked(rig, &grace.token, "/api/collections/@/topics/rows?limit=200").await;
        panic!("{what} changes what she is told: {before}\nand then {now}\nof the rows {rows}");
    }
}

#[tokio::test]
async fn a_page_or_an_agents_request_somebody_does_not_open_is_not_there_by_its_address() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    let (hidden, hers) = (page(&rig, WORD, "b").await, page(&rig, "Sheds", "a").await);
    let request = agents_request(&rig).await;
    // Written as a record's, it is no address for anybody: `@` is no project's id.
    alike(&rig, &grace, &hidden, &["/api/resources/page:{id}", "/api/resources/record:@/topics/{id}"]).await;
    alike(&rig, &grace, &request, &["/api/resources/record:@/agent-requests/{id}"]).await;
    let (status, said) = asked(&rig, &grace.token, &format!("/api/resources/page:{hers}")).await;
    assert!(status == StatusCode::OK && said.contains("Sheds"), "{status} {said}");
}

#[tokio::test]
async fn how_many_pages_there_are_who_asked_which_agent_and_what_happened_say_nothing_of_a_place_not_opened()
{
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    // The factory's first page makes the pages' table, and then a row is made for each part of every project: hers is
    // the first, and nothing is counted before every part there is has its row.
    let hers = page(&rig, "Sheds", "a").await;
    for project in ["a", "b", "c"] {
        settled(&rig, project, |kept| {
            typed::parts::FIXED.iter().chain(&[typed::parts::BOARD]).all(|part| kept.contains_key(*part))
        })
        .await;
    }
    let (told, she) = pages_counted(&rig, &grace.token).await;
    let (_, owner) = pages_counted(&rig, &rig.token).await;
    let hidden = page(&rig, WORD, "b").await;
    counted_alike(&rig, &grace, &told, "a page of b").await;
    assert_eq!(pages_counted(&rig, &rig.token).await.1, owner + 1, "the owner counts it");
    // Nor a part of b that comes by later, which is a row of the same table.
    table(&rig, "b", "till", "").await;
    settled(&rig, "b", |kept| kept.contains_key("table:till")).await;
    counted_alike(&rig, &grace, &told, "a part of b").await;
    assert_eq!(pages_counted(&rig, &rig.token).await.1, owner + 2, "the owner counts that too");
    // And what she is told is no number that stands still: a page of a is counted.
    page(&rig, "Beds", "a").await;
    assert_eq!(pages_counted(&rig, &grace.token).await.1, she + 1);
    assert_eq!(pages_counted(&rig, &rig.token).await.1, owner + 3);

    let request = agents_request(&rig).await;
    for path in ["/api/collections/@/agent-requests/activity", "/api/collections/@/agent-requests/analytics"]
    {
        let (status, said) = asked(&rig, &grace.token, path).await;
        assert_eq!(status, StatusCode::OK, "{path}: {said}");
        for word in [WORD, request.as_str(), hidden.as_str()] {
            assert!(!names_id(&said, word), "{path} says {word}: {said}");
        }
    }
    // The ask was made in a comment on a card of a, which is hers to read there: any other line that says so is not.
    rig.event(studio::history::TOPIC, |event| event.data["record"] == hidden.as_str()).await;
    let (status, said) = asked(&rig, &grace.token, "/api/history?limit=200").await;
    assert_eq!(status, StatusCode::OK, "{said}");
    for word in [request.as_str(), hidden.as_str()] {
        assert!(!names_id(&said, word), "the history says {word}: {said}");
    }
    let read: Value = serde_json::from_str(&said).unwrap();
    for line in read["lines"].as_array().unwrap().iter().filter(|line| line["project"] != "a") {
        assert!(!line.to_string().contains(WORD), "{line}");
    }
    let owners = rig.read("/api/history?limit=200").await.to_string();
    assert!(names_id(&owners, &hidden), "the owner reads the page's lines: {owners}");
    // The table says no history, so its activity is empty for everybody: its rows are what the owner reads.
    let (_, owners) = asked(&rig, &rig.token, "/api/collections/@/agent-requests/rows?limit=50").await;
    assert!(names_id(&owners, &request), "the owner reads it as before: {owners}");

    // That she looked at one she does not open is not written down, and is answered as any other view is.
    let views = async |id: &str| {
        let body = Some(json!({ "record": id }));
        let path = "/api/collections/@/topics/viewed";
        rig.call(Method::POST, path, Some(&grace.token), body).await
    };
    assert_eq!(views(&hidden).await, views(&nobodys(&hidden)).await);
    let kept = rig.read("/api/collections/@/topics/analytics").await.to_string();
    assert!(!kept.contains(&grace.actor), "{kept}");
    assert_eq!(views(&hers).await.0, StatusCode::OK);
    let kept = rig.read("/api/collections/@/topics/analytics").await.to_string();
    assert!(kept.contains(&grace.actor), "{kept}");
}

/// The ids of the rows a try of an automation answers with: the one it was tried on, and those to choose among.
fn ids_tried(tried: &Value) -> Vec<&str> {
    let rows = tried["rows"].as_array().unwrap().iter();
    rows.chain([&tried["row"]]).map(|row| row["id"].as_str().unwrap()).collect()
}

#[tokio::test]
async fn an_automation_of_the_pages_is_tried_on_none_somebody_does_not_open() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    let hidden = page(&rig, WORD, "b").await;
    // Hers is one whose id begins with the hidden one's, and the last made: a try shows the 20 newest rows alone.
    let mut nth = 0;
    let hers = loop {
        nth += 1;
        let made = page(&rig, &format!("Sheds {nth}"), "a").await;
        if made.starts_with(&hidden) {
            break made;
        }
    };
    let then = json!([{ "do": "tell", "to": [grace.actor], "says": "{Title}!" }]).to_string();
    let tries = async |record: Option<&str>| {
        let mut body = json!({ "title": "News", "table": "topics", "when": "added", "then": then });
        if let Some(record) = record {
            body["record"] = json!(record);
        }
        rig.call(Method::POST, "/api/projects/@/automations/try", Some(&grace.token), Some(body)).await
    };
    let (status, tried) = tries(None).await;
    assert_eq!(status, StatusCode::OK, "{tried}");
    let (said, ids) = (tried.to_string(), ids_tried(&tried));
    assert!(ids.contains(&hers.as_str()) && !said.contains(WORD), "{said}");
    assert!(!ids.contains(&hidden.as_str()) && !names_id(&said, &hidden), "{said}");
    // An answer that did show it is told from this one, as the row tried on or as one to choose.
    for at in ["/row/id", "/rows/0/id"] {
        let mut shown = tried.clone();
        *shown.pointer_mut(at).unwrap() = json!(hidden);
        assert!(
            ids_tried(&shown).contains(&hidden.as_str()) && names_id(&shown.to_string(), &hidden),
            "{at}"
        );
    }
    let none = nobodys(&hidden);
    let ((status, refused), (missing, words)) = (tries(Some(&hidden)).await, tries(Some(&none)).await);
    assert_eq!((status, refused.to_string().replace(&hidden, &none)), (missing, words.to_string()));
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn an_ask_of_a_card_that_waits_on_one_of_a_board_somebody_may_not_read_says_how_many_and_not_which() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    let far = id_of(&rig.send("/api/board/b/items", json!({ "title": WORD })).await);
    let waits = json!({ "title": "Sell mugs", "fields": { "after": [far] } });
    let card = id_of(&rig.send("/api/board/a/items", waits).await);
    // What is so already is answered with the card, which names no card of b.
    let body = json!({ "record": card, "set": { "title": "Sell mugs" } });
    let (status, came) = rig.call(Method::POST, "/api/asked", Some(&grace.token), Some(body.clone())).await;
    assert_eq!((status, &came["came"]), (StatusCode::OK, &json!("nothing")), "{came}");
    assert!(!names_id(&came.to_string(), &far), "{came}");
    assert_eq!(came["record"]["withheld"]["after"], 1, "{came}");
    let (_, owners) = rig.call(Method::POST, "/api/asked", Some(&rig.token), Some(body)).await;
    assert_eq!(owners["record"]["data"]["after"], json!([far]), "{owners}");

    // Asked for just what it waits on, she is answered as of a card nobody has, and so has no guess confirmed.
    let none = nobodys(&far);
    let guesses = async |id: &str| {
        let body = Some(json!({ "record": card, "set": { "after": [id] } }));
        rig.call(Method::POST, "/api/asked", Some(&grace.token), body).await
    };
    let ((status, said), (missing, words)) = (guesses(&far).await, guesses(&none).await);
    assert_eq!((status, said.to_string().replace(&far, &none)), (missing, words.to_string()));
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
}
