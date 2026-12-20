//! A board's hierarchy of card kinds (card 1032): which kinds a card of
//! each kind may be part of, each kind's `parents`. A board made now says
//! none, and lets any card be part of any other as before. Set by name, as
//! the hierarchy offered or by its settings file, it is held at every door
//! that changes what a card is part of or its kind, refused with the rule
//! named and nothing written; a card made before the rule is still moved.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::card;
use crate::lanes::move_card;

/// A `shop` project with a board, and an Epic beside the kinds that ship.
async fn board(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let board = json!({ "blueprint": "std/board", "project": "shop", "wait": true });
    assert_eq!(rig.send("/api/apply", board).await["finished"]["status"], "ok");
    rig.send("/api/board/shop/kinds", json!({ "add": "Epic" })).await;
}

/// The id of the board's kind called `title`.
async fn kind(rig: &Rig, title: &str) -> String {
    let read = rig.read("/api/board/shop/kinds").await;
    let found = read["kinds"].as_array().unwrap().iter().find(|one| one["data"]["title"] == title);
    found.unwrap_or_else(|| panic!("no kind {title}: {read}"))["id"].as_str().unwrap().to_string()
}

/// Adds a card of kind `of` (by title, or none), holding `fields` beside: what was answered.
async fn add(rig: &Rig, title: &str, of: Option<&str>, fields: Value) -> (StatusCode, Value) {
    let mut fields = fields;
    if let Some(of) = of {
        fields["kind"] = json!(kind(rig, of).await);
    }
    let card = json!({ "title": title, "body": "Work on the editing plan.", "fields": fields });
    rig.call(Method::POST, "/api/board/shop/items", Some(&rig.token), Some(card)).await
}

/// Adds a card that is let in: its id.
async fn added(rig: &Rig, title: &str, of: Option<&str>, fields: Value) -> String {
    let (status, added) = add(rig, title, of, fields).await;
    assert_eq!(status, StatusCode::OK, "{added}");
    added["id"].as_str().unwrap().to_string()
}

/// Changes card `id`'s `fields` through the board's door: what was answered.
async fn change(rig: &Rig, id: &str, fields: Value) -> (StatusCode, Value) {
    let change = json!({ "fields": fields });
    rig.call(Method::PATCH, &format!("/api/board/items/{id}"), Some(&rig.token), Some(change)).await
}

/// The sentence a refusal says.
fn why(refused: &Value) -> &str {
    refused["error"]["message"].as_str().unwrap_or_default()
}

/// Each kind's title with the titles of the kinds it may be part of, as the board says them.
async fn hierarchy(rig: &Rig) -> Vec<(String, Vec<String>)> {
    let read = rig.read("/api/board/shop/hierarchy").await;
    read["kinds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            let titles =
                one["titles"].as_array().unwrap().iter().map(|title| title.as_str().unwrap().to_string());
            (one["title"].as_str().unwrap().to_string(), titles.collect())
        })
        .collect()
}

/// Asks the board's hierarchy for `body`: what was answered.
async fn set(rig: &Rig, body: Value) -> (StatusCode, Value) {
    rig.call(Method::POST, "/api/board/shop/hierarchy", Some(&rig.token), Some(body)).await
}

#[tokio::test]
async fn a_board_made_now_has_no_hierarchy_and_lets_any_card_be_part_of_any_other_as_before() {
    let rig = Rig::new().await;
    board(&rig).await;
    let none: Vec<(String, Vec<String>)> =
        ["Feature", "Task", "Bug", "Issue", "Epic"].iter().map(|title| (title.to_string(), vec![])).collect();
    assert_eq!(hierarchy(&rig).await, none);
    let read = rig.read("/api/board/shop/hierarchy").await;
    assert_eq!(
        read["presets"],
        json!([{ "name": "tasks", "title": "Tasks under features, bugs and issues", "chosen": false }])
    );

    // A task part of an epic, a feature part of a task, a card of no kind part of a bug: all let in.
    let epic = added(&rig, "Launch", Some("Epic"), json!({})).await;
    let task = added(&rig, "Paint the door", Some("Task"), json!({ "part_of": epic })).await;
    added(&rig, "Checkout", Some("Feature"), json!({ "part_of": task })).await;
    let bug = added(&rig, "The till sticks", Some("Bug"), json!({})).await;
    added(&rig, "Oil it", None, json!({ "part_of": bug })).await;
    let (status, changed) = change(&rig, &epic, json!({ "kind": kind(&rig, "Issue").await })).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
}

