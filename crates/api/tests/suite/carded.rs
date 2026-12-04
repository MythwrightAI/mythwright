//! A council given to one card: a card carries its own review policy over
//! its column's, a field at a time (`seats`, `needed`, `picks`, `seating`,
//! `decides`; `deciding::policy`), set at any moment, in work or in
//! review, and taken from then. With its seats taken each, the card waits
//! in its column for its council, whose seats each take it when their
//! agent is ready and mark it, and the verdict is weighed as each mark
//! comes in. Played with stand-ins, each reviewer held where the test says.

use std::path::{Path, PathBuf};

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, card, change, shop};
use crate::lanes::{move_card, moved};

/// A node whose worker waits at `hold-work` where the test made it, and
/// whose reviewers each wait at `hold-<their name>`, then approve unless
/// a file `says-<their name>` says otherwise.
async fn rig() -> (Rig, PathBuf) {
    let mut at = None;
    let rig = Rig::with("api-councilled", |config, dir| {
        let file = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let name = format!("%{}%", brand::env_var("SLOT"));
        let work = file("hold-work");
        let writes =
            ["swallow", "held", &work, &name, "append", "CHANGES.md", "changed", "say", "I changed it."];
        let (holds, says) = (file(&format!("hold-{name}")), file(&format!("says-{name}")));
        let looks = ["swallow", "held", &holds, &name, "says", &says];
        let approves = ["say", "It does what the card asks.", "say", "DECISION: approve"];
        config.adapters.push(("writer".into(), crate::standin::argv(&writes)));
        config.adapters.push(("critic".into(), crate::standin::argv(&[&looks[..], &approves[..]].concat())));
        at = Some(dir.to_path_buf());
    })
    .await;
    (Rig::owned(rig).await, at.unwrap())
}

fn held(at: &Path, name: &str) -> PathBuf {
    let hold = at.join(format!("hold-{name}"));
    crate::hold(&hold);
    hold
}

async fn let_go(hold: &Path) {
    crate::let_go("an agent to be waiting", hold).await;
}

