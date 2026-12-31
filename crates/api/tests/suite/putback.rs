//! A card sent back as often as it may be waits for a person, and an agent
//! has it worked no more often by moving it (card 1992).
//!
//! How often a card is sent back was asked only where a review of it is
//! asked for, so an agent that leads a fleet's cards and answered each
//! report by putting the card back had it worked again with no end, though
//! each time its owner was told that it was left for them. What is decided
//! is `kernel::putback`'s, with its own cases, and the board's
//! (`studio/tests/suite/putback.rs`): these are fleets at work, by the moves
//! a person and an agent ask the daemon for.

use std::path::{Path, PathBuf};

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, card, given, shop};
use crate::lanes::{move_card, moved};
use crate::merging::{chain, stage, work};
use crate::outsideworkers::joined;
use crate::tells::lines;

const WORKER: &str = "shop-worker-1";

/// A shop whose worker changes a file and says so, or says what [`says`]
/// has it say in place of that, and keeps where its own key is; and whose
/// reviewers, `reviewers` of them, send back whatever they look at while
/// [`says`] has them. A card is sent back `rounds` times at most.
async fn play(rounds: u64, reviewers: u64) -> (Rig, PathBuf) {
    let mut at = None;
    let rig = Rig::with("api-putback", |config, dir| {
        let file = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let (key_at, key) = (file("key-at"), format!("%{}%", brand::env_var("TOKEN_FILE")));
        let says = file(&format!("says-%{}%", brand::env_var("SLOT")));
        let works = ["swallow", "write", &key_at, &key, "append", "CHANGES.md", "changed", "says", &says];
        let works = [&works[..], &["say", "I changed a file."]].concat();
        let looks = ["swallow", "held", &file("hold"), "critic", "says", &says];
        let looks =
            [&looks[..], &["say", "It does what the card asks.", "say", "DECISION: approve"]].concat();
        config.adapters.push(("writer".into(), crate::standin::argv(&works)));
        config.adapters.push(("critic".into(), crate::standin::argv(&looks)));
        at = Some(dir.to_path_buf());
    })
    .await;
    let rig = Rig::owned(rig).await;
    shop(&rig, json!({ "rounds": rounds, "reviewers": reviewers })).await;
    rig.event("record.created", |event| event.data["collection"] == "tells").await;
    (rig, at.unwrap())
}

/// Has an agent end every turn from now on with these words.
fn says(at: &Path, agent: &str, words: &str, decision: &str) {
    crate::fleets::says(at, agent, words, decision);
}

/// Has it do again what it does where nothing else is said.
fn says_nothing(at: &Path, agent: &str) {
    std::fs::remove_file(at.join(format!("says-{agent}"))).unwrap();
}

/// The key of the worker, which the factory started: its own.
fn worker_key(at: &Path) -> String {
    let file = std::fs::read_to_string(at.join("key-at")).unwrap();
    std::fs::read_to_string(file.trim()).unwrap().trim().to_string()
}

/// Asks for a change of a card as `token`: why it is refused, where it is.
async fn asks(rig: &Rig, token: &str, id: &str, body: Value) -> Result<(), String> {
    let path = format!("/api/board/items/{id}");
    let (status, said) = rig.call(Method::PATCH, &path, Some(token), Some(body)).await;
    match status {
        StatusCode::OK => Ok(()),
        StatusCode::FORBIDDEN => Err(said.to_string()),
        _ => panic!("{status}: {said}"),
    }
}

async fn puts(rig: &Rig, token: &str, id: &str, column: &str) -> Result<(), String> {
    asks(rig, token, id, json!({ "status": column })).await
}

/// What an agent is told of a card sent back so often that asks for it in `column`.
fn held(id: &str, times: &str, column: &str, give: u64) -> String {
    format!(
        "{id} was sent back {times}, which is as often as Review allows: it waits for a person. Say on the card \
         what you would have done. A person has it worked again with `{} board move {id} {column} --give {give}`.",
        brand::CLI
    )
}

/// Waits until the card is said to be left after `after`: where the journal had got to then.
async fn left(rig: &Rig, id: &str, after: u64) -> u64 {
    let its = id.to_string();
    rig.event("card.left", move |event| event.seq > after && event.data["card"] == its.as_str()).await.seq
}