#[tokio::test]
async fn the_hierarchy_offered_holds_every_door_that_changes_what_a_card_is_part_of_or_its_kind() {
    let rig = Rig::new().await;
    board(&rig).await;
    // Made before the rule: a task part of an epic.
    let epic = added(&rig, "Launch", Some("Epic"), json!({})).await;
    let before = added(&rig, "Print flyers", Some("Task"), json!({ "part_of": epic })).await;

    let (status, set) = set(&rig, json!({ "preset": "tasks" })).await;
    assert_eq!(status, StatusCode::OK, "{set}");
    assert_eq!(set["presets"][0]["chosen"], true, "{set}");
    let rules = hierarchy(&rig).await;
    let task = rules.iter().find(|(title, _)| title == "Task").unwrap();
    assert_eq!(task.1, ["Feature", "Bug", "Issue"]);
    assert!(
        rules.iter().filter(|(title, _)| title != "Task").all(|(_, parents)| parents.is_empty()),
        "{rules:?}"
    );

    // A task is let be part of a feature, and refused being part of an epic when added.
    let feature = added(&rig, "Checkout", Some("Feature"), json!({})).await;
    let task = added(&rig, "Paint the till", Some("Task"), json!({ "part_of": feature })).await;
    let (status, refused) = add(&rig, "Hang the sign", Some("Task"), json!({ "part_of": epic })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(
        why(&refused).contains(&format!(
            "cannot be part of {epic}: a card of type Task may be part of only a card of type Feature, Bug or Issue \
             (the board's hierarchy of card types), and {epic} is of type Epic. Make it part of one of those, or \
             change what Task may be part of in the board's settings"
        )),
        "{refused}"
    );

    // Changed: made part of the epic, refused with nothing written and nothing said.
    let mark = rig.mark();
    let (status, refused) = change(&rig, &task, json!({ "part_of": epic })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(why(&refused).starts_with(&format!("{task} cannot be part of {epic}: ")), "{refused}");
    assert_eq!(card(&rig, &task).await["more"]["part_of"], json!(feature));
    let said = rig.said(journal::EventQuery {
        topics: "board.item.updated".into(),
        after: mark,
        ..Default::default()
    });
    assert_eq!(said.await.len(), 0);

    // Made a feature, held to no rule, it may; a card of no kind under the epic too.
    let (status, changed) =
        change(&rig, &task, json!({ "kind": kind(&rig, "Feature").await, "part_of": epic })).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    added(&rig, "Oil the door", None, json!({ "part_of": epic })).await;
    // Made a task again under the epic, it is refused; under the feature, let in.
    let (status, refused) = change(&rig, &task, json!({ "kind": kind(&rig, "Task").await })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    let (status, changed) =
        change(&rig, &task, json!({ "kind": kind(&rig, "Task").await, "part_of": feature })).await;
    assert_eq!(status, StatusCode::OK, "{changed}");

    // The feature the task is part of may not be made an epic while the task is part of it.
    let (status, refused) = change(&rig, &feature, json!({ "kind": kind(&rig, "Epic").await })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(
        why(&refused).starts_with(&format!("{feature} cannot be of type Epic while {task} is part of it: ")),
        "{refused}"
    );
    let (status, changed) = change(&rig, &feature, json!({ "kind": kind(&rig, "Bug").await })).await;
    assert_eq!(status, StatusCode::OK, "{changed}");

    // The card made before the rule is moved and retitled as it stands, and refused only a change of what it is.
    move_card(&rig, &before, "doing", None).await;
    let retitled = json!({ "title": "Print more flyers" });
    let (status, changed) = rig
        .call(Method::PATCH, &format!("/api/board/items/{before}"), Some(&rig.token), Some(retitled))
        .await;
    assert_eq!(status, StatusCode::OK, "{changed}");

    // Back to no rule, and the task is let be part of the epic.
    let (status, _) = self::set(&rig, json!({ "preset": "none" })).await;
    assert_eq!(status, StatusCode::OK);
    let (status, changed) = change(&rig, &task, json!({ "part_of": epic })).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
}

#[tokio::test]
async fn the_hierarchy_is_set_kind_by_kind_by_name_and_the_boards_settings_file_says_it_by_titles() {
    let rig = Rig::new().await;
    board(&rig).await;
    let (status, set) =
        set(&rig, json!({ "parents": { "Task": ["Feature", "bug"], "feature": "Epic" } })).await;
    assert_eq!(status, StatusCode::OK, "{set}");
    let rules = hierarchy(&rig).await;
    assert!(rules.contains(&("Task".into(), vec!["Feature".into(), "Bug".into()])), "{rules:?}");
    assert!(rules.contains(&("Feature".into(), vec!["Epic".into()])), "{rules:?}");
    let (status, refused) = self::set(&rig, json!({ "parents": { "Task": ["Saga"] } })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(
        why(&refused).starts_with("`shop`'s board has no card type called Saga: add it first"),
        "{refused}"
    );

    // The board's file says each by its title, and a file applied changes the rule.
    rig.send("/api/projects/shop/settings/board/export", json!({})).await;
    let dir = std::path::PathBuf::from(rig.read("/api/projects/shop").await["path"].as_str().unwrap());
    let file = dir.join(brand::ID).join(settings::file::kind("board").unwrap().folder).join("shop.toml");
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.contains("parents = [\"Feature\", \"Bug\"]"), "{text}");
    assert!(text.contains("parents = [\"Epic\"]"), "{text}");
    let changed = text.replace("parents = [\"Feature\", \"Bug\"]", "parents = [\"Issue\"]");
    let apply = json!({ "text": changed, "over": true });
    let (status, applied) = rig
        .call(Method::POST, "/api/projects/shop/settings/board/apply", Some(&rig.token), Some(apply))
        .await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    let rules = hierarchy(&rig).await;
    assert!(rules.contains(&("Task".into(), vec!["Issue".into()])), "{rules:?}");
    let issue = added(&rig, "Why is it slow", Some("Issue"), json!({})).await;
    let feature = added(&rig, "Checkout", Some("Feature"), json!({})).await;
    added(&rig, "Measure it", Some("Task"), json!({ "part_of": issue })).await;
    let (status, refused) = add(&rig, "Paint it", Some("Task"), json!({ "part_of": feature })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    // A file naming a kind there is not is refused whole.
    let wrong = text.replace("parents = [\"Epic\"]", "parents = [\"Saga\"]");
    let apply = json!({ "text": wrong, "over": true });
    let (status, refused) = rig
        .call(Method::POST, "/api/projects/shop/settings/board/apply", Some(&rig.token), Some(apply))
        .await;
    assert_ne!(status, StatusCode::OK, "{refused}");
    assert!(hierarchy(&rig).await.contains(&("Feature".into(), vec!["Epic".into()])));
}

/// A usual new project, with the kind its Finish epics row names.
async fn editing(rig: &Rig) -> String {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": true })).await;
    rig.send("/api/board/shop/kinds", json!({ "add": "Epic" })).await;
    added(rig, "Editing", Some("Epic"), json!({})).await
}

async fn part(rig: &Rig, epic: &str, title: &str) -> String {
    added(rig, title, None, json!({ "part_of": epic })).await
}

#[tokio::test]
async fn only_the_last_part_finishes_an_epic_and_neither_an_added_nor_a_returned_part_reopens_it() {
    let rig = &Rig::new().await;
    let epic = editing(rig).await;
    let empty = added(rig, "Later", Some("Epic"), json!({})).await;
    let crop = part(rig, &epic, "Crop").await;
    let turn = part(rig, &epic, "Turn").await;
    move_card(rig, &crop, "done", None).await;
    assert_eq!(card(rig, &epic).await["status"], "backlog");
    move_card(rig, &turn, "done", None).await;
    assert_eq!(card(rig, &epic).await["status"], "done");
    assert_eq!(card(rig, &empty).await["status"], "backlog");
    crate::lanes::history(
        rig,
        &epic,
        "Shop conductor moved it from backlog to done, saying: all its parts are done",
    )
    .await;
    part(rig, &epic, "Scale").await;
    assert_eq!(card(rig, &epic).await["status"], "done");
    move_card(rig, &crop, "backlog", None).await;
    assert_eq!(card(rig, &epic).await["status"], "done");
    crate::lanes::history(
        rig,
        &epic,
        &format!("Shop conductor left it in done when its part {crop} came back from done"),
    )
    .await;
}

#[tokio::test]
async fn an_epic_moved_by_hand_or_with_the_rule_off_is_left_alone() {
    let rig = &Rig::new().await;
    let epic = editing(rig).await;
    let crop = part(rig, &epic, "Crop").await;
    move_card(rig, &epic, "doing", None).await;
    move_card(rig, &crop, "done", None).await;
    assert_eq!(card(rig, &epic).await["status"], "doing");
    crate::fleets::remove_row(rig, "segments", "Finish epics").await;
    let other = added(rig, "Printing", Some("Epic"), json!({})).await;
    let print = part(rig, &other, "Print").await;
    move_card(rig, &print, "done", None).await;
    assert_eq!(card(rig, &other).await["status"], "backlog");
}

#[tokio::test]
async fn a_stop_after_the_last_part_is_written_still_finishes_the_epic() {
    let mut rig = Rig::new().await;
    let epic = editing(&rig).await;
    let crop = part(&rig, &epic, "Crop").await;
    let journal = rig.node().app.journal.clone();
    let last = crop.clone();
    journal.shut_after(move |event| event.topic == "board.item.moved" && event.data["id"] == last);
    tokio::select! {
        () = move_card(&rig, &crop, "done", None) => {}
        () = journal.shut() => {}
    }
    rig.shut("the last part moved").await;
    rig.restart().await;
    crate::lanes::moved(&rig, &epic, "done", 0).await;
    assert_eq!(card(&rig, &epic).await["status"], "done");
}

#[tokio::test]
async fn a_card_waiting_on_an_epic_starts_as_its_last_part_finishes() {
    let (rig, _) = crate::fleets::rig().await;
    crate::fleets::shop(&rig, json!({})).await;
    crate::fleets::add_row(&rig, "segments", json!({"title":"Finish epics","finish_parts":"Epic"})).await;
    rig.send("/api/board/shop/kinds", json!({ "add": "Epic" })).await;
    let epic = added(&rig, "Editing", Some("Epic"), json!({})).await;
    let crop = part(&rig, &epic, "Crop").await;
    let share = crate::fleets::add(&rig, "Share", &[&epic]).await;
    move_card(&rig, &share, "ready", None).await;
    let waiting = share.clone();
    rig.event("card.waiting", move |event| event.data["card"] == waiting).await;
    move_card(&rig, &crop, "done", None).await;
    let finished = crate::lanes::moved(&rig, &epic, "done", 0).await;
    crate::lanes::moved(&rig, &share, "doing", finished).await;
}
