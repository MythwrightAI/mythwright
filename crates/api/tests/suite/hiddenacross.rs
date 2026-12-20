//! A card that waits on a card of another board says nothing of it to whoever may read the waiting card and not the
//! other board (card 1119): not its id, which names its project, in any row handed to them, and only how many are kept
//! from them; a write of what it waits on by somebody who never saw one keeps it; and its history and events say it
//! only as a card of another board. Whoever may read the other card is handed it as it is.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::lanes::history;

/// Adds a card to `project`'s board waiting on `after`: its id.
async fn add(rig: &Rig, project: &str, title: &str, after: &[&str]) -> String {
    let card = json!({ "title": title, "fields": { "after": after } });
    rig.send(&format!("/api/board/{project}/items"), card).await["id"].as_str().unwrap().to_string()
}

/// What `path` answers `token`, which must be found.
async fn read(rig: &Rig, token: &str, path: &str) -> Value {
    let (status, said) = rig.call(Method::GET, path, Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "GET {path}: {said}");
    said
}

/// The one of `list` whose `id` is `id`.
fn one<'a>(list: &'a Value, id: &str) -> &'a Value {
    list.as_array().unwrap().iter().find(|one| one["id"] == id).unwrap_or_else(|| panic!("no {id} in {list}"))
}

/// Of a card as each door hands it (its fields under `at`), what it waits on and how many were withheld.
fn waits(card: &Value, at: &str) -> (Value, Value) {
    (card[at]["after"].clone(), card["withheld"]["after"].clone())
}

/// Every door that hands out the release's row, as `token` reads it: what each says it waits on, and how many were
/// withheld; and whether any said the other board's card.
async fn doors(rig: &Rig, token: &str, release: &str, theirs: &str) -> Vec<(&'static str, (Value, Value))> {
    let record = read(rig, token, &format!("/api/records/{release}")).await;
    let records = read(rig, token, "/api/collections/a/board/records").await;
    let board = read(rig, token, "/api/board/a").await;
    let lanes = read(rig, token, "/api/board/a?first=10").await;
    let card = read(rig, token, &format!("/api/board/items/{release}")).await;
    let column = read(rig, token, "/api/board/a/columns/draft/cards").await;
    let rows = read(rig, token, "/api/collections/a/board/rows").await;
    let around = read(rig, token, &format!("/api/collections/a/board/rows?around={release}")).await;
    let seen = read(rig, token, &format!("/api/collections/a/board/rows?ids={release}")).await;
    for (door, said) in [
        ("record", &record),
        ("records", &records),
        ("board", &board),
        ("lanes", &lanes),
        ("card", &card),
        ("column", &column),
        ("rows", &rows),
        ("around", &around),
        ("seen", &seen),
    ] {
        let shown = said.to_string();
        if token != rig.token {
            assert!(!shown.contains(theirs), "{door} says {theirs}: {shown}");
        }
    }
    vec![
        ("record", waits(&record, "data")),
        ("records", waits(one(&records["records"], release), "data")),
        ("board", waits(one(&board["items"], release), "more")),
        ("lanes", waits(one(&lanes["items"], release), "more")),
        ("card", waits(&card, "more")),
        ("column", waits(one(&column["cards"], release), "more")),
        ("rows", waits(one(&rows["rows"], release), "data")),
        ("around", waits(&around["around"]["row"], "data")),
        ("seen", waits(&one(&seen["rows"], release)["row"], "data")),
    ]
}

#[tokio::test]
async fn a_card_of_another_board_is_handed_by_no_door_to_whoever_may_not_read_it_and_each_says_how_many_it_kept()
 {
    let rig = Rig::new().await;
    // Grace opens `a` alone; the owner opens every project.
    let grace = crate::opening::given_a(&rig).await;
    let contract = add(&rig, "b", "Sign the contract", &[]).await;
    let notes = add(&rig, "a", "Write the notes", &[]).await;
    let release = add(&rig, "a", "Ship the release", &[contract.as_str(), notes.as_str()]).await;

    // The owner reads the other board: every door hands both, and keeps nothing.
    for (door, said) in doors(&rig, &rig.token, &release, &contract).await {
        assert_eq!(said, (json!([contract, notes]), Value::Null), "{door}");
    }
    // Grace does not: every door hands her only this board's, and says one was kept from her.
    for (door, said) in doors(&rig, &grace, &release, &contract).await {
        assert_eq!(said, (json!([notes]), json!(1)), "{door}");
    }

    // Gathered by what each waits on, a band is not the other board's card for her, and says one was left out.
    let view = json!({ "name": "waits", "kind": "table", "group": "after" });
    rig.send("/api/collections/a/board/views", view).await;
    rig.send("/api/collections/a/board/views/waits/share", json!({})).await;
    let path = "/api/collections/a/board/rows/counted?view=waits";
    let keys = |counted: &Value| -> Vec<Value> {
        counted["bands"].as_array().unwrap().iter().map(|band| band["key"].clone()).collect()
    };
    let owner = read(&rig, &rig.token, path).await;
    assert!(keys(&owner).contains(&json!(contract)), "{owner}");
    let hers = read(&rig, &grace, path).await;
    assert!(!hers.to_string().contains(&contract), "{hers}");
    assert!(keys(&hers).contains(&json!(notes)) && keys(&hers).contains(&json!("")), "{hers}");
    assert_eq!(hers["withheld"], json!(1), "{hers}");
}