/// How often a card was said to be left.
async fn times_left(rig: &Rig, id: &str) -> usize {
    let all = journal::EventQuery { topics: "card.left".into(), limit: 1_000, ..Default::default() };
    rig.said(all).await.iter().filter(|event| event.data["card"] == id).count()
}

/// A card worked, sent back by the agent `lead` straight to be worked, and
/// left as it was worked again: out of rounds, where a card has one.
async fn out_of_rounds(rig: &Rig, lead: &str, title: &str) -> String {
    let id = add(rig, title, &[]).await;
    let before = rig.mark();
    move_card(rig, &id, "ready", None).await;
    let first = moved(rig, &id, "review", before).await;
    puts(rig, lead, &id, "doing").await.unwrap();
    let second = moved(rig, &id, "review", first).await;
    left(rig, &id, second).await;
    id
}

#[tokio::test]
async fn a_lead_that_answers_each_report_by_putting_its_card_back_has_it_worked_as_often_as_its_stage_says_and_no_more()
 {
    // As it was recorded: nobody reviews, two rounds, and the lead moves the card twice with no wait between.
    let (rig, _) = play(2, 0).await;
    let lead = joined(&rig, "lead").await;
    let id = add(&rig, "Add a cart", &[]).await;
    let mut at = rig.mark();
    move_card(&rig, &id, "ready", None).await;
    for turn in 1..=2 {
        at = moved(&rig, &id, "review", at).await;
        puts(&rig, &lead, &id, "draft").await.unwrap();
        puts(&rig, &lead, &id, "ready").await.unwrap_or_else(|why| panic!("turn {turn}: {why}"));
    }
    at = moved(&rig, &id, "review", at).await;
    let was_left = left(&rig, &id, at).await;
    crate::tells::heard(&rig, "on.left", was_left).await;
    puts(&rig, &lead, &id, "draft").await.unwrap();
    let refused = puts(&rig, &lead, &id, "ready").await.expect_err("it is worked again with no end");
    assert!(refused.contains(&held(&id, "2 times", "ready", 2)), "{refused}");

    assert_eq!(given(&rig, WORKER).await.len(), 3);
    assert_eq!(times_left(&rig, &id).await, 1);
    let told = lines(&rig, &rig.token, "left").await;
    assert_eq!(told.iter().map(|(_, count)| *count).collect::<Vec<_>>(), [1], "{told:?}");
    assert_eq!(card(&rig, &id).await["status"], "draft");
}

#[tokio::test]
async fn an_agent_from_outside_or_one_of_the_factorys_puts_a_card_out_of_rounds_aside_passes_or_closes_it_and_does_no_more()
 {
    let (rig, at) = play(1, 0).await;
    let outside = joined(&rig, "scout").await;
    let id = out_of_rounds(&rig, &outside, "Add a cart").await;
    let own = worker_key(&at);
    for token in [&outside, &own] {
        for column in ["ready", "doing"] {
            // Asked with a change in one request, none of it is written.
            let both = json!({ "status": column, "title": "Changed" });
            let refused = asks(&rig, token, &id, both).await.expect_err("out of rounds");
            assert!(refused.contains(&held(&id, "once", column, 1)), "{refused}");
        }
    }
    let as_it_was = card(&rig, &id).await;
    assert_eq!((&as_it_was["title"], &as_it_was["status"]), (&json!("Add a cart"), &json!("review")));

    // Put aside, it is worked and looked at again by neither; and either closes it from there.
    puts(&rig, &own, &id, "draft").await.unwrap();
    for token in [&outside, &own] {
        for column in ["ready", "doing", "review"] {
            puts(&rig, token, &id, column).await.expect_err("out of rounds");
        }
    }
    puts(&rig, &outside, &id, "done").await.unwrap();
    // Another is passed from where it is.
    let other = out_of_rounds(&rig, &outside, "Add a till").await;
    puts(&rig, &own, &other, "done").await.unwrap();
    assert_eq!(given(&rig, WORKER).await.len(), 4, "each worked twice");
}

