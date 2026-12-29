//! The board's part says its own events, whoever began the board, and
//! nobody comes by a voice that way (proposed decision 0060, card 1806):
//! each way somebody could try is played here, and refused. That the board
//! does speak is played beside it ([`super::brief_board`]).

use super::brief_board::{EVENTS, begun, waiting};
use super::*;
use crate::fleets::{detailed, given};
use crate::lanes::move_card;
use crate::replaced::load_for;
use crate::simulation::rested;
use kernel::text::unversioned;

/// The live instance of `blueprint` in the shop that `wanted` says, by its id.
async fn instance(rig: &Rig, blueprint: &str, wanted: impl Fn(&Value) -> bool) -> String {
    let all = rig.read("/api/processes?project=shop&live=true&limit=500").await;
    let found = all["instances"].as_array().unwrap().iter().find(|one| {
        one["blueprint"].as_str().is_some_and(|name| unversioned(name) == blueprint) && wanted(one)
    });
    found.unwrap_or_else(|| panic!("no {blueprint}: {all}"))["id"].as_str().unwrap().to_string()
}

/// The board, and what looks after its cards.
async fn board(rig: &Rig) -> (String, String) {
    let board = instance(rig, "std/board", |_| true).await;
    let cards = instance(rig, "std/cards", |one| one["parent"] == board.as_str()).await;
    (board, cards)
}