#[tokio::test]
async fn a_write_of_what_a_card_waits_on_by_somebody_who_may_not_read_a_card_of_another_board_keeps_it() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let contract = add(&rig, "b", "Sign the contract", &[]).await;
    let notes = add(&rig, "a", "Write the notes", &[]).await;
    let docs = add(&rig, "a", "Write the docs", &[]).await;
    let release = add(&rig, "a", "Ship the release", &[contract.as_str(), notes.as_str()]).await;
    let change = |token: String, fields: Value| {
        let (rig, release) = (&rig, release.clone());
        async move {
            let change = json!({ "fields": fields });
            rig.call(Method::PATCH, &format!("/api/board/items/{release}"), Some(&token), Some(change)).await
        }
    };
    let owner_reads = || async { read(&rig, &rig.token, &format!("/api/board/items/{release}")).await };

    // Grace saves what she sees with the docs for the notes: the contract stays, named once, and her answer keeps it
    // from her.
    let (status, hers) = change(grace.clone(), json!({ "after": [docs] })).await;
    assert_eq!(status, StatusCode::OK, "{hers}");
    assert_eq!(waits(&hers, "more"), (json!([docs]), json!(1)), "{hers}");
    assert_eq!(owner_reads().await["more"]["after"], json!([docs, contract]));
    // Saved as nothing, the same.
    let (status, hers) = change(grace.clone(), json!({ "after": [] })).await;
    assert_eq!(status, StatusCode::OK, "{hers}");
    assert_eq!(owner_reads().await["more"]["after"], json!([contract]));

    // Whoever may read it takes it out.
    let (status, theirs) = change(rig.token.clone(), json!({ "after": [] })).await;
    assert_eq!(status, StatusCode::OK, "{theirs}");
    assert!(owner_reads().await["more"]["after"].as_array().is_none_or(Vec::is_empty));
}

#[tokio::test]
async fn the_history_and_the_events_of_a_change_of_what_a_card_waits_on_say_a_card_of_another_board_only_as_that()
 {
    let rig = Rig::new().await;
    crate::opening::given_a(&rig).await;
    let contract = add(&rig, "b", "Sign the contract", &[]).await;
    let notes = add(&rig, "a", "Write the notes", &[]).await;
    let release = add(&rig, "a", "Ship the release", &[]).await;

    let mark = rig.mark();
    let change = json!({ "fields": { "after": [contract, notes] } });
    let (status, changed) =
        rig.call(Method::PATCH, &format!("/api/board/items/{release}"), Some(&rig.token), Some(change)).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    let id = release.clone();
    let told = rig
        .event("board.item.updated", move |event| {
            event.seq > mark && event.data["id"] == id.as_str() && event.data["changed"] == json!(["after"])
        })
        .await;
    let said = told.data.to_string();
    assert!(!said.contains(&contract) && !said.contains("contract"), "{said}");
    assert!(said.contains(&notes), "{said}");
    history(&rig, &release, "Ada now waits on a card of another board and Write the notes").await;

    // Taken out, the same.
    let change = json!({ "fields": { "after": [notes] } });
    let (status, _) =
        rig.call(Method::PATCH, &format!("/api/board/items/{release}"), Some(&rig.token), Some(change)).await;
    assert_eq!(status, StatusCode::OK);
    let lines = history(&rig, &release, "Ada no longer waits on a card of another board").await;
    assert!(lines.iter().all(|line| !line.contains(&contract)), "{lines:?}");
}

#[tokio::test]
async fn approval_and_inbox_decisions_withhold_dependencies_on_unopened_boards() {
    let rig = &Rig::new().await;
    let token = crate::opening::given_a(rig).await;
    let other = add(rig, "b", "Contract", &[]).await;
    let card = add(rig, "a", "Release", &[&other]).await;
    let path = format!("/api/board/items/{card}/approve");
    let (status, result) = rig.call(Method::POST, &path, Some(&token), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(waits(&result["card"], "more"), (json!([]), json!(1)));
    let params = json!({"to":["applier"],"parts":[{"kind":"cards","column":"draft"}]});
    let body = json!({"source":crate::reviewed::TOLD,"project":"a","params":params,"wait":true});
    let (_, applied) = rig.call(Method::POST, "/api/apply", Some(&token), Some(body)).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let line = crate::reviewed::line(rig, &token).await;
    let path = format!("/api/inbox/{line}/parts/1/cards/{card}");
    for verdict in ["pass", "fail"] {
        let body = json!({"verdict":verdict,"reason":"Missing."});
        let (status, result) = rig.call(Method::POST, &path, Some(&token), Some(body)).await;
        assert_eq!(status, StatusCode::OK, "{result}");
        assert_eq!(waits(&result["card"], "more"), (json!([]), json!(1)));
        assert!(!result.to_string().contains(&other));
    }
}