#[tokio::test]
async fn a_card_a_person_gives_one_more_round_is_worked_and_looked_at_once_more_and_then_held_again() {
    let (rig, at) = play(1, 1).await;
    says(&at, "shop-reviewer-1", "The total is wrong.", "send_back");
    let lead = joined(&rig, "lead").await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let first = left(&rig, &id, 0).await;
    assert_eq!((given(&rig, WORKER).await.len(), given(&rig, "shop-reviewer-1").await.len()), (2, 1));
    // Its reviewer sent it back, by a stage's own move: the agent has none left either way.
    let refused = puts(&rig, &lead, &id, "ready").await.expect_err("out of rounds");
    assert!(refused.contains(&held(&id, "once", "ready", 1)), "{refused}");

    asks(&rig, &rig.token, &id, json!({ "status": "ready", "give": 1 })).await.unwrap();
    left(&rig, &id, first).await;
    assert_eq!((given(&rig, WORKER).await.len(), given(&rig, "shop-reviewer-1").await.len()), (4, 2));
    let refused = puts(&rig, &lead, &id, "ready").await.expect_err("out of rounds again");
    assert!(refused.contains("as Review allows with the 1 more it was given"), "{refused}");
}

#[tokio::test]
async fn a_card_in_the_last_round_it_may_have_whose_worker_asks_is_worked_on_once_an_agent_puts_it_back() {
    let (rig, at) = play(1, 1).await;
    let lead = joined(&rig, "lead").await;
    says(&at, "shop-reviewer-1", "The total is wrong.", "send_back");
    let id = add(&rig, "Add a cart", &[]).await;
    // The worker does its first turn and asks in the one after it was sent back.
    let hold = at.join("hold");
    crate::hold(&hold);
    let before = rig.mark();
    move_card(&rig, &id, "ready", None).await;
    let reviewed = moved(&rig, &id, "review", before).await;
    says(&at, WORKER, "Which total: with tax, or without?", "ask");
    crate::fleets::let_go(&hold).await;
    let back = moved(&rig, &id, "doing", reviewed).await;
    let its = id.clone();
    let asked = rig
        .event("card.asked", move |event| event.seq > back && event.data["card"] == its.as_str())
        .await
        .seq;
    crate::lanes::at_rest(&rig, asked).await;
    assert_eq!(
        card(&rig, &id).await["more"]["rounds"],
        json!(1),
        "as many as it may have, and nothing is wrong"
    );

    says_nothing(&at, WORKER);
    puts(&rig, &lead, &id, "ready").await.unwrap();
    let handed = moved(&rig, &id, "review", asked).await;
    left(&rig, &id, handed).await;
    assert_eq!(given(&rig, WORKER).await.len(), 3);
    assert_eq!(
        card(&rig, &id).await["more"]["rounds"],
        json!(1),
        "put back from where it is worked is no round"
    );
    puts(&rig, &lead, &id, "ready").await.expect_err("out of rounds");
}

#[tokio::test]
async fn a_card_whose_worker_is_blocked_is_put_back_by_an_agent_as_often_and_anew_once_a_person_moved_it_and_is_then_reviewed()
 {
    let (rig, at) = play(2, 1).await;
    let lead = joined(&rig, "lead").await;
    says(&at, WORKER, "The mill is not here.", "blocked");
    let id = add(&rig, "Add a mill", &[]).await;
    let mut blocked = rig.mark();
    move_card(&rig, &id, "ready", None).await;
    blocked = left(&rig, &id, blocked).await;
    crate::lanes::at_rest(&rig, blocked).await;
    // Straight, and by a way round.
    for way in [&["ready"][..], &["draft", "ready"]] {
        for column in way {
            puts(&rig, &lead, &id, column).await.unwrap();
        }
        blocked = left(&rig, &id, blocked).await;
        crate::lanes::at_rest(&rig, blocked).await;
    }
    let refused = puts(&rig, &lead, &id, "ready").await.expect_err("it is worked again with no end");
    let says_so = format!(
        "{id} was put back to be worked 2 times since a person last moved it or its work was last handed on, which \
         is as often as Review allows: it waits for a person."
    );
    assert!(refused.contains(&says_so), "{refused}");
    assert_eq!(given(&rig, WORKER).await.len(), 3);

    // Moved by a person it begins anew; and come to its first review, somebody is asked.
    move_card(&rig, &id, "ready", None).await;
    blocked = left(&rig, &id, blocked).await;
    crate::lanes::at_rest(&rig, blocked).await;
    says_nothing(&at, WORKER);
    puts(&rig, &lead, &id, "ready").await.unwrap();
    moved(&rig, &id, "done", blocked).await;
    assert_eq!(given(&rig, "shop-reviewer-1").await.len(), 1, "it was looked at, for the first time");
    assert_eq!(given(&rig, WORKER).await.len(), 5);
}

