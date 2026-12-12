//! A live table (card 947, L1): a view's rows sent whole, then each row
//! that changes as the view shows it now, in the journal's order; read
//! again where the journal took events out (J1) or where the table or its
//! view changed; refused for what it cannot follow; ended where the table
//! goes.

use std::collections::{BTreeMap, BTreeSet};

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::{Rig, soon};

/// A frame of the stream: its kind, what it carries and its id.
#[derive(Debug, Clone)]
struct Frame {
    kind: String,
    data: Value,
    id: Option<String>,
}

/// A live table's stream as it is read, frame by frame, and what the subscriber holds from it.
struct Watch {
    response: reqwest::Response,
    text: String,
    rows: BTreeMap<String, Value>,
    last: Option<String>,
}

impl Watch {
    async fn open(rig: &Rig, path: &str, since: Option<&str>) -> Watch {
        let since = since.map(|since| format!("{}since={since}", if path.contains('?') { "&" } else { "?" }));
        let address = format!("{}/api/live/{path}{}", rig.url, since.unwrap_or_default());
        let response = crate::client().get(address).bearer_auth(&rig.token).send().await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        Watch { response, text: String::new(), rows: BTreeMap::new(), last: None }
    }

    /// The frames from here to the first that `until` takes, with what the subscriber holds kept as they say.
    async fn until(&mut self, until: impl Fn(&Frame) -> bool) -> Vec<Frame> {
        let mut seen = Vec::new();
        // Held to the suite's patience as a whole: the stream says it is still there every so often, so a wait for
        // each piece alone would never end.
        let deadline = tokio::time::Instant::now() + crate::PATIENCE;
        loop {
            while let Some(end) = self.text.find("\n\n") {
                let block: String = self.text.drain(..end + 2).collect();
                let line =
                    |prefix: &str| block.lines().find_map(|line| line.strip_prefix(prefix)).map(str::trim);
                let Some(data) = line("data:").and_then(|data| serde_json::from_str::<Value>(data).ok())
                else {
                    continue;
                };
                let frame = Frame {
                    kind: line("event:").unwrap_or("message").to_string(),
                    data,
                    id: line("id:").map(str::to_string),
                };
                let id = frame.data["id"].as_str().unwrap_or_default().to_string();
                match frame.kind.as_str() {
                    "row" => {
                        self.rows.insert(id, frame.data["row"].clone());
                    }
                    "gone" => {
                        self.rows.remove(&id);
                    }
                    "again" => self.rows.clear(),
                    _ => {}
                }
                if let Some(id) = &frame.id {
                    self.last = Some(id.clone());
                }
                let done = until(&frame);
                seen.push(frame);
                if done {
                    return seen;
                }
            }
            let Ok(chunk) = tokio::time::timeout_at(deadline, self.response.chunk()).await else {
                panic!("timed out waiting for more of the live table, having had: {seen:?}")
            };
            let Some(chunk) = chunk.unwrap() else { panic!("the stream ended: {seen:?}") };
            self.text.push_str(&String::from_utf8_lossy(&chunk));
        }
    }

    /// Up to the next `ready`.
    async fn ready(&mut self) -> Vec<Frame> {
        self.until(|frame| frame.kind == "ready").await
    }

    fn titles(&self) -> BTreeSet<String> {
        self.rows.values().map(|row| row["data"]["title"].as_str().unwrap_or_default().to_string()).collect()
    }
}

