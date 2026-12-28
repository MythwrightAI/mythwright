//! A decision about a card that names the commit that was looked at
//! (`seen`, the diff's `worked.head`; card 1827): refused with both
//! commits where the card's branch has moved on, at every door; and that
//! commit alone merged where it moves on between the decision and the
//! merge, wherever the daemon is stopped. And Approve on a card that waits
//! for nobody, which is refused with the column it is in.
//!
//! What git is asked is held in the `agents` suite (`exact.rs`), each way
//! a branch goes in, and each door over a studio with no repository in
//! `told`'s (`decided.rs`).

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, card, rig, shop};
use crate::lanes::{git, move_card, moved};
use crate::passed::{AtPlace, finished_step, on_the_projects_branch, passed_by_then, passing};
use crate::reviewed::{TOLD, line};

/// A card worked and come to rest in review, waiting for a person: its id.
async fn waiting(rig: &Rig) -> String {
    crate::lanes::worked(rig, "Add a cart").await
}

/// The commit the card's diff was read at, as whoever reads it is told.
async fn head(rig: &Rig, id: &str) -> String {
    let diff = rig.read(&format!("/api/board/items/{id}/diff")).await;
    diff["worked"]["head"].as_str().unwrap_or_else(|| panic!("{diff}")).to_string()
}

/// A commit made on the card's branch, where it was worked: its id. What it
/// writes names the card, so that a branch cut after another's was merged
/// has something to commit too.
fn more(dir: &Path, id: &str) -> String {
    let place = dir.join(".lanes").join(id);
    std::fs::write(place.join("later.md"), format!("not looked at, for {id}\n")).unwrap();
    git(&place, &["add", "-A"]);
    git(&place, &["commit", "--quiet", "-m", "What came later"]);
    git(&place, &["rev-parse", "HEAD"])
}

async fn approve(rig: &Rig, id: &str, body: Option<Value>) -> (StatusCode, Value) {
    rig.call(Method::POST, &format!("/api/board/items/{id}/approve"), Some(&rig.token), body).await
}

async fn send_back(rig: &Rig, id: &str, seen: &str) -> (StatusCode, Value) {
    let body = json!({
        "status": "doing", "note": "The total is wrong.", "sent_back": true, "title": "Changed", "seen": seen,
    });
    rig.call(Method::PATCH, &format!("/api/board/items/{id}"), Some(&rig.token), Some(body)).await
}

/// Refused as a conflict, with both commits as fields and in the sentence.
fn refused((status, answer): &(StatusCode, Value), seen: &str, now: &str) {
    assert_eq!(*status, StatusCode::CONFLICT, "{answer}");
    let error = &answer["error"];
    assert_eq!(
        (&error["kind"], &error["seen"], &error["now"]),
        (&json!("conflict"), &json!(seen), &json!(now)),
        "{answer}"
    );
    let said = error["message"].as_str().unwrap();
    assert!(said.contains(&seen[..10]) && said.contains(&now[..10]) && said.contains("Look at it"), "{said}");
}

/// The card's moves from `from` to `to`.
async fn moves(rig: &Rig, id: &str, from: &str, to: &str) -> Vec<kernel::Event> {
    let all = journal::EventQuery { topics: "board.item.moved".into(), limit: 1000, ..Default::default() };
    let mut said = rig.said(all).await;
    said.retain(|event| event.data["id"] == id && event.data["from"] == from && event.data["to"] == to);
    said
}

/// How many merges of the card the project's branch has.
fn merges(dir: &Path, id: &str) -> usize {
    let merges = git(dir, &["log", "--merges", "--format=%s"]);
    merges.lines().filter(|line| line.starts_with(&format!("{id}:"))).count()
}

async fn merged(rig: &Rig, id: &str) {
    rig.event("card.merged", |event| event.data["card"] == id).await;
}

/// The card went back to where it was passed from, once and uncounted, with which commit came after.
async fn went_back(rig: &Rig, id: &str, seen: &str, later: &str) {
    rig.event("board.item.moved", |event| {
        event.data["id"] == id && event.data["from"] == "done" && event.data["to"] == "review"
    })
    .await;
    let back = moves(rig, id, "done", "review").await;
    assert_eq!(back.len(), 1, "{back:?}");
    let note = back[0].data["note"].as_str().unwrap();
    assert!(
        note.contains(&seen[..10]) && note.contains(&format!("{} What came later", &later[..10])),
        "{note}"
    );
    assert_eq!(back[0].data["uncounted"], true, "{back:?}");
    // And it is said on the card, for whoever reads it there.
    let mut written = rig.follow("collection.history");
    crate::soon("what came after in the card's history", async {
        loop {
            let kept = rig.read(&format!("/api/records/{id}/history")).await;
            let lines = kept["history"].as_array().unwrap();
            if lines.iter().any(|line| line["said"].as_str().is_some_and(|said| said.contains(note))) {
                return;
            }
            written.next().await.unwrap();
        }
    })
    .await;
}

