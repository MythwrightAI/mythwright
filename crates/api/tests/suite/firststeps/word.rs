//! The board's part says its own events, whoever began the board, and
//! nobody comes by a voice that way (decision 0060, card 1806): each way
//! somebody could try is played here with a team, and refused; and what a
//! board begun before left waiting is taken. That the board does speak is
//! played beside it ([`super::brief_board`]), and the same with no team in
//! the setup suite (`boardsword.rs`).

use super::brief_board::{EVENTS, SCOPES, begun, waiting};
use super::*;
use crate::fleets::{card, detailed, given};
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
    let board = instance(rig, "std/board", |one| one["key"] == "std/board" && one["parent"].is_null()).await;
    let cards = instance(rig, "std/cards", |one| one["parent"] == board.as_str()).await;
    (board, cards)
}

/// Applies `blueprint` in the shop with `token` under a key of its own (`mine`), and waits: the instance.
async fn applied(rig: &Rig, token: &str, blueprint: &str, params: Value) -> String {
    let asked =
        json!({ "blueprint": blueprint, "project": "shop", "key": "mine", "params": params, "wait": true });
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

/// Everything said of the board's events after `mark`, whoever said it.
async fn said(rig: &Rig, mark: u64) -> Vec<kernel::Event> {
    let query =
        journal::EventQuery { topics: EVENTS.join(","), after: mark, limit: 100_000, ..Default::default() };
    rig.said(query).await
}

/// Which of them the instance `id` said.
async fn said_by(rig: &Rig, id: &str, mark: u64) -> Vec<(String, Value)> {
    let said = said(rig, mark).await.into_iter();
    said.filter(|event| event.source.instance.as_deref() == Some(id))
        .map(|event| (event.topic, event.data))
        .collect()
}

/// How often `topic` was said of `card`, whoever said it.
async fn count(rig: &Rig, topic: &str, card: &str) -> usize {
    said(rig, 0).await.iter().filter(|event| event.topic == topic && event.data["card"] == card).count()
}

/// Waits for a run of the instance `id` to fail after `mark`, as one that may not say `topic`.
async fn refused(rig: &Rig, id: &str, mark: u64, topic: &str) {
    fails(rig, id, mark, format!("may not say `{topic}`")).await;
}

/// The same, as one of a second board that leaves `topic` to the project's own.
async fn left_to_the_first(rig: &Rig, id: &str, mark: u64, topic: &str) {
    fails(rig, id, mark, behaviour::topics::beside("std/cards", topic)).await;
}

async fn fails(rig: &Rig, id: &str, mark: u64, why: String) {
    let mine = id.to_string();
    rig.event("run.failed", move |event| {
        event.seq > mark
            && event.source.instance.as_deref() == Some(mine.as_str())
            && event.data.to_string().contains(&why)
    })
    .await;
}

/// What `wanted` comes to, or the refusal that keeps it from coming: a play of what the board says that fails since the
/// board may not say it, says so, and not that something never came.
async fn unless_refused<T>(rig: &Rig, mark: u64, wanted: impl Future<Output = T>) -> T {
    let mut failed = rig.follow_after(mark, "run.failed");
    let refused = async {
        // A journal that was shut answers nothing more.
        while let Ok(event) = failed.next().await {
            let said = event.data.to_string();
            if behaviour::topics::is_unsaid(&said) {
                return said;
            }
        }
        std::future::pending().await
    };
    tokio::select! {
        biased;
        came = wanted => came,
        why = refused => panic!("a part of the board was refused its own word: {why}"),
    }
}

/// Waits until the worker has worked the card `id` after `mark` and reported on it, then passes it as a person does,
/// which ends what waits an hour for somebody to answer the report (`std/asks`): the factory comes to rest, and the
/// card was given to its worker once.
async fn worked_once(rig: &Rig, id: &str, mark: u64) {
    unless_refused(rig, mark, async {
        let its = id.to_string();
        rig.event("board.item.moved", move |event| {
            event.seq > mark && event.data["id"] == its.as_str() && event.data["to"] == "review"
        })
        .await;
        let its = id.to_string();
        rig.event("record.commented", move |event| {
            event.seq > mark && event.data["id"] == its.as_str() && event.data["by"] == "agent:shop-worker-1"
        })
        .await;
    })
    .await;
    move_card(rig, id, "done", None).await;
    rested(rig).await;
    let given = given(rig, "shop-worker-1").await;
    assert_eq!(given.iter().filter(|told| told.contains(id)).count(), 1, "{given:?}");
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
    let mine = applied(&rig, &token, "std/cards", json!({ "project": "shop" })).await;
    rested(&rig).await;
    let mark = rig.mark();
    move_card(&rig, &first, "done", None).await;
    unless_refused(&rig, mark, left_to_the_first(&rig, &mine, mark, "card.finished")).await;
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
    let mine = applied(&rig, &token, "std/cards", json!({ "project": "shop" })).await;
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
    let mine = applied(&rig, &token, "std/board", json!({ "project": "shop" })).await;
    let cards = instance(&rig, "std/cards", |one| one["parent"] == mine.as_str()).await;
    rested(&rig).await;
    let now = rig.read(&format!("/api/processes/{cards}")).await;
    assert!(now.to_string().contains("\"done\":\"review\""), "it is what the own board told it: {now}");
    let mark = rig.mark();
    move_card(&rig, &first, "review", None).await;
    unless_refused(&rig, mark, left_to_the_first(&rig, &cards, mark, "card.finished")).await;
    rested(&rig).await;
    assert_eq!(said_by(&rig, &cards, 0).await, []);
}

#[tokio::test]
async fn a_second_board_beside_the_projects_own_is_silent_so_each_event_is_said_once_and_a_card_is_taken_once()
 {
    let above = r#"
var meta = { name: "above", ends: ["done"] };
function next(view) {
  if ((view.done || []).some(function (one) { return one.key === "board" && one.status !== "in hand"; })) return { end: "done" };
  return { do: [{ key: "board", do: "call", must: true, with: { blueprint: "std/board", as: "std/board" } }] };
}
"#;
    // Applied again under a key of its own, and started as a part of a blueprint of the project's own.
    for second in ["std/board", "above"] {
        let (rig, _) = rig().await;
        begun(&rig).await;
        load_for(&rig, "shop", above).await;
        let token = key(&rig, &[SCOPES, &["run:above"]].concat()).await;
        let mine = applied(&rig, &token, second, json!({})).await;
        let mine = match second {
            "above" => instance(&rig, "std/board", |one| one["parent"] == mine.as_str()).await,
            _ => mine,
        };
        let theirs = instance(&rig, "std/cards", |one| one["parent"] == mine.as_str()).await;
        rested(&rig).await;
        let (first, third) = waiting(&rig).await;
        let mark = rig.mark();
        move_card(&rig, &first, "done", None).await;
        unless_refused(&rig, mark, left_to_the_first(&rig, &theirs, mark, "card.finished")).await;
        worked_once(&rig, &third, mark).await;
        assert_eq!(said_by(&rig, &theirs, 0).await, [], "{second}");
        for (topic, card) in [
            ("card.finished", &first),
            ("cards.measured", &first),
            ("card.freed", &third),
            ("after.clear", &third),
            ("card.finished", &third),
            ("cards.measured", &third),
        ] {
            assert_eq!(count(&rig, topic, card).await, 1, "{second}: {topic} of {card}");
        }
        for card in [&first, &third] {
            let told = told(&rig, card, 0).await;
            assert!(!told.iter().any(|one| one.contains("could not say")), "{second}: {told:?}");
        }
    }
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
    let before = said_by(&rig, &cards, 0).await;
    let mark = rig.mark();
    move_card(&rig, &first, "done", None).await;
    move_card(&rig, &first, "backlog", None).await;
    refused(&rig, &cards, mark, "card.finished").await;
    rested(&rig).await;
    assert_eq!(said_by(&rig, &cards, 0).await, before);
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

    // What it says to do is what mends it. The key no longer holds what its brief lent it, so here it is the owner's to
    // do, as the card says of whoever may not.
    let body = json!({ "force": true, "wait": true });
    let path = format!("/api/processes/{id}/apply");
    let (status, why) = rig.call(Method::POST, &path, Some(&token), Some(body.clone())).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{why}");
    let owner = rig.token.clone();
    again(&rig, &owner, &id, body).await;
    rested(&rig).await;
    let mark = rig.mark();
    move_card(&rig, &first, "done", None).await;
    worked_once(&rig, &third, mark).await;
}

/// What becomes of the third card while the board is silent.
#[cfg(unix)]
#[derive(Clone, Copy, Debug, PartialEq)]
enum Left {
    /// What it waits on is done: it says it waits.
    Waiting,
    /// And it was asked after again since, as where somebody moved it out of Ready and back: it says nothing.
    Lifted,
    /// What it waits on was emptied: it says it waits, and names nobody.
    Emptied,
    /// Both: it says nothing and names nobody.
    EmptiedAndLifted,
}

/// A board begun by a program without the rule, stopped with its third card as `left` says and started by this one,
/// with nobody doing anything: the third card.
#[cfg(unix)]
async fn upgraded_with(rig: &mut Rig, left: Left) -> String {
    begun(rig).await;
    let (first, third) = waiting(rig).await;
    // As the program before this one ran it: its version of the board's part, which nothing let speak. The mark of one
    // told by hand stands in for that program's want of the rule.
    rig.stop().await;
    let silent = "behaviour = 'std/cards@9', source = 'behaviour:std/cards@9', text = NULL, \
                  labels = json_set(labels, '$._by_hand', 'before')";
    assert_eq!(crate::upgraded::left_as(rig, "cards", silent), 1);
    rig.start().await;
    rested(rig).await;
    let (_, cards) = board(rig).await;
    let before = said_by(rig, &cards, 0).await;
    let mark = rig.mark();
    if matches!(left, Left::Waiting | Left::Lifted) {
        move_card(rig, &first, "done", None).await;
        refused(rig, &cards, mark, "card.finished").await;
    } else {
        let emptied = json!({ "fields": { "after": [] } });
        let path = format!("/api/board/items/{third}");
        let (status, reply) = rig.call(Method::PATCH, &path, Some(&rig.token), Some(emptied)).await;
        assert_eq!(status, StatusCode::OK, "{reply}");
        refused(rig, &cards, mark, "after.again").await;
    }
    let lifted = matches!(left, Left::Lifted | Left::EmptiedAndLifted);
    if lifted {
        rig.send("/api/emit/after.asked", json!({ "project": "shop", "card": third })).await;
        refused(rig, &cards, mark, "card.freed").await;
    }
    rested(rig).await;
    let row = card(rig, &third).await;
    assert_eq!(row["more"]["waiting"].as_str().unwrap_or_default().is_empty(), lifted, "{left:?}: {row}");
    assert_eq!(said_by(rig, &cards, 0).await, before);
    assert!(given(rig, "shop-worker-1").await.is_empty(), "the card that waited was left waiting");

    // The upgrade: the same rows, and a program that has the rule.
    rig.stop().await;
    let as_it_was = "labels = json_remove(labels, '$._by_hand')";
    assert_eq!(crate::upgraded::left_as(rig, "cards", as_it_was), 1);
    rig.start().await;
    let now = rig.read(&format!("/api/processes/{cards}")).await;
    assert_eq!(now["instance"]["blueprint"], "std/cards@9", "it goes on under its version: {now}");
    third
}

#[cfg(unix)]
#[tokio::test]
async fn a_board_begun_before_the_upgrade_speaks_after_it_with_no_command_and_a_card_it_left_waiting_is_taken()
 {
    for left in [Left::Waiting, Left::Lifted, Left::Emptied] {
        let (mut rig, _) = rig().await;
        // Nothing the plays do before is taken for the card's being worked: it was given to nobody.
        let mark = rig.mark();
        let third = upgraded_with(&mut rig, left).await;
        let mark = card_mark(&rig, mark).await;
        worked_once(&rig, &third, mark).await;
        assert_eq!(count(&rig, "after.clear", &third).await, 1, "{left:?}");
    }
}

/// Where the daemon last said it started, after `mark`: refusals before it are the silent board's.
#[cfg(unix)]
async fn card_mark(rig: &Rig, mark: u64) -> u64 {
    let query =
        journal::EventQuery { topics: "system.started".into(), after: mark, limit: 10, ..Default::default() };
    rig.said(query).await.last().expect("the daemon said it started").seq
}

#[cfg(unix)]
#[tokio::test]
async fn a_card_left_saying_and_naming_nothing_before_the_upgrade_is_taken_once_it_is_moved_out_of_ready_and_back()
 {
    let (mut rig, _) = rig().await;
    let third = upgraded_with(&mut rig, Left::EmptiedAndLifted).await;
    rested(&rig).await;
    assert!(given(&rig, "shop-worker-1").await.is_empty(), "nothing on its row says it was left");
    let mark = rig.mark();
    move_card(&rig, &third, "backlog", None).await;
    move_card(&rig, &third, "ready", None).await;
    worked_once(&rig, &third, mark).await;
}

#[tokio::test]
async fn a_card_whose_wait_ended_as_the_daemon_stopped_is_taken_once_when_it_is_back() {
    let (mut rig, _) = rig().await;
    begun(&rig).await;
    let (first, third) = waiting(&rig).await;
    let journal = rig.node().app.journal.clone();
    journal.shut_after(|event| event.topic == "card.finished");
    let mark = rig.mark();
    unless_refused(&rig, mark, async {
        // Whoever asks anything of a journal that has shut may never be answered.
        tokio::select! {
            _ = move_card(&rig, &first, "done", None) => {}
            _ = journal.shut() => {}
        }
        rig.shut("as the first card is said to be finished").await;
    })
    .await;
    rig.restart().await;
    worked_once(&rig, &third, mark).await;
    let counted = [("card.finished", &first), ("card.freed", &third), ("after.clear", &third)];
    for (topic, card) in counted {
        assert_eq!(count(&rig, topic, card).await, 1, "{topic} of {card}");
    }
}

#[tokio::test]
async fn a_card_its_stage_is_told_more_than_once_is_free_is_begun_once() {
    let (rig, _) = rig().await;
    begun(&rig).await;
    let (first, third) = waiting(&rig).await;
    let mark = rig.mark();
    move_card(&rig, &first, "done", None).await;
    // Beside the board's own word, by somebody who may say it. That a card is given once is held by its stage and its
    // pool, whoever says it is free and however often: how often it was said is counted by itself.
    for _ in 0..2 {
        rig.send("/api/emit/after.clear", json!({ "project": "shop", "card": third })).await;
    }
    worked_once(&rig, &third, mark).await;
    assert!(count(&rig, "after.clear", &third).await >= 2);
}