#[tokio::test]
async fn an_agent_changes_neither_how_often_a_card_was_sent_back_nor_anything_else_in_the_same_request() {
    let (rig, _) = play(1, 0).await;
    let lead = joined(&rig, "lead").await;
    let id = out_of_rounds(&rig, &lead, "Add a cart").await;
    for body in [json!({ "rounds": 0 }), json!({ "rounds": 0, "title": "Changed" })] {
        let refused = asks(&rig, &lead, &id, body).await.expect_err("the board counts it");
        assert!(refused.contains(&format!("`rounds` of {id} is how often it was sent back")), "{refused}");
    }
    let as_it_was = card(&rig, &id).await;
    assert_eq!((&as_it_was["title"], &as_it_was["more"]["rounds"]), (&json!("Add a cart"), &json!(1)));
    // A title alone is an agent's to change, and the count a person's: it then goes round again.
    asks(&rig, &lead, &id, json!({ "title": "Add a basket" })).await.unwrap();
    asks(&rig, &rig.token, &id, json!({ "rounds": 0 })).await.unwrap();
    puts(&rig, &lead, &id, "ready").await.unwrap();
}

#[tokio::test]
async fn a_card_put_aside_as_the_daemon_stopped_is_held_once_it_is_started_again() {
    let (mut rig, _) = play(1, 0).await;
    let lead = joined(&rig, "lead").await;
    let id = out_of_rounds(&rig, &lead, "Add a cart").await;
    let journal = rig.node().app.journal.clone();
    journal.shut_after(|event| event.topic == "board.item.moved" && event.data["to"] == "draft");
    // Stopped as the first of the two moves is written, before anything has heard it: it may never be answered.
    tokio::select! {
        _ = puts(&rig, &lead, &id, "draft") => {}
        () = journal.shut() => {}
    }
    rig.shut("as the card is put aside").await;
    rig.restart().await;
    assert_eq!(card(&rig, &id).await["status"], "draft");
    let refused = puts(&rig, &lead, &id, "ready").await.expect_err("out of rounds");
    assert!(refused.contains(&held(&id, "once", "ready", 2)), "{refused}");
    assert_eq!(given(&rig, WORKER).await.len(), 2);
}

#[tokio::test]
async fn a_project_with_a_board_and_no_fleet_refuses_an_agent_no_move() {
    let rig = Rig::owned(Rig::with("api-putback-plain", |_, _| {}).await).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let columns = json!(["draft", "ready", "doing", "review", "done"]);
    let board = json!({ "blueprint": "std/board", "project": "shop", "wait": true, "params": { "columns": columns } });
    let applied = rig.send("/api/apply", board).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let lead = joined(&rig, "lead").await;
    let id = add(&rig, "Add a cart", &[]).await;
    for round in 0..4 {
        for column in ["ready", "doing", "review", "draft"] {
            puts(&rig, &lead, &id, column)
                .await
                .unwrap_or_else(|why| panic!("round {round}, {column}: {why}"));
        }
    }
}