/// A table of Shop's called `name`, with a title and a status, declared with what `more` adds.
async fn table(rig: &Rig, name: &str, more: &str) {
    let text = format!(
        "blueprint: {name}-table\nsteps:\n  made:\n    do: collection.ensure\n    with: {{ name: {name}{more}, fields: {{ title: {{ type: text, required: true }}, status: {{ type: text }}, due: {{ type: date }} }} }}\n"
    );
    let applied = rig.send("/api/apply", json!({ "source": text, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
}

async fn shop(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    table(rig, "notes", "").await;
}

async fn add(rig: &Rig, title: &str, status: &str) -> String {
    let made = rig
        .send(
            "/api/collections/shop/notes/records",
            json!({ "fields": { "title": title, "status": status } }),
        )
        .await;
    made["id"].as_str().unwrap().to_string()
}

async fn set(rig: &Rig, id: &str, fields: Value) {
    let (status, said) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{id}"),
            Some(&rig.token),
            Some(json!({ "fields": fields })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{said}");
}

async fn view(rig: &Rig, name: &str, filter: Value) {
    let saved = rig
        .post("/api/collections/shop/notes/views", json!({ "name": name, "kind": "table", "filter": filter }))
        .await;
    assert_eq!(saved.0, StatusCode::OK, "{}", saved.1);
}

#[tokio::test]
async fn a_live_table_sends_its_rows_then_each_row_as_it_changes_in_the_journals_order() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let first = add(&rig, "First", "open").await;
    let mut watch = Watch::open(&rig, "shop/notes", None).await;
    let opening = watch.ready().await;
    assert_eq!(watch.titles(), BTreeSet::from(["First".to_string()]), "{opening:?}");
    assert!(opening.last().unwrap().id.is_some(), "ready says where it got to");
    // Added, changed and taken away, each in the order said.
    let second = add(&rig, "Second", "open").await;
    set(&rig, &first, json!({ "title": "First, again" })).await;
    let (status, said) =
        rig.call(Method::DELETE, &format!("/api/records/{second}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let mut kinds = Vec::new();
    while !(kinds.contains(&format!("gone {second}"))) {
        for frame in watch.ready().await {
            if frame.kind == "row" || frame.kind == "gone" {
                kinds.push(format!("{} {}", frame.kind, frame.data["id"].as_str().unwrap()));
            }
        }
    }
    let at = |said: &str| {
        kinds.iter().position(|one| one == said).unwrap_or_else(|| panic!("{said} in {kinds:?}"))
    };
    assert!(at(&format!("row {second}")) < at(&format!("gone {second}")), "{kinds:?}");
    assert_eq!(watch.titles(), BTreeSet::from(["First, again".to_string()]));
}

#[tokio::test]
async fn a_row_that_leaves_the_view_is_sent_as_gone_and_one_that_enters_it_as_a_row() {
    let rig = Rig::new().await;
    shop(&rig).await;
    view(&rig, "Open", json!([{ "field": "status", "is": "is", "value": "open" }])).await;
    let one = add(&rig, "One", "open").await;
    add(&rig, "Shut", "closed").await;
    let mut watch = Watch::open(&rig, "shop/notes?view=Open", None).await;
    watch.ready().await;
    assert_eq!(watch.titles(), BTreeSet::from(["One".to_string()]));
    set(&rig, &one, json!({ "status": "closed" })).await;
    watch.until(|frame| frame.kind == "gone").await;
    assert!(watch.rows.is_empty());
    set(&rig, &one, json!({ "status": "open" })).await;
    watch.until(|frame| frame.kind == "row").await;
    assert_eq!(watch.titles(), BTreeSet::from(["One".to_string()]));
}

#[tokio::test]
async fn a_card_moved_on_the_board_and_a_comment_on_a_row_each_arrive_as_a_diff() {
    let rig = Rig::new().await;
    shop(&rig).await;
    rig.board("shop").await;
    let card = rig.send("/api/board/shop/items", json!({ "title": "Mend the till" })).await;
    let card = card["id"].as_str().unwrap().to_string();
    let mut board = Watch::open(&rig, "shop/board", None).await;
    board.ready().await;
    let (status, said) = rig
        .call(
            Method::PATCH,
            &format!("/api/board/items/{card}"),
            Some(&rig.token),
            Some(json!({ "status": "doing" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let moved =
        board.until(|frame| frame.kind == "row" && frame.data["row"]["data"]["status"] == "doing").await;
    assert!(!moved.is_empty());

    // A word said on a card: what it is handed with (how much was said on it) changes, with no cell.
    board.ready().await;
    rig.send(&format!("/api/records/{card}/comments"), json!({ "body": "a word on it" })).await;
    let said = board.until(|frame| frame.kind == "row" && frame.data["row"]["commented"] == 1).await;
    assert_eq!(said.last().unwrap().data["id"], card.as_str(), "{said:?}");
}

#[tokio::test]
async fn what_it_cannot_follow_is_refused_in_a_sentence() {
    let rig = Rig::new().await;
    shop(&rig).await;
    // A view held to a day worked out as it is read.
    view(&rig, "Today", json!([{ "field": "due", "is": "is", "value": "today" }])).await;
    let (status, said) = rig.get("/api/live/shop/notes?view=Today").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said.to_string().contains("worked out as it is read"), "{said}");
    // A day written out is followed.
    view(&rig, "Christmas", json!([{ "field": "due", "is": "is", "value": "2026-12-25" }])).await;
    let mut watch = Watch::open(&rig, "shop/notes?view=Christmas", None).await;
    watch.ready().await;
    // A table whose rows are files.
    table(&rig, "papers", ", store: files").await;
    let (status, said) = rig.get("/api/live/shop/papers").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said.to_string().contains("outside the journal"), "{said}");
    // A table kept from whoever asks is not there for them.
    table(&rig, "secrets", ", reads: private:shop").await;
    let key = rig.send("/api/credentials", json!({ "name": "reader", "scopes": ["records:read"] })).await;
    let address = format!("{}/api/live/shop/secrets", rig.url);
    let refused =
        crate::client().get(address).bearer_auth(key["token"].as_str().unwrap()).send().await.unwrap();
    assert_eq!(refused.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn it_sends_no_more_than_the_rows_route_hands_whoever_asks_and_the_same() {
    let rig = Rig::new().await;
    shop(&rig).await;
    add(&rig, "One", "open").await;
    let mut watch = Watch::open(&rig, "shop/notes?fields=title", None).await;
    watch.ready().await;
    let window = rig.read("/api/collections/shop/notes/rows?fields=title").await;
    let routed: BTreeMap<String, Value> = window["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| (row["id"].as_str().unwrap().to_string(), row.clone()))
        .collect();
    assert_eq!(watch.rows, routed);
    assert!(watch.rows.values().all(|row| row.get("status").is_none()), "{:?}", watch.rows);
}

#[tokio::test]
async fn writes_landing_while_it_reads_the_view_whole_converge() {
    let rig = Rig::new().await;
    shop(&rig).await;
    for n in 0..300 {
        add(&rig, &format!("Before {n}"), "open").await;
    }
    let mut watch = Watch::open(&rig, "shop/notes", None).await;
    for n in 0..20 {
        add(&rig, &format!("During {n}"), "open").await;
    }
    let all = |watch: &Watch| watch.rows.len() == 320;
    while !all(&watch) {
        watch.ready().await;
    }
    assert!(watch.titles().contains("During 19") && watch.titles().contains("Before 0"));
}

#[tokio::test]
async fn a_key_withdrawn_is_sent_nothing_more() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let made = rig.send("/api/credentials", json!({ "name": "watcher", "scopes": ["records:read"] })).await;
    let token = made["token"].as_str().unwrap().to_string();
    let address = format!("{}/api/live/shop/notes", rig.url);
    let mut response = crate::client().get(address).bearer_auth(&token).send().await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let id = made["id"].as_str().or_else(|| made["credential"]["id"].as_str()).unwrap().to_string();
    let (status, said) =
        rig.call(Method::DELETE, &format!("/api/credentials/{id}"), Some(&rig.token), None).await;
    assert!(status.is_success(), "{said}");
    add(&rig, "After", "open").await;
    // The stream ends, and nothing of the row added after is in it.
    let mut text = String::new();
    while let Some(chunk) = soon("the stream to end", response.chunk()).await.unwrap() {
        text.push_str(&String::from_utf8_lossy(&chunk));
    }
    assert!(!text.contains("After"), "{text}");
}

#[tokio::test]
async fn gone_on_from_a_place_it_sends_only_what_was_said_since() {
    let rig = Rig::new().await;
    shop(&rig).await;
    add(&rig, "Kept", "open").await;
    let mut watch = Watch::open(&rig, "shop/notes", None).await;
    watch.ready().await;
    let place = watch.last.clone().unwrap();
    drop(watch);
    add(&rig, "Meanwhile", "open").await;
    let mut again = Watch::open(&rig, "shop/notes", Some(&place)).await;
    let said = again.until(|frame| frame.kind == "row").await;
    assert_eq!(again.titles(), BTreeSet::from(["Meanwhile".to_string()]), "{said:?}");
}

#[tokio::test]
async fn where_events_were_taken_out_of_the_journal_it_reads_the_view_again() {
    let rig = Rig::new().await;
    shop(&rig).await;
    add(&rig, "Kept", "open").await;
    let mut watch = Watch::open(&rig, "shop/notes", None).await;
    watch.ready().await;
    let place = watch.last.clone().unwrap();
    drop(watch);
    let after = add(&rig, "After", "open").await;
    // What was said of a row after the place handed out is taken out of the journal that keeps it.
    let journal = rig.node().app.journal.records_of(Some("shop"));
    assert_eq!(journal.forget_events("record.created", "id", &after).await.unwrap(), 1);
    let mut again = Watch::open(&rig, "shop/notes", Some(&place)).await;
    let said = again.ready().await;
    assert!(said.iter().any(|frame| frame.kind == "again"), "{said:?}");
    assert_eq!(again.titles(), BTreeSet::from(["Kept".to_string(), "After".to_string()]));
}

#[tokio::test]
async fn a_view_saved_narrower_and_a_column_taken_away_mid_stream_are_read_again() {
    let rig = Rig::new().await;
    shop(&rig).await;
    view(&rig, "Some", json!([])).await;
    add(&rig, "Open", "open").await;
    add(&rig, "Shut", "closed").await;
    let mut watch = Watch::open(&rig, "shop/notes?view=Some", None).await;
    watch.ready().await;
    assert_eq!(watch.titles().len(), 2);
    view(&rig, "Some", json!([{ "field": "status", "is": "is", "value": "open" }])).await;
    let said = watch.ready().await;
    assert!(said.iter().any(|frame| frame.kind == "again"), "{said:?}");
    assert_eq!(watch.titles(), BTreeSet::from(["Open".to_string()]));
    // A column taken away rewrites every row with no event of a row: read again, and it is gone from each.
    let added =
        rig.send("/api/collections/shop/notes/fields", json!({ "label": "Extra", "kind": "text" })).await;
    let field = added["field"].as_str().unwrap().to_string();
    watch.ready().await;
    let (status, said) = rig
        .call(Method::DELETE, &format!("/api/collections/shop/notes/fields/{field}"), Some(&rig.token), None)
        .await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let said = watch.ready().await;
    assert!(said.iter().any(|frame| frame.kind == "again"), "{said:?}");
}

#[tokio::test]
async fn a_table_taken_away_ends_its_stream_after_a_removal_of_each_row_it_sent() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let one = add(&rig, "One", "open").await;
    let mut watch = Watch::open(&rig, "shop/notes", None).await;
    watch.ready().await;
    let (status, said) =
        rig.call(Method::DELETE, "/api/collections/shop/notes", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let said = watch.until(|frame| frame.kind == "ended").await;
    assert!(said.iter().any(|frame| frame.kind == "gone" && frame.data["id"] == one.as_str()), "{said:?}");
    assert!(watch.rows.is_empty());
}

#[tokio::test]
async fn every_described_event_of_a_row_or_of_a_table_is_marked_and_every_one_of_a_row_is_kept() {
    let rig = Rig::new().await;
    let described = rig.node().app.engine.registry().own_events();
    // What names a row of a table, or a table, and changes nothing a view of it shows: each with why.
    let not_heard: &[(&str, &str)] = &[
        (
            "automation.",
            "an automation names its row as `record`, and acting changes the row only by events of the row",
        ),
        ("comment.", "a comment changes a row's count of what was said on it, which `record.commented` says"),
        ("collection.icon", "the icon of a column's head"),
        ("collection.titled", "what the table is called for people"),
        ("collection.by_hand", "whether people write its rows"),
        ("collection.indexed", "how its rows are found"),
        (
            "collection.history",
            "a line of a row's history, which is not a cell: the live table hears it by name for \
          a line of what was said on a row, whose count a row is handed with",
        ),
        ("collection.exported", "a copy made of it"),
        ("collection.viewed", "who looked at it"),
        (
            "record.ask",
            "an ask changes a row only where its approval writes it, which says so as an event of the row",
        ),
    ];
    let mut unmarked = Vec::new();
    for spec in described.iter() {
        let names_row = (spec.has("id") && spec.has("collection")) || spec.topic.starts_with("board.item.");
        let names_table = spec.has("project")
            && (spec.has("collection") || spec.has("name"))
            && spec.topic.starts_with("collection.");
        let exempt = not_heard.iter().any(|(begins, _)| spec.topic.starts_with(begins));
        match spec.of {
            Some(behaviour::events::Of::Row) => {
                assert!(
                    spec.kept,
                    "`{}` is of a row and passed on, not kept: a stream that fell behind reads it back",
                    spec.topic
                );
            }
            Some(behaviour::events::Of::Table) => {}
            None if (names_row || names_table) && !exempt => unmarked.push(spec.topic.clone()),
            None => {}
        }
    }
    assert!(
        unmarked.is_empty(),
        "these name a row or a table and are not marked `of_row` or `of_table` where they are described (each \
         crate's `events.rs`), nor said here not to be heard: {unmarked:?}"
    );
    for (begins, why) in not_heard {
        assert!(
            described.iter().any(|spec| spec.topic.starts_with(begins)),
            "`{begins}` ({why}) is described"
        );
    }
}
