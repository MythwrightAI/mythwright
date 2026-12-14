//! A board's kinds of card and a card's parts. A board made now starts
//! with the kinds that ship (Feature, Task, Bug, Issue), rows of the table
//! beside it; one a person took away or renamed is never given again, a
//! kind a later version ships is offered and not added, and a board made
//! before kinds is given none and offered all. A card is part of another
//! card of its board (`part_of`, a relation), which says how many of its
//! parts are done. And a project's features, from before, become cards of
//! kind Feature with the cards that were part of each part of it.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::card;
use crate::lanes::move_card;

/// A `shop` project with a board.
async fn board(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let board = json!({ "blueprint": "std/board", "project": "shop", "wait": true });
    assert_eq!(rig.send("/api/apply", board).await["finished"]["status"], "ok");
}

/// The board's kinds, by title, and the titles of what it is offered, new and back.
async fn kinds(rig: &Rig) -> (Vec<String>, Vec<String>, Vec<String>) {
    let read = rig.read("/api/board/shop/kinds").await;
    let titles = |list: &Value, at: &str| -> Vec<String> {
        list.as_array().unwrap().iter().map(|one| one[at].as_str().unwrap().to_string()).collect()
    };
    let kinds: Vec<String> = read["kinds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["data"]["title"].as_str().unwrap().to_string())
        .collect();
    (kinds, titles(&read["offered"]["new"], "title"), titles(&read["offered"]["back"], "title"))
}

/// The id of the board's kind called `title`.
async fn kind(rig: &Rig, title: &str) -> String {
    let read = rig.read("/api/board/shop/kinds").await;
    let found = read["kinds"].as_array().unwrap().iter().find(|one| one["data"]["title"] == title);
    found.unwrap_or_else(|| panic!("no kind {title}: {read}"))["id"].as_str().unwrap().to_string()
}

/// Adds a card holding `fields` beyond a card's own: its id.
async fn add(rig: &Rig, title: &str, fields: Value) -> String {
    let card = json!({ "title": title, "fields": fields });
    let (status, added) = rig.call(Method::POST, "/api/board/shop/items", Some(&rig.token), Some(card)).await;
    assert_eq!(status, StatusCode::OK, "{added}");
    added["id"].as_str().unwrap().to_string()
}

/// The board's field `name`, as the daemon hands it out.
async fn field(rig: &Rig, table: &str, name: &str) -> Option<Value> {
    let tables = rig.read("/api/collections?project=shop").await;
    let table = tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == table)?;
    table["fields"].as_array().unwrap().iter().find(|one| one["name"] == name).cloned()
}

/// Says to the board's kinds `{ how: [names] }`.
async fn kinds_asked(rig: &Rig, how: &str, names: &[&str]) -> Value {
    rig.send("/api/board/shop/kinds", json!({ how: names })).await
}

/// Leaves the shop's board as an earlier version made it, with the daemon
/// away: no table of kinds and nothing kept of them, no `kind`, and its
/// `part_of` words (`cells` written into those cards' `part_of`).
async fn as_before_kinds(rig: &mut Rig, cells: &[(&str, &str)], named: &[(&str, &str)]) {
    let file = rig.kept_in("shop");
    rig.stop().await;
    crate::retired::written_before(&rig.config.data_dir, named);
    let db = rusqlite::Connection::open(&file).unwrap();
    let read = "SELECT fields FROM collections WHERE project = 'shop' AND name = 'board'";
    let fields: String = db.query_row(read, [], |row| row.get(0)).unwrap();
    let mut fields: Vec<Value> = serde_json::from_str(&fields).unwrap();
    fields.retain(|field| field["name"] != "kind");
    for field in fields.iter_mut().filter(|field| field["name"] == "part_of") {
        *field = json!({ "name": "part_of", "kind": "text", "quiet": true });
    }
    let write = "UPDATE collections SET fields = ?1 WHERE project = 'shop' AND name = 'board'";
    db.execute(write, [serde_json::to_string(&fields).unwrap()]).unwrap();
    db.execute("UPDATE records SET data = json_remove(data, '$.kind') WHERE collection = 'board'", [])
        .unwrap();
    db.execute("DELETE FROM records WHERE project = 'shop' AND collection = 'kinds'", []).unwrap();
    db.execute("DELETE FROM collections WHERE project = 'shop' AND name = 'kinds'", []).unwrap();
    db.execute("DELETE FROM kv WHERE namespace = 'rows.defaults'", []).unwrap();
    for (id, part_of) in cells {
        let write = "UPDATE records SET data = json_set(data, '$.part_of', ?2) WHERE id = ?1";
        db.execute(write, [*id, *part_of]).unwrap();
    }
    drop(db);
    rig.start().await;
}

