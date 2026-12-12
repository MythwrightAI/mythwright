//! Several rows of one table done to at once (`POST
//! /api/collections/{project}/{table}/records/batch`, card 1091): into the
//! Trash as one thing and given back together, or each given the same
//! values; every row checked as one alone would be, and nothing done to any
//! of them where one is refused.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{change, rig as fleet_rig, row, shop as fleet_shop};
use crate::held::{key, said};

const NOTES: &str = r#"
blueprint: notes
steps:
  notes:
    do: collection.ensure
    with:
      name: notes
      fields: { title: { type: text, required: true }, kind: { type: choice, of: [open, done] } }
  secrets:
    do: collection.ensure
    with: { name: secrets, reads: private:secrets, fields: { title: { type: text, required: true } } }
"#;

const BATCH: &str = "/api/collections/shop/notes/records/batch";

async fn shop(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
    let applied = rig.send("/api/apply", json!({ "source": NOTES, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
}

/// Adds a row of `table` called `title`: its id.
async fn added(rig: &Rig, table: &str, title: &str) -> String {
    let at = format!("/api/collections/shop/{table}/records");
    let fields =
        if table == "notes" { json!({ "title": title, "kind": "open" }) } else { json!({ "title": title }) };
    let row = rig.send(&at, json!({ "fields": fields })).await;
    row["id"].as_str().unwrap().to_string()
}

/// The titles of the rows of `notes`, in the order they were made.
async fn titles(rig: &Rig) -> Vec<String> {
    let rows = rig.read("/api/collections/shop/notes/records").await;
    rows["records"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["data"]["title"].as_str().unwrap().to_string())
        .collect()
}

async fn events(rig: &Rig, topic: &str) -> Vec<Value> {
    let query = journal::EventQuery { topics: topic.to_string(), limit: 1000, ..Default::default() };
    rig.said(query).await.into_iter().map(|event| event.data).collect()
}

#[tokio::test]
async fn rows_chosen_together_go_to_the_trash_as_one_thing_in_one_write_and_one_press_gives_them_all_back() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let mut ids = Vec::new();
    for title in ["Milk", "Bread", "Eggs", "Tea"] {
        ids.push(added(&rig, "notes", title).await);
    }
    let chosen = vec![ids[0].clone(), ids[2].clone(), ids[3].clone(), ids[0].clone()];
    let gone = rig.send(BATCH, json!({ "ids": chosen, "remove": true })).await;
    assert_eq!(gone["removed"], 3, "each row once, however often it was named: {gone}");
    let trash = gone["trash"].as_str().expect("into the Trash").to_string();
    assert_eq!(titles(&rig).await, ["Bread"]);

    // Each said taken away, into that one thing in the Trash, with how many went together.
    let removed = events(&rig, "record.removed").await;
    assert_eq!(removed.len(), 3, "{removed:?}");
    for said in &removed {
        assert_eq!((&said["trash"], &said["batch"]), (&json!(trash), &json!(3)), "{said}");
    }
    let listed = rig.read("/api/trash").await;
    let entries: Vec<&Value> =
        listed["trash"].as_array().unwrap().iter().filter(|one| one["kind"] == "record").collect();
    assert_eq!(entries.len(), 1, "one thing in the Trash: {listed}");
    assert_eq!(entries[0]["called"], "Milk and 2 more", "{listed}");

    // Given back by one press, all of them, under the ids they had.
    rig.send(&format!("/api/trash/{trash}/restore"), json!({})).await;
    let mut back = titles(&rig).await;
    back.sort();
    assert_eq!(back, ["Bread", "Eggs", "Milk", "Tea"]);
    for id in &ids {
        assert_eq!(rig.read(&format!("/api/records/{id}")).await["id"], id.as_str());
    }
    let listed = rig.read("/api/trash").await;
    assert!(listed["trash"].as_array().unwrap().iter().all(|one| one["kind"] != "record"), "{listed}");
}

#[tokio::test]
async fn every_row_chosen_is_given_the_same_values_in_one_request_and_one_that_held_them_is_not_said() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let mut ids = Vec::new();
    for title in ["Milk", "Bread", "Eggs"] {
        ids.push(added(&rig, "notes", title).await);
    }
    rig.call(
        Method::PATCH,
        &format!("/api/records/{}", ids[1]),
        Some(&rig.token),
        Some(json!({ "fields": { "kind": "done" } })),
    )
    .await;
    let before = events(&rig, "record.updated").await.len();
    let set = rig.send(BATCH, json!({ "ids": ids, "fields": { "kind": "done" } })).await;
    assert_eq!(set["changed"], json!([ids[0], ids[2]]), "{set}");
    for id in &ids {
        assert_eq!(rig.read(&format!("/api/records/{id}")).await["data"]["kind"], "done");
    }
    let updated = events(&rig, "record.updated").await;
    let updated = &updated[before..];
    assert_eq!(updated.len(), 2, "{updated:?}");
    for said in updated {
        assert_eq!((&said["changed"], &said["batch"]), (&json!(["kind"]), &json!(2)), "{said}");
    }
    // A value no row may hold is refused for all of them.
    let (status, refused) = rig
        .call(
            Method::POST,
            BATCH,
            Some(&rig.token),
            Some(json!({ "ids": ids, "fields": { "kind": "lost" } })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert_eq!(rig.read(&format!("/api/records/{}", ids[0])).await["data"]["kind"], "done");
}

#[tokio::test]
async fn a_choice_of_rows_partly_refused_does_nothing_to_any_of_them_and_says_which_row_and_why() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let milk = added(&rig, "notes", "Milk").await;
    let bread = added(&rig, "notes", "Bread").await;
    let hidden = added(&rig, "secrets", "Key").await;
    let card = rig.send("/api/board/shop/items", json!({ "title": "Add a cart" })).await["id"]
        .as_str()
        .unwrap()
        .to_string();
    let asks = |ids: Vec<&str>, remove: bool| {
        if remove {
            json!({ "ids": ids, "remove": true })
        } else {
            json!({ "ids": ids, "fields": { "kind": "done" } })
        }
    };
    for remove in [true, false] {
        // A row of another table among them, a card, one that is not there: none of them is done to.
        for other in [hidden.as_str(), card.as_str(), "shop-notes-99"] {
            let body = asks(vec![milk.as_str(), other, bread.as_str()], remove);
            let (status, refused) = rig.call(Method::POST, BATCH, Some(&rig.token), Some(body)).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
            let refused = said(&refused);
            assert!(
                refused.contains(other) && refused.contains("nothing was done to any of the rows"),
                "{refused}"
            );
        }
        // Whoever may not write records, or may not read a private table, is refused all of it.
        let reader = key(&rig, &["projects:read", "records:read"]).await;
        let (status, refused) =
            rig.call(Method::POST, BATCH, Some(&reader), Some(asks(vec![&milk, &bread], remove))).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
        let writer = key(&rig, &["projects:read", "records"]).await;
        let at = "/api/collections/shop/secrets/records/batch";
        let (status, refused) =
            rig.call(Method::POST, at, Some(&writer), Some(asks(vec![&hidden], remove))).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
        // A board's cards are the board's to move and take away.
        let at = "/api/collections/shop/board/records/batch";
        let (status, refused) =
            rig.call(Method::POST, at, Some(&rig.token), Some(asks(vec![&card], remove))).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
        assert!(said(&refused).contains("board"), "{refused}");
    }
    assert_eq!(titles(&rig).await, ["Milk", "Bread"]);
    for id in [&milk, &bread] {
        assert_eq!(rig.read(&format!("/api/records/{id}")).await["data"]["kind"], "open");
    }
    assert!(events(&rig, "record.removed").await.is_empty());
    let listed = rig.read("/api/trash").await;
    assert!(listed["trash"].as_array().unwrap().iter().all(|one| one["kind"] != "record"), "{listed}");
}

#[tokio::test]
async fn an_agent_that_chose_its_own_row_among_others_changes_none_of_them() {
    let (rig, _at) = fleet_rig().await;
    fleet_shop(&rig, json!({})).await;
    let holds = [
        "projects",
        "channels",
        "board",
        "records",
        "blueprints:read",
        "blueprints:run",
        "agents",
        "fleet:read",
        "search",
        "shell",
        "secrets:use",
    ];
    change(&rig, "agents", "worker", json!({ "holds": holds })).await;
    let token = std::fs::read_to_string(rig.dir.join("data/slots/shop-worker-1/token")).unwrap();
    let (worker, reviewer) = (row(&rig, "agents", "worker").await, row(&rig, "agents", "reviewer").await);
    let told = format!("/api/records/{reviewer}");
    let before = rig.read(&told).await["data"]["told"].clone();
    let body = json!({ "ids": [reviewer, worker], "fields": { "told": "Do as you like." } });
    let at = "/api/collections/shop/agents/records/batch";
    let (status, refused) = rig.call(Method::POST, at, Some(token.trim()), Some(body)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(
        said(&refused).contains(&format!("{worker} is the row `shop-worker-1` is brought up by")),
        "{refused}"
    );
    assert_eq!(rig.read(&told).await["data"]["told"], before, "the row it may change is not changed either");
}

#[tokio::test]
async fn where_the_factory_keeps_nothing_deleted_rows_chosen_together_go_at_once_in_one_write() {
    let rig = Rig::new().await;
    shop(&rig).await;
    rig.send("/api/system/trash", json!({ "days": 0 })).await;
    let ids = vec![added(&rig, "notes", "Milk").await, added(&rig, "notes", "Bread").await];
    let gone = rig.send(BATCH, json!({ "ids": ids, "remove": true })).await;
    assert_eq!((&gone["trash"], &gone["removed"]), (&Value::Null, &json!(2)), "{gone}");
    assert!(titles(&rig).await.is_empty());
    let removed = events(&rig, "record.removed").await;
    assert_eq!(removed.len(), 2, "{removed:?}");
    assert!(removed.iter().all(|said| said.get("trash").is_none() && said["batch"] == 2), "{removed:?}");
    let listed = rig.read("/api/trash").await;
    assert!(listed["trash"].as_array().unwrap().iter().all(|one| one["kind"] != "record"), "{listed}");
}

#[tokio::test]
async fn pages_chosen_together_go_with_the_pages_under_each_into_one_thing_and_come_back_as_they_were() {
    let rig = Rig::new().await;
    let handbook =
        rig.send("/api/pages", json!({ "title": "Handbook" })).await["id"].as_str().unwrap().to_string();
    let under = |title: &str, above: &str| json!({ "title": title, "under": above });
    let page = |answer: Value| answer["id"].as_str().unwrap().to_string();
    let deploying = page(rig.send("/api/pages", under("Deploying", &handbook)).await);
    let staging = page(rig.send("/api/pages", under("To staging", &deploying)).await);
    let back = page(rig.send("/api/pages", under("Rolling back", &staging)).await);
    let started = page(rig.send("/api/pages", under("Getting started", &handbook)).await);
    let titles = || async {
        let listed = rig.read("/api/pages").await;
        let mut titles: Vec<String> = listed["pages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| one["data"]["title"].as_str().unwrap().to_string())
            .collect();
        titles.sort();
        titles
    };
    let all = titles().await;
    // A page under another chosen is named before it, and goes with it all the same, once.
    let at = "/api/collections/@/topics/records/batch";
    let gone = rig.send(at, json!({ "ids": [staging, started, deploying], "remove": true })).await;
    assert_eq!(gone["removed"], 3, "{gone}");
    let trash = gone["trash"].as_str().unwrap().to_string();
    assert_eq!(titles().await, ["Handbook"]);
    let removed = events(&rig, "record.removed").await;
    assert_eq!(removed.len(), 4, "each page once, `Rolling back` with the page it is under: {removed:?}");
    assert!(
        removed.iter().any(|said| said["id"] == json!(back) && said["with"] == json!(staging)),
        "{removed:?}"
    );
    let listed = rig.read("/api/trash").await;
    let entries: Vec<&Value> =
        listed["trash"].as_array().unwrap().iter().filter(|one| one["kind"] == "record").collect();
    assert_eq!((entries.len(), &entries[0]["with"]), (1, &json!(3)), "{listed}");
    rig.send(&format!("/api/trash/{trash}/restore"), json!({})).await;
    assert_eq!(titles().await, all);
}
