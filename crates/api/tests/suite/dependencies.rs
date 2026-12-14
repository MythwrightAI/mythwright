//! A table's dependencies, as Notion has them (card 726): a card's
//! **Waits on** (`after`) and **Blocking** (`blocking`) are each the
//! other's reverse, kept in step by the daemon in the write that changes
//! either; any table may turn on its own; a ring of cards that would each
//! wait on the next is refused; and moving a card that is blocked to
//! `doing` goes as the board's `blocked_start` says, by whoever moves it,
//! the fleet included.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, card, rig as fleet_rig, shop};
use crate::lanes::{history, move_card, moved};

/// A `shop` project with a board.
async fn board(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let board = json!({ "blueprint": "std/board", "project": "shop", "wait": true });
    assert_eq!(rig.send("/api/apply", board).await["finished"]["status"], "ok");
}

/// What a card or record names in `field`, nothing said being none.
fn named(holds: &Value, field: &str) -> Vec<String> {
    holds[field].as_array().into_iter().flatten().filter_map(|id| id.as_str().map(str::to_string)).collect()
}

/// Changes what a card holds beyond its own: how it went, and what was answered.
async fn change(rig: &Rig, id: &str, fields: Value) -> (StatusCode, Value) {
    rig.call(
        Method::PATCH,
        &format!("/api/board/items/{id}"),
        Some(&rig.token),
        Some(json!({ "fields": fields })),
    )
    .await
}

/// Moves a card as its owner does: how it went, and what was answered.
async fn moving(rig: &Rig, id: &str, to: &str) -> (StatusCode, Value) {
    rig.call(
        Method::PATCH,
        &format!("/api/board/items/{id}"),
        Some(&rig.token),
        Some(json!({ "status": to })),
    )
    .await
}

