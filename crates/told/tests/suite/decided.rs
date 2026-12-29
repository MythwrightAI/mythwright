//! A card approved, passed and failed over a studio with no repository:
//! what a decision that names a commit comes to as its branch stands
//! still or moves on, and where a card that waits for nobody is refused.
//! Through the routes, with git, it is the API suite's (`seen.rs`).

use kernel::ErrorKind;
use kernel::looked::Looked;
use serde_json::{Value, json};
use studio::telling::Telling;
use told::{Stage, Undecided};

use crate::{Rig, agent};

fn commit(digit: char) -> String {
    digit.to_string().repeat(40)
}

/// A board of `shop` with a card in `column`: its id.
async fn card_in(rig: &Rig, column: &str) -> String {
    let project = rig.studio.projects.create("Shop", None, &rig.ada).await.unwrap();
    let columns = studio::board::DEFAULT_COLUMNS.iter().map(|column| column.to_string()).collect();
    rig.studio.board.make(&project.id, columns, studio::Store::Local, None, &rig.ada).await.unwrap();
    let board = &rig.studio.board;
    board.add(&project.id, "Add a cart", "", Some(column), vec![], &rig.ada).await.unwrap().id
}

/// The stage of a fleet that reviews: what passes in review goes to done.
fn reviews(to: Option<&str>) -> Stage {
    Stage { to: to.map(str::to_string), looks: vec!["review".into()] }
}

/// Ada approves the card as `body` says, its project's stages and its branch being so.
async fn approve(
    rig: &Rig,
    card: &str,
    body: Value,
    stage: Stage,
    tip: Option<char>,
) -> Result<Value, Undecided> {
    let by = (&rig.ada, "user:ada");
    let tip = async |_: &studio::Item| Ok(tip.map(commit));
    told::approve(&rig.studio, by, (card, &body), async |_| Ok(stage), tip).await
}

/// Tells Ada of the cards of review with a part that says this beside: the line.
async fn line(rig: &Rig, mut part: Value) -> String {
    part["kind"] = json!("cards");
    part["project"] = json!("shop");
    part["column"] = json!("review");
    let telling = Telling {
        to: vec!["applier".into()],
        says: "Look these over.".into(),
        why: "asked".into(),
        about: "in_1".into(),
        place: String::new(),
        said_by: "run_1 told try 1".into(),
        parts: vec![part],
        agent: String::new(),
        notice: None,
        kind: String::new(),
    };
    rig.studio.channels.tell(&rig.ada, telling).await.unwrap();
    rig.studio.channels.inbox.list(&rig.ada, false).await.unwrap().remove(0).id
}

/// What was said of cards so far: what a refused decision adds nothing to.
async fn said(rig: &Rig) -> Vec<String> {
    let events = rig.events("board.item.*,card.*").await;
    events.into_iter().map(|event| event.topic).collect()
}

fn later(came: Result<Value, Undecided>) -> Looked {
    match came {
        Err(Undecided::Later { looked, .. }) => looked,
        other => panic!("not refused for its branch: {other:?}"),
    }
}

fn conflict(came: Result<Value, Undecided>) -> String {
    match came {
        Err(Undecided::Refused(error)) if error.kind == ErrorKind::Conflict => error.message,
        other => panic!("not refused as a conflict: {other:?}"),
    }
}

#[tokio::test]
async fn an_approval_of_a_commit_the_branch_has_moved_on_from_says_both_and_writes_nothing() {
    let rig = Rig::new().await;
    let card = card_in(&rig, "review").await;
    let before = said(&rig).await;
    let seen = json!({ "seen": commit('a') });
    // Where a stage hands it on, where none does and it would stay, and where its branch is gone.
    for (to, tip) in [(Some("done"), Some('b')), (None, Some('b')), (Some("done"), None)] {
        let looked = later(approve(&rig, &card, seen.clone(), reviews(to), tip).await);
        assert_eq!(looked, Looked { seen: commit('a'), now: tip.map(commit).unwrap_or_default() });
    }
    assert_eq!(said(&rig).await, before);
    assert_eq!(rig.studio.board.get(&card).await.unwrap().status, "review");

    // The commit it is at passes it, and the move says which.
    let done = approve(&rig, &card, seen, reviews(Some("done")), Some('a')).await.unwrap();
    assert_eq!(done["did"], json!({ "approved": true, "moved": "done" }));
    let moved = rig.events("board.item.moved").await.pop().unwrap();
    assert_eq!((&moved.data["to"], &moved.data["seen"]), (&json!("done"), &json!(commit('a'))));
}