/// Stops the daemon, has the board and its cards be as 0.5.3 kept them, and starts it again as an upgrade does.
async fn upgraded(rig: &mut Rig) {
    let file = rig.kept_in("shop");
    rig.stop().await;
    {
        let db = rusqlite::Connection::open(&file).unwrap();
        let read = "SELECT fields FROM collections WHERE project = 'shop' AND name = 'board'";
        let fields: String = db.query_row(read, [], |row| row.get(0)).unwrap();
        let mut fields: Vec<Value> = serde_json::from_str(&fields).unwrap();
        let had = fields.len();
        fields.retain(|field| field["name"] != "put_back");
        assert_eq!(fields.len(), had - 1, "a board of today declares it");
        let write = "UPDATE collections SET fields = ?1 WHERE project = 'shop' AND name = 'board'";
        db.execute(write, [&serde_json::to_string(&fields).unwrap()]).unwrap();
        let cards = "UPDATE records SET data = json_remove(data, '$.put_back') WHERE project = 'shop' AND \
                     collection = 'board'";
        assert!(db.execute(cards, []).unwrap() > 0);
    }
    rig.start().await;
    rig.event("collection.grown", |event| event.data["name"] == "board").await;
}

#[tokio::test]
async fn a_card_out_of_rounds_before_an_upgrade_is_held_once_it_was_passed_too_and_a_person_moves_it() {
    let (mut rig, _) = play(2, 0).await;
    let lead = joined(&rig, "lead").await;
    // One in Review and one in Done, each sent back as often as it may be, by its row alone.
    let mut ids = Vec::new();
    for (title, column) in [("Add a cart", "review"), ("Add a till", "done")] {
        let id = add(&rig, title, &[]).await;
        move_card(&rig, &id, column, None).await;
        asks(&rig, &rig.token, &id, json!({ "rounds": 2 })).await.unwrap();
        ids.push(id);
    }
    upgraded(&mut rig).await;
    puts(&rig, &lead, &ids[0], "done").await.expect("an agent passes it");
    let mut let_by = Vec::new();
    for id in &ids {
        assert_eq!(card(&rig, id).await["status"], "done");
        match puts(&rig, &lead, id, "ready").await {
            Ok(()) => let_by.push(id),
            Err(refused) => assert!(refused.contains(&held(id, "2 times", "ready", 1)), "{refused}"),
        }
    }
    assert!(let_by.is_empty(), "an agent has {let_by:?} of {ids:?} worked again");
    for id in &ids {
        move_card(&rig, id, "ready", None).await;
    }
}

/// A shop whose cards are looked at in Review, once more at most, and then again in Ship, from where they are merged
/// by a train of one card whose gates wait at the hold given; or whose Review merges so itself.
async fn trains(from: &str, rounds: u64) -> (Rig, String, PathBuf) {
    let (rig, at) = crate::fleets::rig_told(|_| {}).await;
    let gate = at.join("hold-gates");
    crate::hold(&gate);
    let gates = crate::rerouted::held_gates(&gate);
    let merges =
        |rounds: u64| json!({ "merges": "std/merge-train", "size": 1, "gates": gates, "rounds": rounds });
    let (columns, stages) = match from {
        "ship" => (
            vec!["draft", "ready", "doing", "review", "ship", "done"],
            json!([
                work("review"),
                stage("review", "ship", json!({ "merge": false, "rounds": rounds })),
                stage("ship", "done", merges(9)),
            ]),
        ),
        _ => (
            vec!["draft", "ready", "doing", "review", "done"],
            json!([work("review"), stage("review", "done", merges(rounds))]),
        ),
    };
    chain(&rig, &columns, stages).await;
    let lead = joined(&rig, "lead").await;
    (rig, lead, gate)
}

/// Asks for a card to be routed to be worked again: why it is refused, where it is.
async fn routes_back(rig: &Rig, token: &str, id: &str) -> Result<(), String> {
    let path = format!("/api/board/items/{id}/route");
    let asked = json!({ "to": "ready", "why": "one thing more" });
    let (status, said) = rig.call(Method::POST, &path, Some(token), Some(asked)).await;
    match status {
        StatusCode::OK => {
            assert_eq!(said["came"], "held", "{said}");
            Ok(())
        }
        StatusCode::FORBIDDEN => Err(said.to_string()),
        _ => panic!("{status}: {said}"),
    }
}

/// Waits until the gates of a train begun after `after` run: where the journal had got to then.
async fn gated(rig: &Rig, after: u64) -> u64 {
    rig.event("step.started", move |event| event.seq > after && event.data["target"] == "shell").await.seq
}

