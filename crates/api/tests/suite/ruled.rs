//! A board's rules: the factory's bot takes a card from a column where
//! the rule says, gives it to the agent the rule says as its assignee
//! (said in the card's history as the bot's, by the rule), and the rule
//! may be paused, moved on by hand, or give its cards by their labels,
//! their members, to the agent given least, or as a person says. What
//! each rule is said as is `GET /api/board/{project}/rules`. Played with
//! the stand-ins of the fleet's suite.

use axum::http::Method;
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, card, change, given, rig, rig_told, shop};
use crate::lanes::{history, move_card, moved};

/// Gives a card to somebody, as its owner does on the board.
async fn give(rig: &Rig, id: &str, to: &str) {
    let path = format!("/api/board/items/{id}");
    let (status, answer) =
        rig.call(Method::PATCH, &path, Some(&rig.token), Some(json!({ "assignee": to }))).await;
    assert_eq!(status, axum::http::StatusCode::OK, "{answer}");
}

/// Waits for a card to say why it waits, and gives what it says.
async fn waits(rig: &Rig, id: &str) -> String {
    let card = id.to_string();
    let said = rig.event("card.waiting", move |event| event.data["card"] == card.as_str()).await;
    let what = said.data["what"].as_str().unwrap();
    what.strip_prefix("no work is being started here for now: ")
        .unwrap_or_else(|| panic!("{what}"))
        .to_string()
}

/// What the rules say of `column`.
async fn column(rig: &Rig, column: &str) -> Value {
    let rules = rig.read("/api/board/shop/rules").await;
    rules["columns"].as_array().unwrap().iter().find(|one| one["column"] == column).cloned().unwrap()
}

/// Two workers, each the writer, where nothing else is said.
fn two(more: Value) -> Value {
    let agents = json!([
        { "title": "worker", "role": "worker", "count": 2, "adapter": "writer" },
        { "title": "reviewer", "role": "reviewer", "count": 0, "adapter": "critic" },
    ]);
    let mut work = json!({
        "title": "work", "column": "ready", "does": "work", "role": "worker", "pass": "review",
        "asks_first": "channel",
    });
    work.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    let review = json!({ "title": "review", "column": "review", "does": "review", "role": "reviewer", "pass": "done" });
    json!({ "agents": agents, "stages": [work, review] })
}