#[tokio::test]
async fn a_pass_or_a_fail_from_a_line_of_a_commit_the_branch_has_moved_on_from_writes_nothing() {
    let rig = Rig::new().await;
    let card = card_in(&rig, "review").await;
    let line = line(&rig, json!({ "pass_to": "done", "fail_to": "doing" })).await;
    let press = async |verdict: &str, tip: char| {
        let body = json!({ "verdict": verdict, "reason": "The total is wrong.", "seen": commit('a') });
        let tip = async |_: &studio::Item| Ok(Some(commit(tip)));
        told::press(&rig.studio, (&rig.ada, "user:ada"), (&line, 1, &card), &body, tip).await
    };
    let before = said(&rig).await;
    for verdict in ["pass", "fail"] {
        let looked = later(press(verdict, 'b').await);
        assert_eq!(looked, Looked { seen: commit('a'), now: commit('b') }, "{verdict}");
    }
    assert_eq!(said(&rig).await, before);

    press("fail", 'a').await.unwrap();
    let back = rig.events("board.item.moved").await.pop().unwrap();
    assert_eq!((&back.data["to"], &back.data["seen"]), (&json!("doing"), &json!(commit('a'))));
}

#[tokio::test]
async fn a_card_in_no_column_where_cards_are_looked_over_is_refused_with_the_column_it_is_in() {
    let rig = Rig::new().await;
    let card = card_in(&rig, "done").await;
    let before = said(&rig).await;
    for _ in 0..2 {
        let why = conflict(approve(&rig, &card, json!({}), reviews(None), None).await);
        assert!(why.contains("it is in done") && why.contains("looked over in review"), "{why}");
    }
    assert_eq!(said(&rig).await, before);
    // A project with no stage that looks cards over keeps what it had: approved, and it stays.
    let done = approve(&rig, &card, json!({}), Stage::default(), None).await.unwrap();
    assert_eq!(done["did"], json!({ "approved": true }));
}

#[tokio::test]
async fn a_card_a_line_in_the_askers_box_still_asks_about_is_approved_where_no_stage_looks_it_over() {
    let rig = Rig::new().await;
    let card = card_in(&rig, "review").await;
    line(&rig, json!({ "pass_to": "done" })).await;
    let elsewhere = Stage { to: None, looks: vec!["staging".into()] };
    let done = approve(&rig, &card, json!({}), elsewhere.clone(), None).await.unwrap();
    assert_eq!(done["did"], json!({ "approved": true, "moved": "done" }));
    // Decided, it is asked about no more, and waits for nobody.
    let why = conflict(approve(&rig, &card, json!({}), elsewhere, None).await);
    assert!(why.contains("it is in done"), "{why}");
}

#[tokio::test]
async fn a_commit_is_named_whole_and_by_somebody_who_may_read_the_projects_files() {
    let rig = Rig::new().await;
    let card = card_in(&rig, "review").await;
    let short = approve(&rig, &card, json!({ "seen": "aaaaaaa" }), reviews(Some("done")), Some('a')).await;
    let Err(Undecided::Refused(why)) = short else { panic!("{short:?}") };
    assert_eq!(why.kind, ErrorKind::Invalid, "{why}");

    let scout = agent("scout", &["board"]);
    let body = json!({ "seen": commit('a') });
    let stage = async |_: &studio::Item| Ok(reviews(Some("done")));
    let tip = async |_: &studio::Item| Ok(Some(commit('b')));
    let blind = told::approve(&rig.studio, (&scout, "agent:scout"), (&card, &body), stage, tip).await;
    let Err(Undecided::Refused(why)) = blind else { panic!("{blind:?}") };
    assert_eq!(why.kind, ErrorKind::Denied, "{why}");
    assert!(!why.message.contains("bbbb"), "{why}");
}