#[tokio::test]
async fn a_new_board_starts_with_four_kinds_and_one_taken_away_is_offered_back_and_never_given_again() {
    let mut rig = Rig::new().await;
    board(&rig).await;
    let four = ["Feature", "Task", "Bug", "Issue"].map(str::to_string).to_vec();
    assert_eq!(kinds(&rig).await, (four.clone(), vec![], vec![]));
    let kind = field(&rig, "board", "kind").await.unwrap();
    assert_eq!((&kind["kind"], &kind["of"]), (&json!("record"), &json!(["kinds"])), "{kind}");

    // Taken away, Bug is not given again by the board applied again, nor by a start: it is offered back.
    let bug = self::kind(&rig, "Bug").await;
    let till = add(&rig, "Fix the till", json!({ "kind": bug })).await;
    let (status, _) = rig.call(Method::DELETE, &format!("/api/records/{bug}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK);
    let again = json!({ "blueprint": "std/board", "project": "shop", "wait": true, "force": true });
    assert_eq!(rig.send("/api/apply", again).await["finished"]["status"], "ok");
    rig.restart().await;
    let three = ["Feature", "Task", "Issue"].map(str::to_string).to_vec();
    assert_eq!(kinds(&rig).await, (three.clone(), vec![], vec!["Bug".to_string()]));

    // One renamed is still the one given, and is offered nothing for.
    let task = self::kind(&rig, "Task").await;
    rig.call(
        Method::PATCH,
        &format!("/api/records/{task}"),
        Some(&rig.token),
        Some(json!({ "fields": { "title": "Chore" } })),
    )
    .await;
    assert_eq!(kinds(&rig).await.2, vec!["Bug".to_string()]);

    // Taken with one ask, Bug is there again, given back from the Trash, so
    // the card that was a bug is one again; and nothing is offered.
    let taken = kinds_asked(&rig, "take", &["bug"]).await;
    assert_eq!(taken["kinds"].as_array().unwrap().len(), 4, "{taken}");
    assert_eq!(kinds(&rig).await.2, Vec::<String>::new());
    assert_eq!(self::kind(&rig, "Bug").await, bug);
    assert_eq!(card(&rig, &till).await["more"]["kind"], json!(bug));

    // Taken away and turned down, it is offered no more, across a start.
    let bug = self::kind(&rig, "Bug").await;
    rig.call(Method::DELETE, &format!("/api/records/{bug}"), Some(&rig.token), None).await;
    kinds_asked(&rig, "decline", &["Bug"]).await;
    rig.restart().await;
    let chore = ["Feature", "Chore", "Issue"].map(str::to_string).to_vec();
    assert_eq!(kinds(&rig).await, (chore, vec![], vec![]));

    // A kind of the board's own, and one that ships asked for by its name.
    let added = rig.send("/api/board/shop/kinds", json!({ "add": "Spike", "colour": "olive" })).await;
    let spike = added["added"][0].clone();
    assert_eq!(
        (&spike["data"]["title"], &spike["data"]["colour"]),
        (&json!("Spike"), &json!("olive")),
        "{added}"
    );
    rig.send("/api/board/shop/kinds", json!({ "add": "bug" })).await;
    assert_eq!(
        kinds(&rig).await.0,
        ["Feature", "Chore", "Issue", "Spike", "Bug"].map(str::to_string).to_vec()
    );
}

#[tokio::test]
async fn a_kind_a_later_version_ships_is_offered_to_a_board_made_before_it_and_not_added() {
    let mut rig = Rig::new().await;
    board(&rig).await;
    // As a board made by a version that shipped no Issue: it was never shown one.
    let file = rig.kept_in("shop");
    rig.stop().await;
    let db = rusqlite::Connection::open(&file).unwrap();
    let had =
        json!({ "seen": ["feature", "task", "bug"], "given": ["feature", "task", "bug"], "declined": [] });
    db.execute(
        "UPDATE kv SET value = ?1 WHERE namespace = 'rows.defaults' AND key = 'shop/kinds'",
        [had.to_string()],
    )
    .unwrap();
    db.execute(
        "DELETE FROM records WHERE collection = 'kinds' AND json_extract(data, '$.shipped') = 'issue'",
        [],
    )
    .unwrap();
    drop(db);
    rig.start().await;
    let three = ["Feature", "Task", "Bug"].map(str::to_string).to_vec();
    assert_eq!(kinds(&rig).await, (three, vec!["Issue".to_string()], vec![]));
    let again = json!({ "blueprint": "std/board", "project": "shop", "wait": true, "force": true });
    assert_eq!(rig.send("/api/apply", again).await["finished"]["status"], "ok");
    assert_eq!(
        kinds(&rig).await.1,
        vec!["Issue".to_string()],
        "applied again it is still offered and not added"
    );
    let taken = kinds_asked(&rig, "take", &["issue"]).await;
    assert_eq!(taken["added"][0]["data"]["shipped"], "issue", "{taken}");
    assert_eq!(
        kinds(&rig).await,
        (["Feature", "Task", "Bug", "Issue"].map(str::to_string).to_vec(), vec![], vec![])
    );
}

#[tokio::test]
async fn a_board_made_before_kinds_is_given_none_and_offered_all_four_and_its_part_of_names_the_card() {
    let mut rig = Rig::new().await;
    board(&rig).await;
    let cart = add(&rig, "A cart", json!({})).await;
    let model = add(&rig, "The cart's model", json!({})).await;
    as_before_kinds(&mut rig, &[(model.as_str(), cart.as_str())], &[]).await;
    let four = ["Feature", "Task", "Bug", "Issue"].map(str::to_string).to_vec();
    assert_eq!(kinds(&rig).await, (vec![], four, vec![]));
    let kind = field(&rig, "board", "kind").await.unwrap();
    assert_eq!(kind["of"], json!(["kinds"]), "{kind}");
    let part_of = field(&rig, "board", "part_of").await.unwrap();
    assert_eq!((&part_of["kind"], &part_of["of"]), (&json!("record"), &json!(["board"])), "{part_of}");
    assert_eq!(card(&rig, &model).await["more"]["part_of"], json!(cart));
    // Taken, the four are its kinds, and a card is given one.
    kinds_asked(&rig, "take", &["feature", "task", "bug", "issue"]).await;
    let feature = self::kind(&rig, "Feature").await;
    let change = json!({ "fields": { "kind": feature } });
    let (status, changed) =
        rig.call(Method::PATCH, &format!("/api/board/items/{cart}"), Some(&rig.token), Some(change)).await;
    assert_eq!((status, &changed["more"]["kind"]), (StatusCode::OK, &json!(feature)), "{changed}");
}

#[tokio::test]
async fn a_card_part_of_another_is_among_its_parts_which_say_how_many_are_done() {
    let rig = Rig::new().await;
    board(&rig).await;
    let cart = add(&rig, "A cart", json!({})).await;
    let model = add(&rig, "The cart's model", json!({ "part_of": cart })).await;
    let page = add(&rig, "The cart's page", json!({ "part_of": cart, "after": [model] })).await;
    let parts = rig.read(&format!("/api/board/items/{cart}/parts")).await;
    assert_eq!(
        (&parts["parent"], &parts["done"], &parts["finished"]),
        (&Value::Null, &json!(0), &json!("done")),
        "{parts}"
    );
    let ids: Vec<&str> =
        parts["parts"].as_array().unwrap().iter().map(|one| one["id"].as_str().unwrap()).collect();
    assert_eq!(ids, [model.as_str(), page.as_str()]);
    move_card(&rig, &model, "done", None).await;
    let parts = rig.read(&format!("/api/board/items/{cart}/parts")).await;
    assert_eq!(parts["done"], 1, "{parts}");
    let child = rig.read(&format!("/api/board/items/{page}/parts")).await;
    assert_eq!(
        (&child["parent"]["id"], &child["parent"]["title"]),
        (&json!(cart), &json!("A cart")),
        "{child}"
    );
    assert_eq!(child["parts"], json!([]));

    // What it is part of is a card of its board, and nothing else.
    let change = json!({ "fields": { "part_of": "shop-99" } });
    let (status, refused) =
        rig.call(Method::PATCH, &format!("/api/board/items/{page}"), Some(&rig.token), Some(change)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    // A change of it is a line of the card's history, by what each card is called, written as the keeper of
    // histories hears of it.
    let mut written = rig.follow("collection.history");
    let change = json!({ "fields": { "part_of": model } });
    let (status, _) =
        rig.call(Method::PATCH, &format!("/api/board/items/{page}"), Some(&rig.token), Some(change)).await;
    assert_eq!(status, StatusCode::OK);
    let said = |line: &str| line.contains("A cart") && line.contains("The cart's model");
    crate::soon("the change to be a line of the card's history", async {
        loop {
            let history = rig.read(&format!("/api/records/{page}/history")).await;
            let lines: Vec<String> = history["history"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|one| one["said"].as_str().map(str::to_string))
                .collect();
            if lines.iter().any(|line| said(line)) {
                return;
            }
            written.next().await.unwrap();
        }
    })
    .await;
}

#[tokio::test]
async fn a_board_view_is_held_to_a_kind_and_gathered_by_the_card_its_cards_are_part_of() {
    let rig = Rig::new().await;
    board(&rig).await;
    let (feature, bug) = (kind(&rig, "Feature").await, kind(&rig, "Bug").await);
    let cart = add(&rig, "A cart", json!({ "kind": feature })).await;
    let model = add(&rig, "The cart's model", json!({ "part_of": cart })).await;
    let fix = add(&rig, "A fix", json!({ "kind": bug, "part_of": cart })).await;
    add(&rig, "Alone", json!({})).await;
    let view = json!({ "name": "lanes", "kind": "board", "by": "status", "group": "part_of", "only": { "kind": [bug] } });
    let saved = rig.send("/api/collections/shop/board/views", view).await;
    let lanes =
        saved["views"].as_array().unwrap().iter().find(|one| one["name"] == "lanes").cloned().unwrap();
    assert_eq!((&lanes["group"], &lanes["only"]), (&json!("part_of"), &json!({ "kind": [bug] })), "{saved}");
    let rows = rig.read("/api/collections/shop/board/rows?view=lanes").await;
    let ids: Vec<&str> =
        rows["rows"].as_array().unwrap().iter().map(|one| one["id"].as_str().unwrap()).collect();
    assert_eq!(ids, [fix.as_str()], "{rows}");
    // Gathered by what they are part of, and held to nothing: a band for the cart, and one for what is part of nothing.
    let all = json!({ "name": "parents", "kind": "board", "by": "status", "group": "part_of" });
    rig.send("/api/collections/shop/board/views", all).await;
    let counted = rig.read("/api/collections/shop/board/rows/counted?view=parents").await;
    let bands = counted["bands"].as_array().unwrap_or_else(|| panic!("{counted}"));
    let of = |key: &str| bands.iter().find(|one| one["key"] == key).map(|one| one["count"].clone());
    assert_eq!((of(&cart), of("")), (Some(json!(2)), Some(json!(2))), "{counted}");
    let _ = model;
}

#[tokio::test]
async fn a_projects_features_become_cards_of_kind_feature_with_their_cards_part_of_them_and_what_planned_them_stops()
 {
    let mut rig = Rig::new().await;
    board(&rig).await;
    // What `std/features` left: its table, kept by its instance, and an instance of `std/feature` for each feature.
    let features = crate::retired::before(&rig, "features", "").await;
    let feature = |title: &str, status: &str, more: Value| {
        let mut fields = json!({ "title": title, "status": status, "body": format!("What {title} is.") });
        for (name, value) in more.as_object().unwrap() {
            fields[name] = value.clone();
        }
        json!({ "fields": fields })
    };
    let shelf = add(&rig, "Put the shelf up", json!({})).await;
    let cart = rig
        .send(
            "/api/collections/shop/features/records",
            feature(
                "A cart",
                "planned",
                json!({ "plan": "Model first, then the page.", "gathers": [shelf] }),
            ),
        )
        .await;
    let cart = cart["id"].as_str().unwrap().to_string();
    let wrap =
        rig.send("/api/collections/shop/features/records", feature("Gift wrapping", "done", json!({}))).await;
    let wrap = wrap["id"].as_str().unwrap().to_string();
    let model = add(&rig, "The cart's model", json!({})).await;
    let paper = add(&rig, "Buy paper", json!({})).await;
    let (planning, wrapping) = (
        crate::retired::before(&rig, "feature-cart", &cart).await,
        crate::retired::before(&rig, "feature-wrap", &wrap).await,
    );
    // As a plan accepted by an earlier version left them: its cards say the feature's id, and what ran features
    // is named as it was.
    let named = [
        (features.as_str(), "std/features@5"),
        (planning.as_str(), "std/feature@7"),
        (wrapping.as_str(), "std/feature@7"),
    ];
    as_before_kinds(&mut rig, &[(model.as_str(), cart.as_str()), (paper.as_str(), wrap.as_str())], &named)
        .await;

    let items = rig.read("/api/board/shop").await["items"].as_array().unwrap().clone();
    let made = |title: &str| {
        items.iter().find(|one| one["title"] == title).cloned().unwrap_or_else(|| panic!("no card {title}"))
    };
    let (cart_card, wrap_card) = (made("A cart"), made("Gift wrapping"));
    assert_eq!((&cart_card["status"], &wrap_card["status"]), (&json!("backlog"), &json!("done")));
    assert_eq!(cart_card["body"], "What A cart is.");
    // Its kind is Feature, which the board was given for it, and the other three are offered.
    let feature_kind = kind(&rig, "Feature").await;
    assert_eq!(cart_card["more"]["kind"], json!(feature_kind), "{cart_card}");
    assert_eq!(kinds(&rig).await.1, ["Task", "Bug", "Issue"].map(str::to_string).to_vec());
    let cart_id = cart_card["id"].as_str().unwrap();
    for part in [&model, &shelf] {
        assert_eq!(card(&rig, part).await["more"]["part_of"], json!(cart_id));
    }
    assert_eq!(card(&rig, &paper).await["more"]["part_of"], wrap_card["id"]);
    let parts = rig.read(&format!("/api/board/items/{cart_id}/parts")).await;
    assert_eq!(parts["parts"].as_array().unwrap().len(), 2, "{parts}");
    // It says what it was carried from, with its plan, in a line the keeper of histories writes as it reads the
    // journal, after the start that carried it.
    let carried = format!("the feature `{cart}`");
    rig.event("collection.history", |event| {
        event.data["record"] == cart_id
            && event.data["said"].as_str().is_some_and(|said| said.contains(&carried))
    })
    .await;
    let history = rig.read(&format!("/api/records/{cart_id}/history")).await;
    let said: Vec<&str> =
        history["history"].as_array().unwrap().iter().filter_map(|one| one["said"].as_str()).collect();
    assert!(
        said.iter()
            .any(|line| line.contains(&format!("the feature `{cart}`")) && line.contains("Model first")),
        "{said:?}"
    );
    // What ran features runs no more.
    let alive = rig.read("/api/processes?project=shop&live=false").await;
    let features: Vec<&Value> = alive["instances"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| {
            one["blueprint"]
                .as_str()
                .is_some_and(|name| name.starts_with("std/feature@") || name.starts_with("std/features@"))
        })
        .collect();
    assert_eq!(features.len(), 3, "{features:?}");
    assert!(features.iter().all(|one| one["status"] == "stopped"), "{features:?}");
    let live = rig.read("/api/processes?project=shop&live=true").await;
    assert!(!live.to_string().contains("std/feature"), "{live}");
    // Started again, nothing is carried twice.
    rig.restart().await;
    let again = rig.read("/api/board/shop").await["items"].as_array().unwrap().len();
    assert_eq!(again, items.len());
}

/// The description of each of the board's kinds, by title, where it has one.
async fn described(rig: &Rig) -> Vec<(String, Option<String>)> {
    let read = rig.read("/api/board/shop/kinds").await;
    read["kinds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            let title = one["data"]["title"].as_str().unwrap().to_string();
            (title, one["data"]["description"].as_str().map(str::to_string))
        })
        .collect()
}

#[tokio::test]
async fn a_new_boards_kinds_each_say_what_they_are_for_and_a_kind_is_added_with_a_description() {
    let rig = Rig::new().await;
    board(&rig).await;
    let said = |title: &str, description: &str| (title.to_string(), Some(description.to_string()));
    assert_eq!(
        described(&rig).await,
        [
            said("Feature", "A new capability or request"),
            said("Task", "A specific piece of work"),
            said("Bug", "Something isn't working"),
            said("Issue", "A problem or question to look into"),
        ]
    );
    let field = field(&rig, "kinds", "description").await.expect("a kind has a description");
    assert_eq!(field["kind"], "text", "{field}");
    let body = json!({ "add": "Epic", "description": "A large body of work", "colour": "rose" });
    let added = rig.send("/api/board/shop/kinds", body).await;
    assert_eq!(added["added"][0]["data"]["description"], "A large body of work", "{added}");
    assert_eq!(described(&rig).await[4], said("Epic", "A large body of work"));
}

#[tokio::test]
async fn kinds_made_before_descriptions_are_given_the_field_and_those_that_ship_their_description_once() {
    let mut rig = Rig::new().await;
    board(&rig).await;
    rig.send("/api/board/shop/kinds", json!({ "add": "Spike" })).await;
    let bug = kind(&rig, "Bug").await;
    let renamed = json!({ "fields": { "title": "Defect" } });
    rig.call(Method::PATCH, &format!("/api/records/{bug}"), Some(&rig.token), Some(renamed)).await;
    // As a version before descriptions left it: no such field, and no row saying one.
    let file = rig.kept_in("shop");
    rig.stop().await;
    let db = rusqlite::Connection::open(&file).unwrap();
    let read = "SELECT fields FROM collections WHERE project = 'shop' AND name = 'kinds'";
    let fields: String = db.query_row(read, [], |row| row.get(0)).unwrap();
    let mut fields: Vec<Value> = serde_json::from_str(&fields).unwrap();
    fields.retain(|field| field["name"] != "description");
    let write = "UPDATE collections SET fields = ?1 WHERE project = 'shop' AND name = 'kinds'";
    db.execute(write, [serde_json::to_string(&fields).unwrap()]).unwrap();
    let rows = "UPDATE records SET data = json_remove(data, '$.description') WHERE collection = 'kinds'";
    db.execute(rows, []).unwrap();
    drop(db);
    rig.start().await;

    // Each that ships is described as it ships, whatever it is called now; one of the board's own is not.
    assert!(field(&rig, "kinds", "description").await.is_some());
    let said = |title: &str, description: Option<&str>| (title.to_string(), description.map(str::to_string));
    assert_eq!(
        described(&rig).await,
        [
            said("Feature", Some("A new capability or request")),
            said("Task", Some("A specific piece of work")),
            said("Defect", Some("Something isn't working")),
            said("Issue", Some("A problem or question to look into")),
            said("Spike", None),
        ]
    );
    // Once: a description taken away stays so across a start.
    let task = kind(&rig, "Task").await;
    let cleared = json!({ "fields": { "description": null } });
    rig.call(Method::PATCH, &format!("/api/records/{task}"), Some(&rig.token), Some(cleared)).await;
    rig.restart().await;
    assert_eq!(described(&rig).await[1], said("Task", None));
}