#[tokio::test]
async fn a_card_the_rule_takes_is_given_to_a_worker_by_the_bot_and_its_history_says_so_by_the_rule() {
    let (rig, _) = rig().await;
    shop(&rig, json!({})).await;
    let id = add(&rig, "Lay the floor", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    moved(&rig, &id, "review", 0).await;
    assert_eq!(card(&rig, &id).await["assignee"], "agent:shop-worker-1");
    let line = "Shop conductor assigned it to shop-worker-1 · by the rule for Ready";
    history(&rig, &id, line).await;
    // Both lines are waited for: each is written by the keeper of histories as it reads the journal.
    let said = history(&rig, &id, "Shop conductor moved it from ready to doing").await;
    let at = |line: &str| said.iter().position(|one| one == line).unwrap();
    assert!(
        at(line) < at("Shop conductor moved it from ready to doing"),
        "given before it is taken: {said:?}"
    );
    // The turn it was told by is on that card.
    assert_eq!(given(&rig, "shop-worker-1").await.len(), 1);

    let rules = rig.read("/api/board/shop/rules").await;
    // In a project, the bot that does what its rules say is its conductor.
    assert_eq!(rules["bot"], "Shop conductor");
    let ready = column(&rig, "ready").await;
    assert_eq!(
        ready["rules"][0]["says"],
        "When a worker is free, Shop conductor moves the next card to Doing and gives it to a worker; on pass, to Review."
    );
    assert_eq!((&ready["rules"][0]["driven"], &ready["rules"][0]["gives"]), (&json!("bot"), &json!("role")));
    let doing = column(&rig, "doing").await;
    assert_eq!(doing["brings"][0], "Shop conductor brings cards here from Ready (0 at work, 1 worker free)");
}

#[tokio::test]
async fn a_paused_rule_takes_nothing_and_takes_what_waited_once_it_is_resumed() {
    let (rig, _) = rig().await;
    shop(&rig, json!({})).await;
    change(&rig, "stages", "work", json!({ "paused": true })).await;
    let id = add(&rig, "Lay the floor", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    assert_eq!(
        waits(&rig, &id).await,
        "the rule for Ready is paused, and no card is taken from here until it is resumed"
    );
    assert_eq!(card(&rig, &id).await["status"], "ready");
    let ready = column(&rig, "ready").await;
    assert_eq!(ready["marked"], true);
    assert_eq!(
        ready["rules"][0]["state"],
        "Paused: Shop conductor takes no card from Ready until the rule is resumed."
    );
    assert_eq!(ready["head"], "1 wait while it is paused");

    change(&rig, "stages", "work", json!({ "paused": false })).await;
    moved(&rig, &id, "review", 0).await;
    assert_eq!(card(&rig, &id).await["assignee"], "agent:shop-worker-1");
}

#[tokio::test]
async fn a_rule_a_person_drives_leaves_cards_to_be_moved_by_hand_and_works_one_they_move() {
    let (rig, _) = rig().await;
    shop(&rig, json!({})).await;
    change(&rig, "stages", "work", json!({ "driven": "person" })).await;
    let id = add(&rig, "Lay the floor", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    assert_eq!(
        waits(&rig, &id).await,
        "the rule for Ready is a person's, and a card is taken from here when somebody moves it on"
    );
    let ready = column(&rig, "ready").await;
    assert_eq!(
        ready["rules"][0]["says"],
        "A person moves cards from Ready to Doing; Shop conductor then gives each to a worker; on pass, to Review."
    );
    assert_eq!(ready["head"], "1 waits to be moved by hand");

    // Moved by hand, it is given and worked as one the bot took.
    move_card(&rig, &id, "doing", Some("This one first.")).await;
    moved(&rig, &id, "review", 0).await;
    assert_eq!(card(&rig, &id).await["assignee"], "agent:shop-worker-1");
    history(&rig, &id, "Shop conductor assigned it to shop-worker-1 · by the rule for Ready").await;
    assert!(given(&rig, "shop-worker-1").await[0].contains("This one first."));
}

#[tokio::test]
async fn a_card_given_to_a_person_is_left_for_them_and_one_given_to_an_agent_goes_to_that_agent() {
    let (rig, _) = rig().await;
    shop(&rig, two(json!({}))).await;
    let theirs = add(&rig, "Paint the door", &[]).await;
    give(&rig, &theirs, "user:somebody").await;
    move_card(&rig, &theirs, "ready", None).await;
    assert_eq!(waits(&rig, &theirs).await, "it is given to a person, whose it is to move on");
    assert_eq!(column(&rig, "ready").await["head"], "1 held for people");

    let named = add(&rig, "Lay the floor", &[]).await;
    give(&rig, &named, "agent:shop-worker-2").await;
    move_card(&rig, &named, "ready", None).await;
    moved(&rig, &named, "review", 0).await;
    assert_eq!(given(&rig, "shop-worker-2").await.len(), 1);
    assert!(given(&rig, "shop-worker-1").await.is_empty());
    let said = history(&rig, &named, "Shop conductor moved it from ready to doing").await;
    assert!(!said.iter().any(|one| one.contains("assigned it")), "nothing was given again: {said:?}");
    assert_eq!(card(&rig, &theirs).await["status"], "ready");

    // Given to an agent after all, the card held for a person is taken.
    give(&rig, &theirs, "agent:shop-worker-1").await;
    moved(&rig, &theirs, "review", 0).await;
}

#[tokio::test]
async fn a_rule_that_gives_by_labels_gives_a_card_to_whom_its_label_names() {
    let (rig, _) = rig().await;
    shop(&rig, two(json!({ "gives": "labels", "gives_to": ["ui=shop-worker-2"] }))).await;
    let id = rig
        .send("/api/board/shop/items", json!({ "title": "Fix the till's screen", "labels": ["ui"] }))
        .await;
    let id = id["id"].as_str().unwrap().to_string();
    move_card(&rig, &id, "ready", None).await;
    moved(&rig, &id, "review", 0).await;
    assert_eq!(card(&rig, &id).await["assignee"], "agent:shop-worker-2");
    history(&rig, &id, "Shop conductor assigned it to shop-worker-2 · by the rule for Ready").await;
}

#[tokio::test]
async fn a_rule_that_gives_by_members_gives_a_card_to_an_agent_on_it() {
    let (rig, _) = rig().await;
    shop(&rig, two(json!({ "gives": "members" }))).await;
    let id = add(&rig, "Lay the floor", &[]).await;
    rig.send(&format!("/api/board/items/{id}/members"), json!({ "who": "shop-worker-2", "set": {} })).await;
    move_card(&rig, &id, "ready", None).await;
    moved(&rig, &id, "review", 0).await;
    assert_eq!(card(&rig, &id).await["assignee"], "agent:shop-worker-2");
}

#[tokio::test]
async fn a_rule_that_gives_to_the_least_given_passes_over_the_one_given_most() {
    let (rig, _) = rig().await;
    shop(&rig, two(json!({ "gives": "least" }))).await;
    let first = add(&rig, "Lay the floor", &[]).await;
    move_card(&rig, &first, "ready", None).await;
    moved(&rig, &first, "review", 0).await;
    let second = add(&rig, "Put the shelves up", &[]).await;
    move_card(&rig, &second, "ready", None).await;
    moved(&rig, &second, "review", 0).await;
    let (one, other) =
        (card(&rig, &first).await["assignee"].clone(), card(&rig, &second).await["assignee"].clone());
    assert_ne!(one, other, "both free, the second goes to the one not given the first");
}

#[tokio::test]
async fn a_rule_that_leaves_who_to_a_person_takes_a_card_once_somebody_gives_it_to_an_agent() {
    let (rig, _) = rig().await;
    shop(&rig, two(json!({ "gives": "person" }))).await;
    let id = add(&rig, "Lay the floor", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    assert_eq!(
        waits(&rig, &id).await,
        "the rule for Ready leaves who works a card to a person, and it is taken once it is given to an agent"
    );
    assert_eq!(column(&rig, "ready").await["head"], "1 to be given to an agent");
    give(&rig, &id, "agent:shop-worker-2").await;
    moved(&rig, &id, "review", 0).await;
    assert_eq!(given(&rig, "shop-worker-2").await.len(), 1);
}

#[tokio::test]
async fn a_card_given_to_another_agent_while_its_agent_works_is_stopped_and_taken_up_by_the_new_one() {
    let mut hold = None;
    let (rig, _) = rig_told(|config| {
        let dir = config.data_dir.clone();
        let holds = dir.join("hold-work").to_string_lossy().into_owned();
        let name = format!("%{}%", brand::env_var("SLOT"));
        let slow =
            ["swallow", "held", &holds, &name, "append", "CHANGES.md", "changed", "say", "I changed a file."];
        config.adapters.push(("slow".into(), crate::standin::argv(&slow)));
        hold = Some(dir.join("hold-work"));
    })
    .await;
    let hold = hold.unwrap();
    crate::hold(&hold);
    let agents = json!([
        { "title": "worker", "role": "worker", "count": 2, "adapter": "slow" },
        { "title": "reviewer", "role": "reviewer", "count": 0, "adapter": "critic" },
    ]);
    shop(&rig, json!({ "agents": agents })).await;
    let id = add(&rig, "Lay the floor", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    rig.event("agent.turn.started", |event| event.data["slot"] == "shop-worker-1").await;

    let now = rig.mark();
    give(&rig, &id, "agent:shop-worker-2").await;
    rig.event("agent.turn.started", move |event| event.seq > now && event.data["slot"] == "shop-worker-2")
        .await;
    crate::let_go("a worker to be waiting", &hold).await;
    moved(&rig, &id, "review", 0).await;
    assert_eq!(card(&rig, &id).await["assignee"], "agent:shop-worker-2");
    let told = given(&rig, "shop-worker-2").await;
    assert!(told[0].contains("given to you while another agent was at it"), "{told:?}");
    let said = rig.read(&format!("/api/records/{id}/history")).await.to_string();
    assert!(!said.contains("its round failed"), "nothing is left for a person: {said}");
}

#[tokio::test]
async fn what_each_column_of_a_board_shows_is_kept_with_its_view_and_an_order_that_is_none_is_refused() {
    let (rig, _) = rig().await;
    shop(&rig, json!({})).await;
    let lanes = json!({ "ready": { "only": { "labels": ["ui"] }, "text": "till", "sort": "newest" }, "doing": { "sort": "due" } });
    let view = json!({ "name": "board", "kind": "board", "by": "status", "lanes": lanes });
    let saved = rig.send("/api/collections/shop/board/views", view).await;
    let board =
        saved["views"].as_array().unwrap().iter().find(|one| one["name"] == "board").cloned().unwrap();
    assert_eq!(board["lanes"], lanes, "{saved}");

    let wrong = json!({ "name": "board", "kind": "board", "by": "status", "lanes": { "ready": { "sort": "loudest" } } });
    let (status, said) =
        rig.call(Method::POST, "/api/collections/shop/board/views", Some(&rig.token), Some(wrong)).await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{said}");
    assert!(said.to_string().contains("sorts its column `ready` by `loudest`"), "{said}");
    let table = json!({ "name": "cards", "kind": "table", "lanes": { "ready": { "sort": "newest" } } });
    let (status, said) =
        rig.call(Method::POST, "/api/collections/shop/board/views", Some(&rig.token), Some(table)).await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{said}");
}

#[tokio::test]
async fn the_order_a_whole_board_shows_and_the_days_it_is_held_to_are_kept_with_its_view_and_an_order_that_is_none_is_refused()
 {
    let (rig, _) = rig().await;
    shop(&rig, json!({})).await;
    let view = json!({
        "name": "board", "kind": "board", "by": "status", "sort": "priority",
        "only": { "labels": ["ui"], "due": ["2026-12-01"] }, "lanes": { "ready": { "sort": "newest" } },
    });
    let saved = rig.send("/api/collections/shop/board/views", view).await;
    let board =
        saved["views"].as_array().unwrap().iter().find(|one| one["name"] == "board").cloned().unwrap();
    assert_eq!(board["sort"], "priority", "{saved}");
    assert_eq!(board["only"], json!({ "due": ["2026-12-01"], "labels": ["ui"] }), "{saved}");
    assert_eq!(board["lanes"], json!({ "ready": { "sort": "newest" } }), "{saved}");

    // As placed is the order nothing says, and is kept as nothing said.
    let placed = json!({ "name": "board", "kind": "board", "by": "status", "sort": "placed" });
    let saved = rig.send("/api/collections/shop/board/views", placed).await;
    let board =
        saved["views"].as_array().unwrap().iter().find(|one| one["name"] == "board").cloned().unwrap();
    assert!(board.get("sort").is_none(), "{saved}");

    let wrong = json!({ "name": "board", "kind": "board", "by": "status", "sort": "loudest" });
    let (status, said) =
        rig.call(Method::POST, "/api/collections/shop/board/views", Some(&rig.token), Some(wrong)).await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{said}");
    assert!(said.to_string().contains("sorts its records by `loudest`"), "{said}");
}

/// Writes a plan into the project, as an agent that plans writes it.
async fn write_plan(rig: &Rig, path: &str, tickets: Value) {
    let content = format!("What there is to do.\n\n```tickets\n{tickets}\n```\n");
    let (status, answer) = rig
        .call(
            Method::PUT,
            "/api/projects/shop/file",
            Some(&rig.token),
            Some(json!({ "path": path, "content": content })),
        )
        .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{answer}");
}

#[tokio::test]
async fn a_plans_tickets_carry_their_labels_kind_and_priority_and_a_rule_gives_its_cards_by_their_labels() {
    let (rig, _) = rig().await;
    shop(&rig, two(json!({ "gives": "labels", "gives_to": ["ui=shop-worker-2"] }))).await;
    let from = rig.mark();
    write_plan(
        &rig,
        "docs/plans/till.md",
        json!([
            { "title": "Fix the till's screen", "labels": ["ui", "till"], "kind": "bug", "priority": "High" },
            { "title": "Count the till", "after": [1] },
        ]),
    )
    .await;
    let added = rig
        .event("board.item.created", move |event| event.seq > from && event.data["title"] == "Count the till")
        .await;
    let counted = added.data["id"].as_str().unwrap().to_string();
    // What a card waits on is linked once every card of the plan is there, in a write after the one that adds it.
    let linking = counted.clone();
    rig.event("board.item.updated", move |event| event.seq > from && event.data["id"] == linking.as_str())
        .await;
    let board = rig.read("/api/board/shop").await;
    let screen =
        board["items"].as_array().unwrap().iter().find(|one| one["title"] == "Fix the till's screen");
    let screen = screen.unwrap_or_else(|| panic!("{board}"))["id"].as_str().unwrap().to_string();

    // The kind as the board calls it, by its row; the priority as the board words it.
    let bug = crate::fleets::row(&rig, "kinds", "Bug").await;
    let fixed = card(&rig, &screen).await;
    assert_eq!(fixed["labels"], json!(["ui", "till"]), "{fixed}");
    assert_eq!(
        (&fixed["more"]["kind"], &fixed["more"]["priority"]),
        (&json!(bug), &json!("high")),
        "{fixed}"
    );
    // A ticket that says none of them gives its card none, and waits as it said.
    let count = card(&rig, &counted).await;
    assert_eq!(count["labels"], json!([]), "{count}");
    assert_eq!(count["more"]["after"], json!([screen]), "{count}");

    // The rule that gives by labels gives the card to whom its label names.
    move_card(&rig, &screen, "ready", None).await;
    moved(&rig, &screen, "review", 0).await;
    assert_eq!(card(&rig, &screen).await["assignee"], "agent:shop-worker-2");

    // A plan whose ticket names a kind the board has not got adds no card,
    // and the channel is told why, with the kinds it has; the plan keeps its tickets.
    let from = rig.mark();
    write_plan(
        &rig,
        "docs/plans/door.md",
        json!([{ "title": "Paint the door", "kind": "chore-ish", "labels": "ui" }]),
    )
    .await;
    let told = rig
        .event("channel.message", move |event| {
            event.seq > from && event.data["body"].as_str().unwrap_or_default().contains("no card was added")
        })
        .await;
    let body = told.data["body"].as_str().unwrap();
    assert!(
        body.contains(
            "the kind of ticket 1, `chore-ish`, is none of the board's kinds (Feature, Task, Bug, Issue)"
        ),
        "{body}"
    );
    let board = rig.read("/api/board/shop").await;
    assert!(
        !board["items"].as_array().unwrap().iter().any(|one| one["title"] == "Paint the door"),
        "{board}"
    );
    let plan = rig.read("/api/projects/shop/file?path=docs/plans/door.md").await;
    assert!(plan.to_string().contains("```tickets"), "{plan}");
}