/// Says what moving a blocked card to `doing` does on the shop's board.
async fn blocked_start(rig: &Rig, start: &str) -> Value {
    let (status, table) = rig
        .call(
            Method::PATCH,
            "/api/collections/shop/board/fields/after",
            Some(&rig.token),
            Some(json!({ "blocked_start": start })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{table}");
    table
}

#[tokio::test]
async fn a_cards_waits_on_and_blocking_are_kept_in_step_both_ways_each_in_the_write_that_changes_the_other() {
    let rig = Rig::new().await;
    board(&rig).await;
    let floor = add(&rig, "Lay the floor", &[]).await;
    let walls = add(&rig, "Paint the walls", &[]).await;
    // Added waiting on one, the one it waits on says it blocks it.
    let shelves = add(&rig, "Put the shelves up", &[floor.as_str()]).await;
    assert_eq!(named(&card(&rig, &floor).await["more"], "blocking"), std::slice::from_ref(&shelves));

    // Changed to wait on another: the first no longer blocks it, the other does,
    // each said by an event of the same write as the change.
    let mark = rig.mark();
    let (status, answer) = change(&rig, &shelves, json!({ "after": [walls] })).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(named(&card(&rig, &floor).await["more"], "blocking"), Vec::<String>::new());
    assert_eq!(named(&card(&rig, &walls).await["more"], "blocking"), std::slice::from_ref(&shelves));
    let query =
        journal::EventQuery { after: mark, topics: "board.item.updated".into(), ..Default::default() };
    let updated = rig.said(query).await;
    let ids: Vec<&Value> = updated.iter().map(|event| &event.data["id"]).collect();
    assert_eq!(ids, [&json!(shelves), &json!(walls), &json!(floor)], "{updated:?}");
    let numbers: Vec<u64> = updated.iter().map(|event| rig.number(event.seq)).collect();
    assert_eq!(
        numbers,
        [numbers[0], numbers[0] + 1, numbers[0] + 2],
        "one write says all three, one after another"
    );
    history(&rig, &walls, "Ada now blocks Put the shelves up").await;
    history(&rig, &floor, "Ada no longer blocks Put the shelves up").await;

    // Said from the other side, what blocks the floor now names it back.
    let (status, answer) = change(&rig, &walls, json!({ "blocking": [shelves, floor] })).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(named(&card(&rig, &floor).await["more"], "after"), std::slice::from_ref(&walls));
    assert_eq!(named(&card(&rig, &shelves).await["more"], "after"), std::slice::from_ref(&walls));
    // A move, which says nothing of them, keeps what the card holds there.
    move_card(&rig, &walls, "ready", None).await;
    assert_eq!(named(&card(&rig, &walls).await["more"], "blocking"), [shelves.clone(), floor.clone()]);
}

#[tokio::test]
async fn a_change_that_would_have_cards_wait_on_each_other_in_a_ring_is_refused_with_a_sentence_and_nothing_written()
 {
    let rig = Rig::new().await;
    board(&rig).await;
    let floor = add(&rig, "Lay the floor", &[]).await;
    let walls = add(&rig, "Paint the walls", &[floor.as_str()]).await;
    let shelves = add(&rig, "Put the shelves up", &[walls.as_str()]).await;
    let (status, refused) = change(&rig, &floor, json!({ "after": [shelves] })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    let said = refused["error"]["message"].as_str().unwrap_or_default();
    assert!(said.contains(&format!("{floor} → {shelves} → {walls} → {floor}")), "{said}");
    assert_eq!(named(&card(&rig, &floor).await["more"], "after"), Vec::<String>::new());
    assert_eq!(named(&card(&rig, &shelves).await["more"], "blocking"), Vec::<String>::new());
    // From the other side, and on itself, the same.
    let (status, _) = change(&rig, &shelves, json!({ "blocking": [floor] })).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _) = change(&rig, &floor, json!({ "after": [floor] })).await;
    assert_eq!(status, StatusCode::CONFLICT);
    // A diamond is no ring.
    let (status, answer) = change(&rig, &shelves, json!({ "after": [walls, floor] })).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

#[tokio::test]
async fn a_blocked_card_moved_to_doing_is_moved_and_says_so_unless_the_board_refuses_it_naming_what_it_waits_on()
 {
    let rig = Rig::new().await;
    board(&rig).await;
    let floor = add(&rig, "Lay the floor", &[]).await;
    let shelves = add(&rig, "Put the shelves up", &[floor.as_str()]).await;

    // Allowed, the usual: moved, and its history says it waits.
    let (status, answer) = moving(&rig, &shelves, "doing").await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let said = format!("Ada moved it to doing while it waits on {floor} (Lay the floor), not done yet");
    history(&rig, &shelves, &said).await;
    let blocked = rig.event("board.item.blocked", |_| true).await;
    assert_eq!(blocked.data["blockers"], json!([floor]));
    move_card(&rig, &shelves, "ready", None).await;

    // Warned, the daemon moves it as allowed: the client is what asks first.
    let table = blocked_start(&rig, "warn").await;
    let after = table["fields"].as_array().unwrap().iter().find(|field| field["name"] == "after").unwrap();
    assert_eq!(after["blocked_start"], "warn");
    assert_eq!(moving(&rig, &shelves, "doing").await.0, StatusCode::OK);
    move_card(&rig, &shelves, "ready", None).await;

    // Refused: not moved, with a sentence naming what it waits on, by any door.
    blocked_start(&rig, "refuse").await;
    let (status, refused) = moving(&rig, &shelves, "doing").await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    let said = refused["error"]["message"].as_str().unwrap_or_default();
    assert!(said.starts_with(&format!("{shelves} waits on {floor} (Lay the floor), not done yet")), "{said}");
    assert_eq!(card(&rig, &shelves).await["status"], "ready");
    // Once what it waits on is done, it is begun.
    move_card(&rig, &floor, "done", None).await;
    assert_eq!(moving(&rig, &shelves, "doing").await.0, StatusCode::OK);
    // And a word that is none of the three is refused, saying them.
    let (status, wrong) = rig
        .call(
            Method::PATCH,
            "/api/collections/shop/board/fields/after",
            Some(&rig.token),
            Some(json!({ "blocked_start": "never" })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{wrong}");
    assert!(wrong["error"]["message"].as_str().unwrap_or_default().contains("`refuse`"), "{wrong}");
}

#[tokio::test]
async fn the_boards_file_says_what_moving_a_blocked_card_does_and_applied_changes_it() {
    let rig = Rig::new().await;
    board(&rig).await;
    blocked_start(&rig, "refuse").await;
    rig.send("/api/projects/shop/settings/board/export", json!({})).await;
    let dir = std::path::PathBuf::from(rig.read("/api/projects/shop").await["path"].as_str().unwrap());
    let file = dir.join(brand::ID).join(settings::file::kind("board").unwrap().folder).join("shop.toml");
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.contains("blocked_start = \"refuse\""), "{text}");
    let warned = text.replace("blocked_start = \"refuse\"", "blocked_start = \"warn\"");
    let (status, applied) = rig
        .call(
            Method::POST,
            "/api/projects/shop/settings/board/apply",
            Some(&rig.token),
            Some(json!({ "text": warned, "over": true })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    let tables = rig.read("/api/collections?project=shop").await;
    let board = tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == "board").unwrap();
    let after = board["fields"].as_array().unwrap().iter().find(|field| field["name"] == "after").unwrap();
    assert_eq!(after["blocked_start"], "warn");
    // Left out, it is the usual.
    let usual = text.replace("blocked_start = \"refuse\"\n", "");
    let (status, applied) = rig
        .call(
            Method::POST,
            "/api/projects/shop/settings/board/apply",
            Some(&rig.token),
            Some(json!({ "text": usual, "over": true })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    let tables = rig.read("/api/collections?project=shop").await;
    let board = tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == "board").unwrap();
    let after = board["fields"].as_array().unwrap().iter().find(|field| field["name"] == "after").unwrap();
    assert!(after.get("blocked_start").is_none(), "{after}");
}

#[tokio::test]
async fn any_table_turns_on_dependencies_whose_blocked_by_and_blocking_are_kept_in_step() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let table = json!({ "name": "tasks", "layout": "table" });
    let made = json!({ "blueprint": "std/table", "project": "shop", "key": "table-tasks", "params": table, "wait": true });
    assert_eq!(rig.send("/api/apply", made).await["finished"]["status"], "ok");
    let turned = rig.send("/api/collections/shop/tasks/fields", json!({ "kind": "dependencies" })).await;
    let fields = turned["table"]["fields"].as_array().unwrap_or_else(|| panic!("{turned}")).clone();
    let by = fields.iter().find(|field| field["name"] == "blocked_by").unwrap();
    assert_eq!(
        (&by["reverse"], &by["depends"], &by["label_chosen"]),
        (&json!("blocking"), &json!(true), &json!("Blocked by"))
    );
    // Turned on once.
    let (status, _) = rig
        .call(
            Method::POST,
            "/api/collections/shop/tasks/fields",
            Some(&rig.token),
            Some(json!({ "kind": "dependencies" })),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let add = |title: &'static str, fields: Value| {
        let rig = &rig;
        async move {
            let mut cells = json!({ "title": title });
            for (name, value) in fields.as_object().into_iter().flatten() {
                cells[name] = value.clone();
            }
            let added = rig.send("/api/collections/shop/tasks/records", json!({ "fields": cells })).await;
            added["id"].as_str().unwrap_or_else(|| panic!("{added}")).to_string()
        }
    };
    let design = add("Design", json!({})).await;
    let build = add("Build", json!({ "blocked_by": [design] })).await;
    let read = |id: String| {
        let rig = &rig;
        async move { rig.read(&format!("/api/records/{id}")).await["data"].clone() }
    };
    assert_eq!(named(&read(design.clone()).await, "blocking"), std::slice::from_ref(&build));
    let (status, answer) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{design}"),
            Some(&rig.token),
            Some(json!({ "fields": { "blocking": [] } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(named(&read(build.clone()).await, "blocked_by"), Vec::<String>::new());
    // A ring is refused here as on a board.
    let (status, refused) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{design}"),
            Some(&rig.token),
            Some(json!({ "fields": { "blocked_by": [design] } })),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    // Turned off, both go together.
    let (status, off) =
        rig.call(Method::DELETE, "/api/collections/shop/tasks/fields/blocking", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{off}");
    let names: Vec<&Value> = off["fields"].as_array().unwrap().iter().map(|field| &field["name"]).collect();
    assert!(!names.contains(&&json!("blocked_by")) && !names.contains(&&json!("blocking")), "{names:?}");
}

#[tokio::test]
async fn the_fleet_takes_a_card_that_waits_only_once_what_it_waits_on_is_done_and_a_board_that_refuses_holds_it_for_everybody()
 {
    let (rig, _at) = fleet_rig().await;
    shop(&rig, json!({})).await;
    blocked_start(&rig, "refuse").await;
    let floor = add(&rig, "Lay the floor", &[]).await;
    let shelves = add(&rig, "Put the shelves up", &[floor.as_str()]).await;
    move_card(&rig, &shelves, "ready", None).await;
    rig.event("card.waiting", |_| true).await;
    // Nobody begins it by hand meanwhile either.
    let (status, refused) = moving(&rig, &shelves, "doing").await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert_eq!(card(&rig, &shelves).await["status"], "ready");
    // Done by hand, what it waits on lets the fleet take it, with nothing refused.
    let mark = rig.mark();
    move_card(&rig, &floor, "done", None).await;
    moved(&rig, &shelves, "doing", mark).await;
    assert_eq!(rig.count_of("board.item.blocked").await, 0);
}

#[tokio::test]
async fn a_board_made_before_cards_were_named_back_is_given_blocking_from_what_its_cards_wait_on_as_the_daemon_starts()
 {
    let mut rig = Rig::new().await;
    board(&rig).await;
    let floor = add(&rig, "Lay the floor", &[]).await;
    let walls = add(&rig, "Paint the walls", &[floor.as_str()]).await;
    let shelves = add(&rig, "Put the shelves up", &[floor.as_str(), walls.as_str()]).await;
    // As the board was before: `after` named nobody back, and there was no `blocking`.
    let file = rig.kept_in("shop");
    rig.stop().await;
    let db = rusqlite::Connection::open(&file).unwrap();
    let read = "SELECT fields FROM collections WHERE project = 'shop' AND name = 'board'";
    let fields: String = db.query_row(read, [], |row| row.get(0)).unwrap();
    let mut fields: Vec<Value> = serde_json::from_str(&fields).unwrap();
    fields.retain(|field| field["name"] != "blocking");
    for field in fields.iter_mut().filter(|field| field["name"] == "after") {
        field.as_object_mut().unwrap().remove("reverse");
        field.as_object_mut().unwrap().remove("depends");
    }
    let write = "UPDATE collections SET fields = ?1 WHERE project = 'shop' AND name = 'board'";
    db.execute(write, [serde_json::to_string(&fields).unwrap()]).unwrap();
    db.execute("UPDATE records SET data = json_remove(data, '$.blocking') WHERE collection = 'board'", [])
        .unwrap();
    drop(db);
    rig.start().await;
    rig.event("collection.grown", |event| event.data["name"] == "board").await;
    assert_eq!(named(&card(&rig, &floor).await["more"], "blocking"), [walls.clone(), shelves.clone()]);
    assert_eq!(named(&card(&rig, &walls).await["more"], "blocking"), std::slice::from_ref(&shelves));
    // And from then on, kept in step.
    let (status, answer) = change(&rig, &shelves, json!({ "after": [walls] })).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(named(&card(&rig, &floor).await["more"], "blocking"), std::slice::from_ref(&walls));
}
