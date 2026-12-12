//! Everything's history in one place (`GET /api/history`): every line of
//! every record's history whoever asks may read, of every project and of
//! the factory's pages, newest first, a window at a time; narrowed by
//! project or workspace, who, kind of thing, words and time; and nothing
//! of a table kept private, or of a channel kept to its members, for
//! whoever may not read it.

use std::sync::Arc;

use kernel::ManualClock;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::person;

const MINUTE: i64 = 60_000;

fn on(clock: &ManualClock, ms: i64) {
    clock.advance(std::time::Duration::from_millis(ms as u64));
}

/// A factory whose clock the test moves, with two projects' boards.
async fn factory(label: &str) -> (Rig, ManualClock) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::with(label, |config, _| config.clock = Some(Arc::new(moved))).await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    for name in ["Shop", "Mill"] {
        rig.send("/api/projects", json!({ "name": name, "set_up": false })).await;
        rig.board(&name.to_lowercase()).await;
    }
    (rig, clock)
}

/// A table of rows of `project`'s, kept private under `reads` where it says one.
async fn notes(rig: &Rig, project: &str, reads: Option<&str>) {
    let reads = reads.map(|scope| format!("\n      reads: {scope}")).unwrap_or_default();
    let source = format!(
        "blueprint: notes
permissions: [projects, records]
steps:
  notes:
    do: collection.ensure
    with:
      name: notes{reads}
      fields: {{ title: {{ type: text, required: true }} }}
      history: [record.*]
"
    );
    let made = rig.send("/api/apply", json!({ "source": source, "project": project, "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
}

/// Waits until the keeper of histories has written a line of `record` about `topic`.
async fn written(rig: &Rig, record: &str, topic: &str) {
    rig.event(studio::history::TOPIC, |event| event.data["record"] == record && event.data["topic"] == topic)
        .await;
}

/// The record and kind of thing of each line of a window.
fn lines(window: &Value) -> Vec<(String, String)> {
    let lines = window["lines"].as_array().unwrap_or_else(|| panic!("{window}"));
    lines
        .iter()
        .map(|line| (line["record"].as_str().unwrap().into(), line["thing"].as_str().unwrap().into()))
        .collect()
}

async fn as_(rig: &Rig, token: &str, path: &str) -> Value {
    let (status, answer) = rig.call(Method::GET, path, Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{path}: {answer}");
    answer
}

#[tokio::test]
async fn everything_s_history_is_every_project_s_lines_and_the_pages_newest_first_a_window_at_a_time() {
    let (rig, clock) = factory("api-histories-whole").await;
    notes(&rig, "shop", None).await;
    let ann = person(&rig, "Ann").await;
    // What setting the projects up wrote (each board's kinds of card, its settings) is before this.
    let from = format!("since={}", clock_now(&clock) + 1);
    on(&clock, MINUTE);
    rig.send("/api/board/shop/items", json!({ "title": "Sell mugs" })).await;
    on(&clock, MINUTE);
    rig.send("/api/board/mill/items", json!({ "title": "Grind corn" })).await;
    on(&clock, MINUTE);
    rig.send("/api/collections/shop/notes/records", json!({ "fields": { "title": "Quince" } })).await;
    on(&clock, MINUTE);
    let page =
        rig.send("/api/pages", json!({ "title": "Handbook" })).await["id"].as_str().unwrap().to_string();
    on(&clock, MINUTE);
    let began = clock_now(&clock);
    let said = json!({ "body": "Which tea?" });
    let (status, answer) =
        rig.call(Method::POST, "/api/records/shop-1/comments", Some(&ann.token), Some(said)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    on(&clock, MINUTE);
    rig.call(Method::PATCH, "/api/board/items/mill-1", Some(&rig.token), Some(json!({ "status": "doing" })))
        .await;
    written(&rig, "mill-1", "board.item.moved").await;
    written(&rig, "shop-1", "record.commented").await;
    // A page made is made and revised in one write, and each of the two is a line of its own, written as the
    // keeper of histories comes to it: both are waited for (card 1061).
    written(&rig, &page, "record.created").await;
    written(&rig, &page, "topic.revised").await;
    written(&rig, "shop-notes-1", "record.created").await;

    let whole = rig.read(&format!("/api/history?{from}")).await;
    let all = vec![
        ("mill-1".to_string(), "cards".to_string()),
        ("shop-1".into(), "cards".into()),
        // A page made is made and revised at once, in one event's order.
        (page.clone(), "pages".into()),
        (page.clone(), "pages".into()),
        ("shop-notes-1".into(), "rows".into()),
        ("mill-1".into(), "cards".into()),
        ("shop-1".into(), "cards".into()),
    ];
    assert_eq!(lines(&whole), all, "{whole}");
    let comment = &whole["lines"][1];
    assert_eq!(
        (
            &comment["project"],
            &comment["table"],
            &comment["who"],
            &comment["actor"],
            &comment["title"],
            &comment["change"]
        ),
        (
            &json!("shop"),
            &json!("board"),
            &json!("Ann"),
            &json!(ann.actor),
            &json!("Sell mugs"),
            &json!("commented")
        ),
        "{comment}"
    );
    assert!(comment["said"].as_str().unwrap().contains("Which tea?"), "{comment}");
    assert_eq!(whole["lines"][2]["project"], "@", "a page is the factory's own");
    assert_eq!(whole["lines"][2]["title"], "Handbook");
    assert!(whole["things"].to_string().contains("environments"), "{whole}");

    // Read a window at a time, each going on from where the one before ended.
    let mut windows = Vec::new();
    let mut next: Option<String> = None;
    loop {
        let path = match &next {
            Some(before) => format!("/api/history?{from}&limit=2&before={before}"),
            None => format!("/api/history?{from}&limit=2"),
        };
        let window = rig.read(&path).await;
        assert!(window["lines"].as_array().unwrap().len() <= 2);
        windows.extend(lines(&window));
        match window["next"].as_str() {
            Some(before) => next = Some(before.to_string()),
            None => break,
        }
    }
    assert_eq!(windows, all);
    let whole = rig.read("/api/history?limit=200").await;
    assert!(
        lines(&whole).contains(&("shop-kinds-1".into(), "settings".into())),
        "a board's kinds are settings: {whole}"
    );

    let held = |query: &str| {
        let (rig, from) = (&rig, &from);
        let query = query.to_string();
        async move { lines(&rig.read(&format!("/api/history?{from}&{query}")).await) }
    };
    let of = |at: &[usize]| at.iter().map(|at| all[*at].clone()).collect::<Vec<_>>();
    assert_eq!(held("project=shop").await, of(&[1, 4, 6]), "a project's alone, its pages none");
    assert_eq!(held("project=shop,mill").await, of(&[0, 1, 4, 5, 6]));
    let space = rig.read("/api/workspaces").await["workspaces"][0]["id"].as_str().unwrap().to_string();
    assert_eq!(held(&format!("workspace={space}")).await, all, "a workspace's projects, and its pages");
    assert_eq!(held("by=Ann").await, of(&[1]), "by a person's name");
    assert_eq!(held(&format!("by={}", ann.actor)).await, of(&[1]), "by their actor");
    assert_eq!(held("by=me").await, of(&[0, 2, 3, 4, 5, 6]), "by whoever asks");
    assert_eq!(held("kind=cards").await, of(&[0, 1, 5, 6]));
    assert_eq!(held("kind=pages").await, of(&[2, 3]));
    assert_eq!(held("kind=rows").await, of(&[4]));
    assert_eq!(held("q=TEA").await, of(&[1]), "words, whatever their case");
    assert_eq!(held("q=ann").await, of(&[1]), "whom a line says did it");
    let since = |query: String| {
        let rig = &rig;
        async move { lines(&rig.read(&format!("/api/history?{query}")).await) }
    };
    assert_eq!(since(format!("since={began}")).await, of(&[0, 1]), "since a time");
    assert_eq!(since("since=30s".into()).await, of(&[0]), "since a while back");
    assert_eq!(held("project=shop&kind=cards&by=Ann").await, of(&[1]), "held to all at once");
    for (query, status) in [
        ("kind=best", StatusCode::BAD_REQUEST),
        ("before=nowhere", StatusCode::BAD_REQUEST),
        ("project=nowhere", StatusCode::NOT_FOUND),
        ("workspace=nowhere", StatusCode::NOT_FOUND),
    ] {
        let (said, refused) = rig.get(&format!("/api/history?{query}")).await;
        assert_eq!(said, status, "{query}: {refused}");
    }

    // What is written from now on is told as it is: what the page follows to read again.
    on(&clock, MINUTE);
    rig.call(Method::PATCH, "/api/board/items/shop-1", Some(&rig.token), Some(json!({ "status": "doing" })))
        .await;
    written(&rig, "shop-1", "board.item.moved").await;
    assert_eq!(lines(&rig.read("/api/history?limit=1").await), vec![("shop-1".into(), "cards".into())]);
}

/// The factory's time, as the test's clock says it.
fn clock_now(clock: &ManualClock) -> i64 {
    kernel::Clock::now_ms(clock)
}

#[tokio::test]
async fn a_private_table_s_lines_and_a_kept_channel_s_words_are_left_out_for_whoever_may_not_read_them() {
    let (rig, clock) = factory("api-histories-kept").await;
    notes(&rig, "shop", Some("private:notes")).await;
    let ann = person(&rig, "Ann").await;
    let mira = person(&rig, "Mira").await;
    on(&clock, MINUTE);
    rig.send("/api/board/shop/items", json!({ "title": "Sell mugs" })).await;
    on(&clock, MINUTE);
    rig.send("/api/collections/shop/notes/records", json!({ "fields": { "title": "Quince" } })).await;
    // A project whose name begins as the private table's records do: its board's ids are `shop-notes-…`
    // too, which a journal kept for both would refuse, and a project's own keeps apart.
    let apart = journal::apart() != Some(false);
    if apart {
        rig.send("/api/projects", json!({ "name": "Shop notes", "set_up": false })).await;
        rig.board("shop-notes").await;
        on(&clock, MINUTE);
        rig.send("/api/board/shop-notes/items", json!({ "title": "Plum jam" })).await;
    }
    // Mira speaks in a channel kept to its members, and asks its bot.
    let made = json!({ "name": "Quince review", "kept": true });
    let (status, kept) = rig.call(Method::POST, "/api/channels", Some(&mira.token), Some(made)).await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    let channel = kept["id"].as_str().unwrap().to_string();
    for body in ["the medlar ledger", "@conductor help"] {
        let (status, said) = rig
            .call(
                Method::POST,
                &format!("/api/channels/{channel}/messages"),
                Some(&mira.token),
                Some(json!({ "body": body })),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{said}");
    }
    written(&rig, "shop-1", "board.item.created").await;
    written(&rig, "shop-notes-1", "record.created").await;
    if apart {
        written(&rig, "shop-notes-1", "board.item.created").await;
    }

    // Whoever holds what the table is kept under reads its lines.
    let owner = rig.read("/api/history").await;
    let notes_too: Vec<(String, String)> =
        lines(&owner).into_iter().filter(|(record, _)| record == "shop-notes-1").collect();
    let both = if apart { 2 } else { 1 };
    assert_eq!(notes_too.len(), both, "the private row's line and the other project's card's: {owner}");
    assert!(owner.to_string().contains("Quince"), "{owner}");

    for (who, token) in [("Ann", &ann.token), ("Mira", &mira.token)] {
        let read = as_(&rig, token, "/api/history").await;
        let had = lines(&read);
        assert!(had.contains(&("shop-1".into(), "cards".into())), "{who}: {read}");
        let theirs: Vec<&Value> = read["lines"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|line| line["record"] == "shop-notes-1")
            .collect();
        assert_eq!(theirs.len(), both - 1, "{who}: the other project's card alone: {read}");
        if apart {
            assert_eq!((&theirs[0]["project"], &theirs[0]["table"]), (&json!("shop-notes"), &json!("board")));
        }
        assert!(!read.to_string().contains("Quince"), "{who}: {read}");
        for asked in ["kind=rows", "q=Quince", "project=shop&kind=rows"] {
            let held = as_(&rig, token, &format!("/api/history?{asked}")).await;
            assert!(lines(&held).is_empty(), "{who}, {asked}: {held}");
        }
    }
    // Nothing said in a channel is a line of history: not the words, its name or its id, for anybody.
    for token in [&ann.token, &mira.token, &rig.token] {
        let read = as_(&rig, token, "/api/history?limit=200").await.to_string();
        assert!(
            !read.contains("medlar") && !read.contains(&channel) && !read.contains("Quince review"),
            "{read}"
        );
    }
}