#[tokio::test]
async fn a_card_given_more_after_its_diff_was_read_is_neither_approved_nor_sent_back_and_says_both_commits() {
    let (rig, _at) = rig().await;
    let dir = shop(&rig, json!({ "reviewers": 0 })).await;
    let id = waiting(&rig).await;
    let seen = head(&rig, &id).await;
    assert_eq!(seen, git(&dir, &["rev-parse", &format!("lane/{id}")]), "the whole id of the branch's tip");
    let later = more(&dir, &id);

    refused(&approve(&rig, &id, Some(json!({ "seen": seen }))).await, &seen, &later);
    refused(&send_back(&rig, &id, &seen).await, &seen, &later);
    let now = card(&rig, &id).await;
    assert_eq!((&now["status"], &now["title"]), (&json!("review"), &json!("Add a cart")), "{now}");
    assert_eq!(rig.count_of("card.approved").await, 0);
    assert!(moves(&rig, &id, "review", "done").await.is_empty());
    assert!(moves(&rig, &id, "review", "doing").await.is_empty());
    assert!(!on_the_projects_branch(&dir, &id));

    // Looked at again, as it is now, it is passed and goes in with all of it.
    assert_eq!(head(&rig, &id).await, later);
    let (status, done) = approve(&rig, &id, Some(json!({ "seen": later }))).await;
    assert_eq!((status, &done["did"]["moved"]), (StatusCode::OK, &json!("done")), "{done}");
    merged(&rig, &id).await;
    assert!(dir.join("later.md").exists() && on_the_projects_branch(&dir, &id));
    assert_eq!(moves(&rig, &id, "review", "done").await[0].data["seen"], json!(later));
}

#[tokio::test]
async fn a_card_given_more_after_it_was_looked_at_is_neither_passed_nor_failed_from_a_line() {
    let (rig, _at) = rig().await;
    let dir = shop(&rig, json!({ "reviewers": 0 })).await;
    let id = waiting(&rig).await;
    let part = json!({ "kind": "cards", "column": "review", "pass_to": "done", "fail_to": "doing" });
    let params = json!({ "to": ["applier"], "parts": [part] });
    let body = json!({ "source": TOLD, "project": "shop", "key": "told", "params": params, "wait": true });
    assert_eq!(rig.send("/api/apply", body).await["finished"]["status"], "ok");
    let mine = line(&rig, &rig.token).await;
    let press = async |verdict: &str, seen: &str| {
        let body = json!({ "verdict": verdict, "reason": "The total is wrong.", "seen": seen });
        let path = format!("/api/inbox/{mine}/parts/1/cards/{id}");
        rig.call(Method::POST, &path, Some(&rig.token), Some(body)).await
    };
    let seen = head(&rig, &id).await;
    let later = more(&dir, &id);
    for verdict in ["pass", "fail"] {
        refused(&press(verdict, &seen).await, &seen, &later);
    }
    assert_eq!(card(&rig, &id).await["status"], "review");
    assert_eq!(rig.count_of("card.approved").await + rig.count_of("card.failed").await, 0);
    assert!(!on_the_projects_branch(&dir, &id));

    let (status, done) = press("pass", &later).await;
    assert_eq!(status, StatusCode::OK, "{done}");
    merged(&rig, &id).await;
    assert!(dir.join("later.md").exists());
}

#[tokio::test]
async fn a_commit_made_between_the_approval_and_the_merge_is_not_merged_and_the_card_is_back_to_be_looked_at()
{
    let (rig, _at) = rig().await;
    let dir = shop(&rig, json!({ "reviewers": 0 })).await;
    let id = waiting(&rig).await;
    let seen = head(&rig, &id).await;
    // Made as the pass is kept, on the thread that keeps it: before anything hears of the pass.
    let (made, at, of) = (AtomicBool::new(false), dir.clone(), id.clone());
    rig.node().app.journal.shut_after(move |event| {
        if passing(event) && !made.swap(true, Ordering::SeqCst) {
            more(&at, &of);
        }
        false
    });
    let (status, done) = approve(&rig, &id, Some(json!({ "seen": seen }))).await;
    assert_eq!(status, StatusCode::OK, "{done}");

    let later = git(&dir, &["rev-parse", &format!("lane/{id}")]);
    assert_ne!(later, seen);
    went_back(&rig, &id, &seen, &later).await;
    assert_eq!(rig.count_of("card.merged").await, 0);
    assert!(!on_the_projects_branch(&dir, &id) && !dir.join("later.md").exists());
    let now = card(&rig, &id).await;
    assert_eq!(now["status"], "review", "{now}");
    assert!(now["more"]["rounds"].is_null(), "{now}");

    // Passed as it is now, it goes in.
    let (status, done) = approve(&rig, &id, Some(json!({ "seen": later }))).await;
    assert_eq!(status, StatusCode::OK, "{done}");
    merged(&rig, &id).await;
    assert!(dir.join("later.md").exists());
}