/// Applies `blueprint` in the shop with `token` under a key of its own (`mine`), and waits: the instance.
async fn applied(rig: &Rig, token: &str, blueprint: &str) -> String {
    let asked = json!({
        "blueprint": blueprint, "project": "shop", "key": "mine", "params": { "project": "shop" }, "wait": true,
    });
    let (status, applied) = rig.call(Method::POST, "/api/apply", Some(token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    applied["instance"].as_str().unwrap().to_string()
}

/// Applies the instance `id` again with `token`, as `body` says.
async fn again(rig: &Rig, token: &str, id: &str, body: Value) {
    let path = format!("/api/processes/{id}/apply");
    let (status, applied) = rig.call(Method::POST, &path, Some(token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
}

/// Which of the board's events the instance `id` said after `mark`.
async fn said_by(rig: &Rig, id: &str, mark: u64) -> Vec<(String, Value)> {
    let query =
        journal::EventQuery { topics: EVENTS.join(","), after: mark, limit: 1000, ..Default::default() };
    let said = rig.said(query).await.into_iter();
    said.filter(|event| event.source.instance.as_deref() == Some(id))
        .map(|event| (event.topic, event.data))
        .collect()
}

/// Waits for a run of the instance `id` to fail after `mark`, as one that may not say `topic`.
async fn refused(rig: &Rig, id: &str, mark: u64, topic: &str) {
    let (mine, why) = (id.to_string(), format!("may not say `{topic}`"));
    rig.event("run.failed", move |event| {
        event.seq > mark
            && event.source.instance.as_deref() == Some(mine.as_str())
            && event.data.to_string().contains(&why)
    })
    .await;
}

/// What was [`told`] there of `card.finished` alone: a stage may ask of the card meanwhile, and be refused another.
async fn told_of_finishing(rig: &Rig, id: &str, mark: u64) -> Vec<String> {
    let mut told = told(rig, id, mark).await;
    told.retain(|one| one.contains("may not say `card.finished`"));
    told
}

/// What was said on the card `id` by the board's part, after `mark`.
async fn told(rig: &Rig, id: &str, mark: u64) -> Vec<String> {
    let query = journal::EventQuery { topics: "record.commented".into(), after: mark, ..Default::default() };
    let said = rig.said(query).await.into_iter().filter(|event| event.data["id"] == id);
    said.map(|event| event.data["body"].as_str().unwrap_or_default().to_string()).collect()
}

#[tokio::test]
async fn the_key_that_began_a_board_says_none_of_its_events_itself() {
    let (rig, _) = rig().await;
    let token = begun(&rig).await;
    rig.send("/api/projects", json!({ "name": "Other", "set_up": false })).await;
    for project in ["shop", "other"] {
        for topic in EVENTS {
            let said = json!({ "project": project, "card": format!("{project}-1"), "body": "Yes." });
            let path = format!("/api/emit/{topic}");
            let (status, reply) = rig.call(Method::POST, &path, Some(&token), Some(said)).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{topic} of {project}: {reply}");
        }
    }
}

#[tokio::test]
async fn the_boards_part_applied_by_hand_says_nothing_for_a_small_key() {
    let (rig, _) = rig().await;
    let token = begun(&rig).await;
    let first = detailed(&rig, "Lay the floor").await;
    let mine = applied(&rig, &token, "std/cards").await;
    rested(&rig).await;
    let mark = rig.mark();
    move_card(&rig, &first, "done", None).await;
    refused(&rig, &mine, mark, "card.finished").await;
    rested(&rig).await;
    assert_eq!(said_by(&rig, &mine, 0).await, []);
    // The board's own said it, once.
    let (_, cards) = board(&rig).await;
    let said = said_by(&rig, &cards, mark).await;
    assert_eq!(said.iter().filter(|(topic, _)| topic == "card.finished").count(), 1, "{said:?}");
}

/// A text of one's own that says what the board's part says as a card is moved.
const SPEAKS: &str = r#"
var meta = { name: "std/cards", takes_more: true, takes: [{ name: "project", kind: "text", default: "" }],
  hears: [{ name: "moved", on: "board.item.moved", where: { project: "${params.project}" } }], ends: ["on"],
  says: ["card.finished"] };
function next(view) {
  if (view.by !== "moved" || (view.done || []).length) return { end: "on" };
  return { do: [{ key: "said", do: "emit", must: true,
    with: { topic: "card.finished", card: view.heard.data.id, project: view.about.project, stage: "done" } }] };
}
"#;

#[tokio::test]
async fn a_blueprint_of_the_projects_own_called_as_the_boards_part_gets_no_voice() {
    let (rig, _) = rig().await;
    let token = begun(&rig).await;
    let first = detailed(&rig, "Lay the floor").await;
    // It declares all that the one that ships does. The board begun already keeps that one; begun anew under its
    // name, it is the project's own.
    load_for(&rig, "shop", SPEAKS).await;
    let mine = applied(&rig, &token, "std/cards").await;
    rested(&rig).await;
    let mark = rig.mark();
    move_card(&rig, &first, "done", None).await;
    refused(&rig, &mine, mark, "card.finished").await;
    rested(&rig).await;
    assert_eq!(said_by(&rig, &mine, 0).await, []);
}

#[tokio::test]
async fn what_ships_gets_no_voice_from_a_blueprint_of_the_projects_own_called_as_the_board() {
    let (rig, _) = rig().await;
    let token = begun(&rig).await;
    let first = detailed(&rig, "Lay the floor").await;
    let own = r#"
var meta = { name: "std/board", takes_more: true, ends: ["done"], starts: ["std/cards"] };
function next(view) {
  if ((view.done || []).some(function (one) { return one.key === "cards" && one.status !== "in hand"; })) return { end: "done" };
  return { do: [{ key: "cards", do: "start", must: true,
    with: { blueprint: "std/cards", as: "cards", with: { project: view.instance.project, done: "review" } } }] };
}
"#;
    load_for(&rig, "shop", own).await;
    let mine = applied(&rig, &token, "std/board").await;
    let cards = instance(&rig, "std/cards", |one| one["parent"] == mine.as_str()).await;
    rested(&rig).await;
    let now = rig.read(&format!("/api/processes/{cards}")).await;
    assert!(now.to_string().contains("\"done\":\"review\""), "it is what the own board told it: {now}");
    let mark = rig.mark();
    move_card(&rig, &first, "review", None).await;
    refused(&rig, &cards, mark, "card.finished").await;
    rested(&rig).await;
    assert_eq!(said_by(&rig, &cards, 0).await, []);
}

#[tokio::test]
async fn the_boards_part_says_nothing_of_another_projects_card() {
    let (rig, _) = rig().await;
    begun(&rig).await;
    rig.send("/api/projects", json!({ "name": "Other", "set_up": false })).await;
    rig.board("other").await;
    let body = json!({ "title": "Theirs", "body": "Another project's." });
    let theirs = rig.send("/api/board/other/items", body).await["id"].as_str().unwrap().to_string();
    let (_, cards) = board(&rig).await;
    rested(&rig).await;
    // Whoever may say it asks after the other project's card in this one's name.
    let mark = rig.mark();
    rig.send("/api/emit/after.asked", json!({ "project": "shop", "card": theirs })).await;
    refused(&rig, &cards, mark, "after.clear").await;
    rested(&rig).await;
    assert_eq!(said_by(&rig, &cards, mark).await, []);
    assert_eq!(told(&rig, &theirs, mark).await, Vec::<String>::new(), "and nothing is written on it");
}

#[tokio::test]
async fn the_boards_part_with_a_setting_a_small_key_changed_is_silent_says_so_on_the_card_and_speaks_once_the_board_is_applied()
 {
    let (rig, _) = rig().await;
    let token = begun(&rig).await;
    let (first, third) = waiting(&rig).await;
    let (id, cards) = board(&rig).await;
    // What the key tells it is the key's word: that a card nobody has begun is finished.
    again(&rig, &token, &cards, json!({ "params": { "done": "backlog" } })).await;
    rested(&rig).await;
    let mark = rig.mark();
    move_card(&rig, &first, "done", None).await;
    move_card(&rig, &first, "backlog", None).await;
    refused(&rig, &cards, mark, "card.finished").await;
    rested(&rig).await;
    assert_eq!(
        said_by(&rig, &cards, 0).await.iter().filter(|(topic, _)| topic == "card.finished").count(),
        0
    );
    assert_eq!(said_by(&rig, &cards, mark).await, []);
    // The card says what was refused and what mends it, and so does the one that waits on it.
    let mends = format!("`{} apply --process {id} --force`", brand::CLI);
    for card in [&first, &third] {
        let told = told_of_finishing(&rig, card, mark).await;
        assert_eq!(told.len(), 1, "{card}: {told:?}");
        assert!(told[0].contains(&mends), "{told:?}");
    }
    // Once, however often it is refused.
    let twice = rig.mark();
    move_card(&rig, &first, "done", None).await;
    move_card(&rig, &first, "backlog", None).await;
    refused(&rig, &cards, twice, "card.finished").await;
    rested(&rig).await;
    assert_eq!(told_of_finishing(&rig, &first, mark).await.len(), 1);
    assert!(given(&rig, "shop-worker-1").await.is_empty());

    // What it says to do is what mends it.
    let owner = rig.token.clone();
    again(&rig, &owner, &id, json!({ "force": true, "wait": true })).await;
    rested(&rig).await;
    move_card(&rig, &first, "done", None).await;
    let its = third.clone();
    rig.event("agent.turn.finished", move |event| event.data["card"] == its.as_str()).await;
}

#[cfg(unix)]
#[tokio::test]
async fn a_board_begun_before_the_upgrade_speaks_after_it_with_no_command_and_a_card_it_left_waiting_is_taken()
 {
    let (mut rig, _) = rig().await;
    begun(&rig).await;
    let (first, third) = waiting(&rig).await;
    // As the program before this one ran it: its version of the board's part, which nothing let speak. The mark of one
    // told by hand stands in for that program's want of the rule.
    rig.stop().await;
    let silent = "behaviour = 'std/cards@9', source = 'behaviour:std/cards@9', text = NULL, \
                  labels = json_set(labels, '$._by_hand', 'before')";
    assert_eq!(crate::upgraded::left_as(&rig, "cards", silent), 1);
    rig.start().await;
    rested(&rig).await;
    let (_, cards) = board(&rig).await;
    let mark = rig.mark();
    move_card(&rig, &first, "done", None).await;
    refused(&rig, &cards, mark, "card.finished").await;
    rested(&rig).await;
    assert_eq!(said_by(&rig, &cards, mark).await, []);
    assert!(given(&rig, "shop-worker-1").await.is_empty(), "the card that waited was left waiting");

    // The upgrade: the same rows, and a program that has the rule. Nobody does anything.
    rig.stop().await;
    let as_it_was = "labels = json_remove(labels, '$._by_hand')";
    assert_eq!(crate::upgraded::left_as(&rig, "cards", as_it_was), 1);
    let mark = rig.mark();
    rig.start().await;
    let its = third.clone();
    rig.event("agent.turn.finished", move |event| event.seq > mark && event.data["card"] == its.as_str())
        .await;
    assert_eq!(given(&rig, "shop-worker-1").await.len(), 1);
    let now = rig.read(&format!("/api/processes/{cards}")).await;
    assert_eq!(now["instance"]["blueprint"], "std/cards@9", "it goes on under its version: {now}");
}

#[tokio::test]
async fn a_card_whose_wait_ended_as_the_daemon_stopped_is_taken_once_when_it_is_back() {
    let (mut rig, _) = rig().await;
    begun(&rig).await;
    let (first, third) = waiting(&rig).await;
    let journal = rig.node().app.journal.clone();
    journal.shut_after(|event| event.topic == "card.finished");
    // Whoever asks anything of a journal that has shut may never be answered.
    tokio::select! {
        _ = move_card(&rig, &first, "done", None) => {}
        _ = journal.shut() => {}
    }
    rig.shut("as the first card is said to be finished").await;
    rig.restart().await;
    let its = third.clone();
    rig.event("agent.turn.finished", move |event| event.data["card"] == its.as_str()).await;
    rested(&rig).await;
    let query = journal::EventQuery { limit: 100_000, topics: EVENTS.join(","), ..Default::default() };
    let said = rig.said(query).await;
    let count = |topic: &str, card: &str| {
        said.iter().filter(|event| event.topic == topic && event.data["card"] == card).count()
    };
    assert_eq!((count("card.finished", &first), count("card.freed", &third)), (1, 1), "{said:?}");
    assert_eq!(given(&rig, "shop-worker-1").await.len(), 1);
}