async fn times_routed(rig: &Rig) -> usize {
    let all = journal::EventQuery { topics: "card.routed".into(), limit: 1_000, ..Default::default() };
    rig.said(all).await.len()
}

#[tokio::test]
async fn an_agent_routes_a_card_back_out_of_its_train_as_often_as_its_stage_says_and_no_more_and_a_person_still_does()
 {
    let (rig, lead, gate) = trains("ship", 1).await;
    let id = add(&rig, "Fix the till", &[]).await;
    let mut at = rig.mark();
    move_card(&rig, &id, "ready", None).await;
    let mut routed = 0;
    let refused = loop {
        at = gated(&rig, at).await;
        if let Err(refused) = routes_back(&rig, &lead, &id).await {
            break refused;
        }
        routed += 1;
        assert!(routed < 4, "it is worked again with no end");
        assert_eq!(times_routed(&rig).await, routed);
        assert_eq!(card(&rig, &id).await["status"], "ship", "not moved while its train's gates run");
        crate::let_go("the train's gates to be running", &gate).await;
        at = moved(&rig, &id, "ready", at).await;
    };
    assert_eq!(routed, 1);
    assert!(refused.contains(&held(&id, "once", "ready", 1)), "{refused}");
    assert_eq!(times_routed(&rig).await, 1, "a route refused says nothing");
    // By a person it goes, though it has no rounds left.
    routes_back(&rig, &rig.token, &id).await.expect("a person is refused nothing");
    assert_eq!(times_routed(&rig).await, 2);
    crate::let_go("the train's gates to be running", &gate).await;
    moved(&rig, &id, "ready", at).await;
}

#[tokio::test]
async fn a_card_an_agent_routes_back_is_counted_once_whether_its_train_lands_or_is_cancelled() {
    // Merged from a later column, and from the one it is looked over in.
    for from in ["ship", "review"] {
        let (rig, lead, gate) = trains(from, 2).await;
        let id = add(&rig, "Fix the till", &[]).await;
        let mut at = rig.mark();
        move_card(&rig, &id, "ready", None).await;
        at = gated(&rig, at).await;
        routes_back(&rig, &lead, &id).await.unwrap();
        crate::let_go("the train's gates to be running", &gate).await;
        at = moved(&rig, &id, "ready", at).await;

        at = gated(&rig, at).await;
        // Asked for twice before it is moved, it is sent back once.
        for _ in 0..2 {
            routes_back(&rig, &lead, &id).await.unwrap_or_else(|why| panic!("{from}: {why}"));
        }
        let path = format!("/api/board/shop/trains/{from}/cancel");
        rig.send(&path, json!({ "why": "the rule changed" })).await;
        at = moved(&rig, &id, "ready", at).await;

        // Twice is as often as it may be, and by a move of its own it is no different.
        moved(&rig, &id, "review", at).await;
        let refused = puts(&rig, &lead, &id, "ready").await.expect_err("out of rounds");
        assert!(refused.contains(&held(&id, "2 times", "ready", 1)), "{from}: {refused}");
    }
}

#[tokio::test]
async fn a_board_an_earlier_version_made_keeps_how_often_its_cards_are_put_back_once_the_daemon_starts() {
    let (mut rig, _) = play(1, 0).await;
    let lead = joined(&rig, "lead").await;
    let id = add(&rig, "Add a cart", &[]).await;
    upgraded(&mut rig).await;

    let before = rig.mark();
    move_card(&rig, &id, "ready", None).await;
    let first = moved(&rig, &id, "review", before).await;
    puts(&rig, &lead, &id, "draft").await.unwrap();
    puts(&rig, &lead, &id, "ready").await.unwrap();
    let second = moved(&rig, &id, "review", first).await;
    left(&rig, &id, second).await;
    puts(&rig, &lead, &id, "draft").await.unwrap();
    let refused = puts(&rig, &lead, &id, "ready").await.expect_err("out of rounds");
    assert!(refused.contains(&held(&id, "once", "ready", 2)), "{refused}");
}