#[tokio::test]
async fn a_daemon_stopped_between_a_pass_of_a_commit_and_its_merge_merges_that_commit_once_or_nothing() {
    // Each place, and whether the commit's merge was made by then.
    let places: [(&str, AtPlace, bool); 4] = [
        ("as the pass is said", |event, _| passing(event), false),
        (
            "once whoever passed it was asked",
            |event, passed| passed_by_then(event, passed) && finished_step(event, "may"),
            false,
        ),
        (
            "once the merge is made",
            |event, passed| passed_by_then(event, passed) && finished_step(event, "merged"),
            true,
        ),
        ("once it is said to be merged", |event, _| event.topic == "card.merged", true),
    ];
    for (place, at_place, made) in places {
        // With nothing after the commit, and with one made while the daemon is away.
        for given_more in [false, true] {
            let what = format!("{place}, given more: {given_more}");
            let (mut rig, _at) = rig().await;
            let dir = shop(&rig, json!({ "reviewers": 0 })).await;
            let id = waiting(&rig).await;
            let seen = head(&rig, &id).await;
            let journal = rig.node().app.journal.clone();
            let passed = Arc::new(AtomicBool::new(false));
            journal.shut_after(move |event| at_place(event, &passed));
            tokio::select! {
                _ = approve(&rig, &id, Some(json!({ "seen": seen }))) => {}
                () = journal.shut() => {}
            }
            rig.shut(place).await;
            rig.stop().await;
            let later = given_more.then(|| more(&dir, &id));
            rig.start().await;

            match later {
                Some(later) if !made => {
                    went_back(&rig, &id, &seen, &later).await;
                    assert_eq!((merges(&dir, &id), rig.count_of("card.merged").await), (0, 0), "{what}");
                    assert_eq!(card(&rig, &id).await["status"], "review", "{what}");
                }
                _ => {
                    merged(&rig, &id).await;
                    rig.event("run.finished", |event| event.data["flow"] == "on.tidied").await;
                    assert_eq!((merges(&dir, &id), rig.count_of("card.merged").await), (1, 1), "{what}");
                    assert_eq!(git(&dir, &["rev-parse", "HEAD^2"]), seen, "{what}: only what was looked at");
                    assert_eq!(card(&rig, &id).await["status"], "done", "{what}");
                }
            }
            assert!(!dir.join("later.md").exists(), "{what}");
        }
    }
}

#[tokio::test]
async fn approve_on_a_card_no_stage_looks_over_where_it_is_says_its_column_each_time_and_approves_nothing() {
    let (rig, _at) = rig().await;
    // Nobody works and nobody reviews: a card stays where a person puts it.
    shop(&rig, json!({ "workers": 0, "reviewers": 0 })).await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "doing", None).await;
    let not_waiting = async |column: &str| {
        let before = rig.count_of("card.approved").await;
        let (status, answer) = approve(&rig, &id, Some(json!({}))).await;
        assert_eq!(
            (status, &answer["error"]["kind"]),
            (StatusCode::CONFLICT, &json!("conflict")),
            "{answer}"
        );
        let said = answer["error"]["message"].as_str().unwrap();
        assert!(said.contains(&format!("it is in {column}")) && said.contains("in review"), "{said}");
        assert_eq!(rig.count_of("card.approved").await, before);
        assert_eq!(card(&rig, &id).await["status"], column);
    };
    not_waiting("doing").await;
    // Passed where it waits; and pressed again, as after an answer that was lost, it says where it is.
    move_card(&rig, &id, "review", None).await;
    let (status, done) = approve(&rig, &id, None).await;
    assert_eq!((status, &done["did"]["moved"]), (StatusCode::OK, &json!("done")), "{done}");
    not_waiting("done").await;
    not_waiting("done").await;
}

#[tokio::test]
async fn a_pass_that_names_no_commit_merges_whatever_the_branch_has_as_it_always_did() {
    let (rig, _at) = rig().await;
    let dir = shop(&rig, json!({ "reviewers": 0 })).await;
    let id = waiting(&rig).await;
    head(&rig, &id).await;
    more(&dir, &id);
    let (status, done) = approve(&rig, &id, None).await;
    assert_eq!((status, &done["did"]["moved"]), (StatusCode::OK, &json!("done")), "{done}");
    merged(&rig, &id).await;
    assert!(dir.join("later.md").exists());
    assert_eq!(moves(&rig, &id, "review", "done").await[0].data["seen"], Value::Null);

    // Sent back the same: a move that names none is asked nothing of its branch.
    let second = crate::lanes::worked(&rig, "Add a till").await;
    more(&dir, &second);
    let now = rig.mark();
    move_card(&rig, &second, "doing", Some("The total is wrong.")).await;
    moved(&rig, &second, "doing", now).await;
}

#[tokio::test]
async fn what_is_no_whole_commit_is_refused_and_a_body_that_cannot_be_read_is_not_taken_for_none() {
    let (rig, _at) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    let id = waiting(&rig).await;
    let seen = head(&rig, &id).await;
    for said in [json!(&seen[..10]), json!("lane/shop-1"), json!(7)] {
        let (status, answer) = approve(&rig, &id, Some(json!({ "seen": said }))).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
    }
    let (status, answer) = send_back(&rig, &id, &seen[..10]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
    assert_eq!(card(&rig, &id).await["status"], "review");
    assert_eq!(rig.count_of("card.approved").await, 0);
}