/// Sets a card's own policy, as `mw board set` does: what it answered.
async fn set(rig: &Rig, id: &str, fields: Value) -> Value {
    let (status, answer) = rig
        .call(
            Method::PATCH,
            &format!("/api/board/items/{id}"),
            Some(&rig.token),
            Some(json!({ "fields": fields })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    answer
}

/// The events on `topics` said after `mark`, oldest first.
async fn since(rig: &Rig, mark: u64, topics: &str) -> Vec<kernel::Event> {
    rig.said(journal::EventQuery { topics: topics.into(), after: mark, ..Default::default() }).await
}

/// Waits for the reviewer `who` to be at work on a turn begun after `after`.
async fn looking(rig: &Rig, who: &str, after: u64) -> kernel::Event {
    let who = who.to_string();
    (*rig
        .event("agent.turn.started", move |event| event.seq > after && event.data["slot"] == who.as_str())
        .await)
        .clone()
}

/// Waits for the `nth` mark of a card, from 1.
async fn mark(rig: &Rig, id: &str, nth: usize) -> Vec<kernel::Event> {
    let card = id.to_string();
    rig.count("card.marked", nth).await;
    let marks = since(rig, 0, "card.marked").await;
    marks.into_iter().filter(|event| event.data["card"] == card.as_str()).collect()
}

/// The fields a card's review is under, each with where it came from.
async fn under(rig: &Rig, id: &str) -> Vec<(String, Value, String)> {
    let laid = rig.read(&format!("/api/board/items/{id}/review")).await;
    laid["cells"]
        .as_array()
        .unwrap()
        .iter()
        .map(|cell| {
            (
                cell["name"].as_str().unwrap().into(),
                cell["value"].clone(),
                cell["from"].as_str().unwrap().into(),
            )
        })
        .collect()
}

/// The lines of a card's history, once it is done: the keeper of histories writes each line as it reads the journal,
/// in the order things were said, so once the line of the move to done is written every line before it is.
async fn lines(rig: &Rig, id: &str) -> Vec<String> {
    rig.event("collection.history", |event| {
        event.data["record"] == id
            && event.data["topic"] == "board.item.moved"
            && event.data["said"].as_str().is_some_and(|said| said.contains(" to done"))
    })
    .await;
    let history = rig.read(&format!("/api/records/{id}/history")).await;
    history["history"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["said"].as_str().unwrap().to_string())
        .collect()
}

/// Which reviewer is looking at `id`, of those given a turn on it after `after`.
async fn reviewer_of(rig: &Rig, id: &str, after: u64) -> String {
    let card = id.to_string();
    let started = rig
        .event("agent.turn.started", move |event| {
            event.seq > after
                && event.data["thread"]
                    .as_str()
                    .is_some_and(|thread| thread.starts_with(&format!("review:{card}")))
        })
        .await;
    started.data["slot"].as_str().unwrap().to_string()
}

/// Waits until `seats` seats of a card's council are each at work: who
/// has each, by seat.
async fn seated(rig: &Rig, id: &str, seats: usize, after: u64) -> Vec<String> {
    let mut who = vec![String::new(); seats];
    let mut last = after;
    while who.iter().any(String::is_empty) {
        let card = id.to_string();
        let started = rig
            .event("agent.turn.started", move |event| {
                event.seq > last
                    && event.data["thread"]
                        .as_str()
                        .is_some_and(|thread| thread.starts_with(&format!("review:{card}:")))
            })
            .await;
        last = started.seq;
        let thread = started.data["thread"].as_str().unwrap();
        let seat: usize = thread.rsplit(':').next().unwrap().parse().unwrap();
        who[seat - 1] = started.data["slot"].as_str().unwrap().to_string();
    }
    who
}

fn hold_of(at: &Path, who: &str) -> PathBuf {
    at.join(format!("hold-{who}"))
}

const REVIEWERS: [&str; 4] = ["shop-reviewer-1", "shop-reviewer-2", "shop-reviewer-3", "shop-reviewer-4"];

#[tokio::test]
async fn a_council_set_on_a_card_in_work_marks_it_seat_by_seat_and_another_card_is_reviewed_as_its_column_says()
 {
    let (rig, at) = rig().await;
    let work = held(&at, "work");
    let holds: Vec<PathBuf> = REVIEWERS.iter().map(|who| held(&at, who)).collect();
    shop(&rig, json!({ "workers": 2, "reviewers": 4, "seats": 1 })).await;
    let (council, plain) = (add(&rig, "Add a cart", &[]).await, add(&rig, "Add a till", &[]).await);
    move_card(&rig, &council, "ready", None).await;
    move_card(&rig, &plain, "ready", None).await;
    looking(&rig, "shop-worker-1", 0).await;
    looking(&rig, "shop-worker-2", 0).await;

    // Both in work: one card is given a council of its own, three to look
    // each when ready and two of them to approve, decided once all three
    // have marked it. Its row is written, and nothing else is done.
    let before = rig.mark();
    let answer = set(&rig, &council, json!({ "seats": 3, "needed": 2, "seating": "each" })).await;
    assert_eq!(
        (&answer["seats"], &answer["needed"], &answer["seating"]),
        (&json!(3), &json!(2), &json!("each"))
    );
    assert_eq!(
        under(&rig, &council).await,
        [
            ("seats".into(), json!(3), "card".into()),
            ("needed".into(), json!(2), "card".into()),
            ("picks".into(), json!("first"), "default".into()),
            ("seating".into(), json!("each"), "card".into()),
            ("decides".into(), json!("all"), "default".into()),
        ]
    );
    // The other is reviewed as its column says.
    let theirs = under(&rig, &plain).await;
    assert_eq!(theirs[0], ("seats".into(), json!(1), "column".into()));
    assert_eq!(theirs[3], ("seating".into(), json!("together"), "default".into()));

    let_go(&work).await;
    moved(&rig, &council, "review", 0).await;
    moved(&rig, &plain, "review", 0).await;

    // The other card is looked at by one, as its column says, and goes on
    // while the council's three are still looking.
    let theirs = reviewer_of(&rig, &plain, before).await;
    let_go(&holds[REVIEWERS.iter().position(|who| *who == theirs).unwrap()]).await;
    let passed = rig.event("review.passed", |event| event.data["card"] == "shop-2").await;
    assert_eq!((&passed.data["seats"], &passed.data["approved"]), (&json!(1), &json!(1)));
    moved(&rig, &plain, "done", 0).await;
    assert_eq!(card(&rig, &council).await["status"], "review");

    // The card with its council waits for it, saying so, each seat of it
    // another of the role.
    assert_eq!(card(&rig, &council).await["more"]["waiting"], "the council: 0 of 3 marked, 2 to approve");
    let seated = seated(&rig, &council, 3, before).await;
    let mut apart = seated.clone();
    apart.sort();
    apart.dedup();
    assert_eq!(apart.len(), 3, "{seated:?}");

    // Each marks it in its own time; nothing is decided until the third.
    for (nth, who) in seated.iter().enumerate() {
        let decided = rig.count_of("review.passed").await;
        assert_eq!(decided, 1, "nothing decided of the council before its {nth}th mark");
        let_go(&holds[REVIEWERS.iter().position(|one| one == who).unwrap()]).await;
        let marks = mark(&rig, &council, nth + 1).await;
        assert_eq!(marks.len(), nth + 1);
        assert_eq!(marks[nth].data["by"], who.as_str());
    }
    let passed = rig.event("review.passed", |event| event.data["card"] == "shop-1").await;
    assert_eq!(
        (&passed.data["seats"], &passed.data["approved"]),
        (&json!(3), &json!(3)),
        "{:?}",
        passed.data
    );
    moved(&rig, &council, "done", 0).await;
    let said = lines(&rig, &council).await;
    assert_eq!(said.iter().filter(|line| line.contains(" marked it: approve")).count(), 3, "{said:?}");
    assert!(
        said.iter().any(|line| line
            .starts_with("it is reviewed by 3 seats (this card's), 2 of them to approve (this card's)")),
        "{said:?}"
    );
    assert!(
        said.iter().any(|line| line == "it waits its turn: the council: 0 of 3 marked, 2 to approve"),
        "{said:?}"
    );

    // Nothing was applied again and the daemon never started again; the
    // other card's history says nothing of councils.
    for topic in ["system.started", "fleet.arranged", "stage.taken", "instance.updated", "review.arranged"] {
        assert!(since(&rig, before, topic).await.is_empty(), "{topic}");
    }
    let plain_said = lines(&rig, &plain).await;
    assert!(
        !plain_said.iter().any(|line| line.contains("council") || line.contains("marked it")),
        "{plain_said:?}"
    );
}

#[tokio::test]
async fn a_councils_policy_changed_between_marks_asks_a_seat_added_calls_off_one_taken_away_and_weighs_again()
{
    let (rig, at) = rig().await;
    for who in REVIEWERS {
        held(&at, who);
    }
    shop(&rig, json!({ "workers": 1, "reviewers": 4, "seats": 1 })).await;
    let id = add(&rig, "Add a cart", &[]).await;
    set(&rig, &id, json!({ "seats": 3, "needed": 3, "seating": "each" })).await;
    let before = rig.mark();
    move_card(&rig, &id, "ready", None).await;
    moved(&rig, &id, "review", 0).await;
    let seated = seated(&rig, &id, 3, before).await;
    let_go(&hold_of(&at, &seated[0])).await;
    mark(&rig, &id, 1).await;

    // Between the first mark and the second: two seats now, one to approve,
    // decided as soon as enough have. The third, not having marked, is
    // called off; it is weighed again on the one mark there is, and passes.
    let changed = rig.mark();
    set(&rig, &id, json!({ "seats": 2, "needed": 1, "decides": "enough" })).await;
    let passed = rig.event("review.passed", |event| event.data["card"] == "shop-1").await;
    assert_eq!(
        (&passed.data["seats"], &passed.data["approved"]),
        (&json!(2), &json!(1)),
        "{:?}",
        passed.data
    );
    assert!(passed.seq > changed);
    moved(&rig, &id, "done", 0).await;
    let said = lines(&rig, &id).await;
    assert!(
        said.iter().any(|line| line
            .starts_with("it is reviewed by 2 seats (this card's), 1 of them to approve (this card's)")),
        "{said:?}"
    );
    // The seats taken away are no longer looking: their turns were called off.
    let cut = since(&rig, changed, "agent.turn.finished").await;
    assert!(cut.iter().any(|event| event.data["called_off"] == true), "{cut:?}");
    assert_eq!(mark(&rig, &id, 1).await.len(), 1);
}

#[tokio::test]
async fn a_column_change_reaches_a_council_that_does_not_say_the_field_itself_and_passes_by_one_that_does() {
    let (rig, at) = rig().await;
    for who in REVIEWERS {
        held(&at, who);
    }
    shop(&rig, json!({ "workers": 2, "reviewers": 4, "seats": 2 })).await;
    // The column takes its seats each and decides once all have marked.
    change(&rig, "stages", "review", json!({ "seating": "each", "decides": "all" })).await;
    let (own, column) = (add(&rig, "Add a cart", &[]).await, add(&rig, "Add a till", &[]).await);
    set(&rig, &own, json!({ "seats": 2, "needed": 2 })).await;
    assert_eq!(
        under(&rig, &own).await,
        [
            ("seats".into(), json!(2), "card".into()),
            ("needed".into(), json!(2), "card".into()),
            ("picks".into(), json!("first"), "default".into()),
            ("seating".into(), json!("each"), "column".into()),
            ("decides".into(), json!("all"), "column".into()),
        ]
    );
    move_card(&rig, &own, "ready", None).await;
    move_card(&rig, &column, "ready", None).await;
    moved(&rig, &own, "review", 0).await;
    moved(&rig, &column, "review", 0).await;
    let (mine, theirs) = (seated(&rig, &own, 2, 0).await, seated(&rig, &column, 2, 0).await);

    // One seat fewer on the column while both wait for their councils: the
    // card that says its own seats keeps two; the other has one, and its
    // second seat is called off having not marked.
    let changed = rig.mark();
    change(&rig, "stages", "review", json!({ "seats": 1 })).await;
    let told =
        rig.event("card.council", move |event| event.seq > changed && event.data["card"] == "shop-2").await;
    assert!(told.data["said"].as_str().unwrap().contains("seat 2 called off"), "{:?}", told.data);
    let said = since(&rig, changed, "card.council").await;
    assert!(said.iter().all(|event| event.data["card"] != "shop-1"), "{said:?}");

    for who in [&mine[0], &mine[1], &theirs[0]] {
        let_go(&hold_of(&at, who)).await;
    }
    let passed = rig.event("review.passed", |event| event.data["card"] == "shop-2").await;
    assert_eq!(passed.data["seats"], 1);
    let passed = rig.event("review.passed", |event| event.data["card"] == "shop-1").await;
    assert_eq!((&passed.data["seats"], &passed.data["approved"]), (&json!(2), &json!(2)));
}

/// A card with a review of three seated together in session, of a column
/// that says `in_flight`, given a policy of its own of one seat.
async fn in_session(in_flight: &str) -> (Rig, PathBuf, String, u64) {
    let (rig, at) = rig().await;
    let holds: Vec<PathBuf> = REVIEWERS[..3].iter().map(|who| held(&at, who)).collect();
    shop(&rig, json!({ "workers": 1, "reviewers": 3, "in_flight": in_flight })).await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    for who in &REVIEWERS[..3] {
        looking(&rig, who, 0).await;
    }
    let before = rig.mark();
    set(&rig, &id, json!({ "seats": 1, "needed": 1 })).await;
    drop(holds);
    (rig, at, id, before)
}

#[tokio::test]
async fn a_cards_policy_changed_while_its_review_is_in_session_lets_it_finish_as_begun_where_its_row_says_finish()
 {
    let (rig, at, id, before) = in_session("finish").await;
    let told = rig.event("review.arranged", move |event| event.seq > before).await;
    assert_eq!((&told.data["card"], &told.data["in_flight"]), (&json!(id), &json!("finish")));
    for who in &REVIEWERS[..3] {
        let_go(&hold_of(&at, who)).await;
    }
    let passed = rig.event("review.passed", |_| true).await;
    assert_eq!(passed.data["seats"], 3, "the review in session finishes as it was begun");
    moved(&rig, &id, "done", 0).await;
    assert_eq!(rig.count_of("review.passed").await, 1);
}

#[tokio::test]
async fn a_cards_policy_changed_while_its_review_is_in_session_begins_it_again_the_new_way_where_its_row_says_restart()
 {
    let (rig, at, id, before) = in_session("restart").await;
    let stopped =
        rig.event("agent.turn.finished", move |event| event.seq > before && event.data["ok"] == false).await;
    assert_eq!(stopped.data["called_off"], true, "{stopped:?}");
    let again = reviewer_of(&rig, &id, stopped.seq).await;
    let_go(&hold_of(&at, &again)).await;
    let passed = rig.event("review.passed", |_| true).await;
    assert_eq!((&passed.data["seats"], &passed.data["by"]), (&json!(1), &json!(again)));
    moved(&rig, &id, "done", 0).await;
    assert_eq!(rig.count_of("review.passed").await, 1, "the review that was stopped decided nothing");
}

#[tokio::test]
async fn seats_taken_each_and_seats_taken_together_come_to_the_same_verdict_on_the_same_work() {
    let (rig, _) = rig().await;
    shop(&rig, json!({ "workers": 2, "reviewers": 3, "seats": 1 })).await;
    let (each, together) = (add(&rig, "Add a cart", &[]).await, add(&rig, "Add a till", &[]).await);
    set(&rig, &each, json!({ "seats": 3, "needed": 2, "seating": "each", "decides": "all" })).await;
    set(&rig, &together, json!({ "seats": 3, "needed": 2, "seating": "together", "decides": "all" })).await;
    move_card(&rig, &each, "ready", None).await;
    move_card(&rig, &together, "ready", None).await;
    let of = |card: &'static str| move |event: &kernel::Event| event.data["card"] == card;
    let (a, b) =
        (rig.event("review.passed", of("shop-1")).await, rig.event("review.passed", of("shop-2")).await);
    for field in ["seats", "approved", "against"] {
        assert_eq!(a.data[field], b.data[field], "{field}: {:?} against {:?}", a.data, b.data);
    }
    assert_eq!(a.data["approved"], 3, "all three are waited for, either way");
    moved(&rig, &each, "done", 0).await;
    moved(&rig, &together, "done", 0).await;
    // Seated each, three seats of their own; together, one review of three.
    let each_seats = rig.count_of("card.marked").await;
    assert_eq!(each_seats, 3);
}

#[tokio::test]
async fn a_cards_policy_takes_what_changing_the_card_takes_and_its_columns_what_changing_the_stage_row_takes()
{
    let (rig, _) = rig().await;
    shop(&rig, json!({})).await;
    let id = add(&rig, "Add a cart", &[]).await;
    let board_only =
        crate::held::key(&rig, &["board:read", "board:write", "records:read", "records:write"]).await;
    let card_changed = json!({ "fields": { "seats": 3, "seating": "each" } });
    let (status, answer) = rig
        .call(Method::PATCH, &format!("/api/board/items/{id}"), Some(&board_only), Some(card_changed))
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!((&answer["seats"], &answer["seating"]), (&json!(3), &json!("each")));

    // The column's is the stage row's, which takes what changing the fleet's tables takes.
    let row = crate::fleets::row(&rig, "stages", "review").await;
    let column_changed = json!({ "fields": { "seating": "each" } });
    let (status, answer) = rig
        .call(Method::PATCH, &format!("/api/records/{row}"), Some(&board_only), Some(column_changed))
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");
    assert!(crate::held::said(&answer).contains("agents:write"), "{answer}");

    // And whoever may not change the card may not give it a policy.
    let reader = crate::held::key(&rig, &["board:read"]).await;
    let (status, answer) = rig
        .call(
            Method::PATCH,
            &format!("/api/board/items/{id}"),
            Some(&reader),
            Some(json!({ "fields": { "seats": 1 } })),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");
    assert_eq!(card(&rig, &id).await["seats"], 3);
}
