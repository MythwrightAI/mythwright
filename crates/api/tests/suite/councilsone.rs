//! A project's councils in one pair of tables (card 962), over HTTP: what a council kept in tables of its own before
//! is carried into its project's tables of councils once (`council.carried`), each session given its council and
//! each seat's answer naming its session by the id it has now, the emptied tables into the Trash and given back from
//! there, and each council given a view of its own rows.

use reqwest::StatusCode;
use serde_json::{Value, json};

use crate::Rig;

/// Applies a blueprint of the suite's own that decides `does` with `with`, and waits for it: what it ended with.
async fn decided(rig: &Rig, name: &str, does: &str, with: &str) -> Value {
    let text = format!("blueprint: {name}\nsteps:\n  done:\n    do: {does}\n    with: {with}\n");
    let applied = rig.send("/api/apply", json!({ "source": text, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    applied
}

/// The rows of `table` of the shop, each its id and what it holds, in the order of their numbers.
async fn rows(rig: &Rig, table: &str) -> Vec<(String, Value)> {
    let read = rig.read(&format!("/api/collections/shop/{table}/records")).await;
    let mut rows = read["records"].as_array().cloned().unwrap_or_default();
    rows.sort_by_key(|row| row["number"].as_i64());
    rows.iter().map(|row| (row["id"].as_str().unwrap().to_string(), row["data"].clone())).collect()
}

/// Adds a row to `table` of the shop: its id.
async fn add(rig: &Rig, table: &str, fields: Value) -> String {
    let path = format!("/api/collections/shop/{table}/records");
    rig.send(&path, json!({ "fields": fields })).await["id"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn what_a_council_kept_in_tables_of_its_own_is_carried_into_its_projects_tables_of_councils_once() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.post("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
    // Its tables of its own, as version 2 of `std/council` kept them, with two sessions and three seats' answers.
    decided(
        &rig,
        "design-tables",
        "collection.ensure",
        "{ name: shop-design-sessions, fields: { title: { type: text, required: true }, about: { type: text }, round: { type: number }, outcome: { type: text }, thread: { type: text } } }",
    )
    .await;
    decided(
        &rig,
        "design-seats",
        "collection.ensure",
        "{ name: shop-design-seats, fields: { title: { type: text, required: true }, session: { type: record, of: shop-design-sessions }, word: { type: text } } }",
    )
    .await;
    let first = add(
        &rig,
        "shop-design-sessions",
        json!({ "title": "@design look at shop-1", "round": 1, "outcome": "passed", "thread": "m1" }),
    )
    .await;
    let second = add(
        &rig,
        "shop-design-sessions",
        json!({ "title": "@design again", "round": 2, "outcome": "failed", "thread": "m9" }),
    )
    .await;
    for (who, session) in [("ann", &first), ("bo", &first), ("ann", &second)] {
        add(&rig, "shop-design-seats", json!({ "title": who, "session": session, "word": "approve" })).await;
    }
    // Its project's tables of councils as a council of version 3 declared them (a council applied now keeps its
    // sessions and ballots in tables kept private, card 1076), each with that council's view of it.
    decided(
        &rig,
        "councils-tables",
        "collection.ensure",
        "{ name: review-councils, fields: { title: { type: text, required: true }, council: { type: text }, about: { type: text }, round: { type: number }, outcome: { type: text }, thread: { type: text } } }",
    )
    .await;
    decided(
        &rig,
        "councils-seats",
        "collection.ensure",
        "{ name: review-council-seats, fields: { title: { type: text, required: true }, council: { type: text }, session: { type: record, of: review-councils }, word: { type: text } } }",
    )
    .await;
    decided(
        &rig,
        "review-views",
        "council.carried",
        "{ project: shop, council: review, sessions: review-councils, seats: review-council-seats }",
    )
    .await;
    let after = rig.mark();
    let carried = decided(
        &rig,
        "carry-design",
        "council.carried",
        "{ project: shop, council: design, sessions: review-councils, seats: review-council-seats, from_sessions: shop-design-sessions, from_seats: shop-design-seats }",
    )
    .await;
    let output = &carried["finished"]["steps"][0]["output"];
    assert_eq!(
        (output["carried"].clone(), output["sessions"].clone(), output["seats"].clone()),
        (json!(true), json!(2), json!(3)),
        "{carried}"
    );

    let sessions = rows(&rig, "review-councils").await;
    assert_eq!(sessions.len(), 2, "{sessions:?}");
    assert!(sessions.iter().all(|(_, row)| row["council"] == "design"), "{sessions:?}");
    // What a session says of its thread is carried with it, so its thread and its verdict are where they were.
    assert_eq!(
        (sessions[0].1["thread"].clone(), sessions[1].1["thread"].clone()),
        (json!("m1"), json!("m9"))
    );
    let seats = rows(&rig, "review-council-seats").await;
    assert_eq!(seats.len(), 3, "{seats:?}");
    let named: Vec<(&str, &str)> = seats
        .iter()
        .map(|(_, row)| (row["title"].as_str().unwrap(), row["session"].as_str().unwrap()))
        .collect();
    let (now_first, now_second) = (sessions[0].0.as_str(), sessions[1].0.as_str());
    assert_eq!(
        named,
        [("ann", now_first), ("bo", now_first), ("ann", now_second)],
        "each names its session as it is now"
    );
    let moved = rig
        .event("record.created", move |event| event.seq > after && event.data["carried"] == json!(first))
        .await;
    assert_eq!(moved.data["id"], json!(now_first));

    // The emptied tables are in the Trash, and nowhere else; given back, a table is there again, empty.
    for gone in ["shop-design-sessions", "shop-design-seats"] {
        let (status, _) = rig.get(&format!("/api/collections/shop/{gone}/records")).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{gone}");
    }
    let trash = rig.read("/api/trash").await;
    let entries: Vec<&Value> =
        trash["trash"].as_array().unwrap().iter().filter(|one| one["kind"] == "table").collect();
    assert_eq!(entries.len(), 2, "{trash}");
    let seats_entry =
        entries.iter().find(|one| one["thing"] == "shop-design-seats").expect("the seats' table");
    rig.send(&format!("/api/trash/{}/restore", seats_entry["id"].as_str().unwrap()), json!({})).await;
    assert!(rows(&rig, "shop-design-seats").await.is_empty());

    // Each council has its view of each table, its rows alone; carried again, nothing is carried twice.
    let listed = rig.read("/api/collections?project=shop").await;
    for table in ["review-councils", "review-council-seats"] {
        let read = listed["collections"].as_array().unwrap().iter().find(|one| one["name"] == table).unwrap();
        let views: Vec<&str> =
            read["views"].as_array().unwrap().iter().filter_map(|one| one["name"].as_str()).collect();
        assert!(views.contains(&"@review") && views.contains(&"@design"), "{table}: {views:?}");
    }
    let again = decided(
        &rig,
        "carry-design-again",
        "council.carried",
        "{ project: shop, council: design, sessions: review-councils, seats: review-council-seats, from_sessions: shop-design-sessions, from_seats: shop-design-seats }",
    )
    .await;
    assert_eq!(again["finished"]["steps"][0]["output"]["sessions"], 0, "{again}");
    assert_eq!(rows(&rig, "review-councils").await.len(), 2);
}
