//! A card sent back to another column than the one cards are in while
//! they are in hand.
//!
//! Where a card that did not pass goes is a row's to say (`fail` of the
//! stage that reviews), and the row may say the column the stage that
//! works takes its cards from. Sent there, by the fleet's own reviewers
//! or by a person, the card is that stage's again: it is taken up as a
//! card that was sent back, by the agent that had it, told what was
//! said; and it has gone round once more, which its row counts, so that
//! what caps a loop between agents reads the same number whichever
//! column a card goes back to.

use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, card, given, rig, says, shop};
use crate::lanes::{history, history_with, move_card, moved};
use crate::reviewed::{TOLD, line, press};

/// The fleet's two stages, where the one that reviews sends a card that
/// did not pass back to the column the other works from.
fn back_to_ready() -> Value {
    json!([
        { "title": "work", "column": "ready", "does": "work", "role": "worker", "pass": "review" },
        {
            "title": "review", "column": "review", "does": "review", "role": "reviewer",
            "pass": "done", "fail": "ready", "rounds": 2, "merge": true,
        },
    ])
}

/// Waits until a card's row has counted its being sent back, after
/// `after` in the journal: how often it then says.
async fn counted(rig: &Rig, id: &str, after: u64) -> Value {
    let its = id.to_string();
    rig.event("board.item.updated", move |event| {
        event.seq > after && event.data["id"] == its.as_str() && event.data["changed"] == json!(["rounds"])
    })
    .await;
    card(rig, id).await["more"]["rounds"].clone()
}

#[tokio::test]
async fn a_card_its_reviewers_send_back_to_the_column_it_is_worked_from_is_counted_and_given_to_its_worker_again()
 {
    let (rig, at) = rig().await;
    shop(&rig, json!({ "stages": back_to_ready() })).await;
    says(&at, "shop-reviewer-1", "The total is wrong.", "send_back");
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;

    // Worked, looked at and sent back: to where it is worked from, as
    // the row says, and not to where cards are in hand.
    let reviewed = moved(&rig, &id, "review", 0).await;
    let back = moved(&rig, &id, "ready", reviewed).await;
    assert_eq!(counted(&rig, &id, reviewed).await, 1);

    // It goes round as often as the row allows, counted each time, and
    // is then left in review for a person.
    let reviewed = moved(&rig, &id, "review", back).await;
    let back = moved(&rig, &id, "ready", reviewed).await;
    assert_eq!(counted(&rig, &id, reviewed).await, 2);
    moved(&rig, &id, "review", back).await;
    let its = id.clone();
    let left = rig.event("card.left", move |event| event.data["card"] == its.as_str()).await;
    assert_eq!(left.data["rounds"], 2);

    // The worker did it, and was given it again each time it came back,
    // told what whoever looked had said.
    let worked = given(&rig, "shop-worker-1").await;
    assert_eq!(worked.len(), 3, "{worked:?}");
    for again in &worked[1..] {
        assert!(
            again.starts_with("This card was sent back, for you to take up again")
                && again.contains("shop-reviewer-1: The total is wrong."),
            "{again}"
        );
    }
    assert_eq!(given(&rig, "shop-reviewer-1").await.len(), 2, "it was looked at once it was left");
    let line = "Shop conductor moved it from review to ready, saying: shop-reviewer-1: The total is wrong.";
    let said = history_with(&rig, &id, line, 2).await;
    assert_eq!(said.iter().filter(|one| one.as_str() == line).count(), 2, "{said:?}");
    let is = card(&rig, &id).await;
    assert_eq!((&is["status"], &is["more"]["rounds"]), (&json!("review"), &json!(2)));
}

#[tokio::test]
async fn a_card_a_person_sends_back_where_its_stage_says_is_counted_and_given_to_its_worker_again() {
    let (rig, _) = rig().await;
    // Nobody reviews: a worked card waits in review for a person.
    shop(&rig, json!({ "reviewers": 0, "stages": back_to_ready() })).await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let reviewed = moved(&rig, &id, "review", 0).await;

    // Somebody sends it back, as the client does: to where the row of
    // the stage that has it says, with what is wrong.
    move_card(&rig, &id, "ready", Some("The total is wrong when the cart is empty.")).await;
    assert_eq!(counted(&rig, &id, reviewed).await, 1);
    moved(&rig, &id, "review", reviewed).await;
    let worked = given(&rig, "shop-worker-1").await;
    assert_eq!(worked.len(), 2, "{worked:?}");
    assert!(
        worked[1].starts_with("This card was sent back, for you to take up again")
            && worked[1].contains("The total is wrong when the cart is empty."),
        "{}",
        worked[1]
    );
}

/// Moves a card as its owner does, giving it `give` more rounds than its
/// stage allows, and saying `note` as it goes if anything.
async fn give(rig: &Rig, id: &str, column: &str, give: u64, note: Option<&str>) -> Value {
    let body = json!({ "status": column, "note": note, "give": give });
    let (status, moved) = rig
        .call(reqwest::Method::PATCH, &format!("/api/board/items/{id}"), Some(&rig.token), Some(body))
        .await;
    assert_eq!(status, reqwest::StatusCode::OK, "{moved}");
    moved
}

#[tokio::test]
async fn a_card_left_after_being_sent_back_as_often_as_allowed_and_sent_back_once_more_by_a_person_is_worked_again_with_exactly_their_words()
 {
    let (rig, at) = rig().await;
    shop(&rig, json!({ "rounds": 1 })).await;
    says(&at, "shop-reviewer-1", "The total is wrong.", "send_back");
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let its = id.clone();
    let left = rig.event("card.left", move |event| event.data["card"] == its.as_str()).await;
    assert_eq!(left.data["rounds"], 1, "{left:?}");
    assert_eq!(left.data["words"], "shop-reviewer-1: The total is wrong.", "{left:?}");

    // Somebody gives it one more round, sending it back to its worker.
    let moved = give(&rig, &id, "doing", 1, Some("Check the empty cart first.")).await;
    assert_eq!(moved["given"], 1, "{moved}");

    // It is worked again, told what they said and that alone; looked at once more, where it would have been left at once;
    // sent back once more and then left, its one round spent.
    let its = id.clone();
    let again =
        rig.event("card.left", move |event| event.seq > left.seq && event.data["card"] == its.as_str()).await;
    assert_eq!(again.data["rounds"], 2, "{again:?}");
    let worked = given(&rig, "shop-worker-1").await;
    assert_eq!(worked.len(), 4, "{worked:?}");
    assert!(
        worked[2].starts_with("This card was sent back, for you to take up again")
            && worked[2].contains("Check the empty cart first.")
            && !worked[2].contains("The total is wrong."),
        "{}",
        worked[2]
    );
    assert_eq!(given(&rig, "shop-reviewer-1").await.len(), 2, "looked at once more, and no more");
    let is = card(&rig, &id).await;
    assert_eq!(
        (&is["status"], &is["more"]["rounds"], &is["given"]),
        (&json!("review"), &json!(2), &json!(1))
    );
    let line = "Ada moved it from review to doing with 1 more round, saying: Check the empty cart first.";
    history(&rig, &id, line).await;
}

#[tokio::test]
async fn a_card_given_one_more_round_by_a_move_the_daemon_stopped_after_is_worked_and_looked_at_once_more() {
    let (mut rig, at) = rig().await;
    shop(&rig, json!({ "rounds": 1 })).await;
    says(&at, "shop-reviewer-1", "The total is wrong.", "send_back");
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let its = id.clone();
    let left = rig.event("card.left", move |event| event.data["card"] == its.as_str()).await;

    // Stopped as the move that gives it is written and said, before
    // anything has heard it.
    let journal = rig.node().app.journal.clone();
    journal.shut_after(|event| event.topic == "board.item.moved" && event.data["given"] == 1);
    // The move is never answered: what answers it reads the card again,
    // as its mover may see it, after the place.
    tokio::select! {
        _ = give(&rig, &id, "doing", 1, None) => {}
        () = journal.shut() => {}
    }
    rig.shut("as the move that gives the card is said").await;
    rig.restart().await;

    // It is worked again, told what it was last sent back with, and
    // looked at once more before it is left again: given once, and not
    // counted as a sending back.
    let its = id.clone();
    let again =
        rig.event("card.left", move |event| event.seq > left.seq && event.data["card"] == its.as_str()).await;
    assert_eq!(again.data["rounds"], 2, "{again:?}");
    let worked = given(&rig, "shop-worker-1").await;
    assert_eq!(worked.len(), 4, "{worked:?}");
    assert!(
        worked[2].contains("When it was last sent back: shop-reviewer-1: The total is wrong."),
        "{}",
        worked[2]
    );
    assert_eq!(given(&rig, "shop-reviewer-1").await.len(), 2);
    let is = card(&rig, &id).await;
    assert_eq!((&is["more"]["rounds"], &is["given"]), (&json!(2), &json!(1)));
}

#[tokio::test]
async fn a_card_out_of_rounds_failed_by_a_person_in_a_message_is_worked_again_with_exactly_their_words_and_an_agents_fail_gives_no_round()
 {
    // Card 1696: failed as it was, a card sent back as often as its stage allows was left for a person again at once.
    let (rig, at) = rig().await;
    shop(&rig, json!({ "rounds": 1 })).await;
    says(&at, "shop-reviewer-1", "The total is wrong.", "send_back");
    let invited = rig.send("/api/agent/invite", json!({ "name": "scout", "template": "helper" })).await;
    let body = json!({ "invitation": invited["invitation"] });
    let (_, joined) = rig.call(reqwest::Method::POST, "/api/agent/join", None, Some(body)).await;
    let scout = joined["token"].as_str().expect("an agent that joined").to_string();

    let id = add(&rig, "Add a cart", &[]).await;
    let labelled = json!({ "labels": ["told"] });
    let path = format!("/api/board/items/{id}");
    rig.call(reqwest::Method::PATCH, &path, Some(&rig.token), Some(labelled)).await;
    move_card(&rig, &id, "ready", None).await;
    let its = id.clone();
    let left = rig.event("card.left", move |event| event.data["card"] == its.as_str()).await;
    assert_eq!(left.data["rounds"], 1, "{left:?}");

    let parts = json!([{ "kind": "cards", "project": "shop", "label": "told", "fail_to": "doing" }]);
    let params = json!({ "to": ["applier", "agent:scout"], "parts": parts });
    let body = json!({ "source": TOLD, "project": "shop", "key": "told", "params": params, "wait": true });
    let applied = rig.send("/api/apply", body).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");

    // By an agent: it goes back given nothing, is worked, and is left again at once, its reviewer not asked.
    let theirs = line(&rig, &scout).await;
    let (status, said) = press(&rig, &scout, &theirs, 1, &id, "fail", "Count it again.").await;
    assert_eq!(status, reqwest::StatusCode::OK, "{said}");
    assert!(said.contains(r#""given":0"#), "{said}");
    let its = id.clone();
    let again =
        rig.event("card.left", move |event| event.seq > left.seq && event.data["card"] == its.as_str()).await;
    assert_eq!(given(&rig, "shop-reviewer-1").await.len(), 1, "looked at no more: {again:?}");
    assert_eq!(card(&rig, &id).await["given"], json!(0));

    // By a person: given what it has not got, worked again told their words alone, and looked at once more.
    let before = given(&rig, "shop-worker-1").await.len();
    let mine = line(&rig, &rig.token).await;
    let (status, said) = press(&rig, &rig.token, &mine, 1, &id, "fail", "The empty cart says nothing.").await;
    assert_eq!(status, reqwest::StatusCode::OK, "{said}");
    assert!(said.contains(r#""given":2"#), "what it lacks, sent back past its limit by the agent: {said}");
    let its = id.clone();
    rig.event("card.left", move |event| event.seq > again.seq && event.data["card"] == its.as_str()).await;
    assert_eq!(given(&rig, "shop-reviewer-1").await.len(), 2, "looked at once more");
    let worked = given(&rig, "shop-worker-1").await;
    assert!(
        worked[before].starts_with("This card was sent back, for you to take up again")
            && worked[before].contains("The empty cart says nothing.")
            && !worked[before].contains("The total is wrong.")
            && !worked[before].contains("Count it again."),
        "{}",
        worked[before]
    );
}

#[tokio::test]
async fn a_card_approved_or_sent_back_by_a_person_where_a_stage_reviews_says_so_in_one_line_and_not_that_they_moved_it()
 {
    let (rig, _) = rig().await;
    // Nobody reviews: a worked card waits in review for a person.
    shop(&rig, json!({ "reviewers": 0 })).await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let reviewed = moved(&rig, &id, "review", 0).await;
    let body = json!({ "status": "doing", "note": "The total is wrong.", "sent_back": true });
    let path = format!("/api/board/items/{id}");
    rig.call(reqwest::Method::PATCH, &path, Some(&rig.token), Some(body)).await;
    history(&rig, &id, "Ada sent it back to doing, saying: The total is wrong.").await;
    moved(&rig, &id, "review", reviewed).await;

    let done = rig.send(&format!("{path}/approve"), json!({})).await;
    assert_eq!((&done["did"]["moved"], &done["card"]["status"]), (&json!("done"), &json!("done")), "{done}");
    history(&rig, &id, "Ada approved it, and it went to done").await;
    // Both events are kept, the approval and the move, and neither says that she moved it.
    let kept = rig.read(&format!("/api/records/{id}/history")).await;
    let kept = kept["history"].as_array().unwrap();
    assert!(kept.iter().any(|line| line["topic"] == "card.approved"), "{kept:?}");
    assert!(
        !kept.iter().any(|line| line["said"].as_str().unwrap().starts_with("Ada moved it from review")),
        "{kept:?}"
    );
}

#[tokio::test]
async fn an_agent_cannot_give_extra_rounds_with_a_board_move() {
    let (rig, _) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    let id = add(&rig, "Add a cart", &[]).await;
    let agent = crate::outsideworkers::joined(&rig, "scout").await;
    let path = format!("/api/board/items/{id}");
    let body = json!({"status":"review", "give":"1", "title":"Changed"});
    let (status, answer) = rig.call(reqwest::Method::PATCH, &path, Some(&agent), Some(body)).await;
    assert_eq!(status, reqwest::StatusCode::FORBIDDEN, "{answer}");
    let unchanged = card(&rig, &id).await;
    assert_eq!(unchanged["title"], "Add a cart");
    assert_eq!(unchanged["status"], "draft");
    let body = json!({"status":"review", "give":0});
    let (status, answer) = rig.call(reqwest::Method::PATCH, &path, Some(&agent), Some(body)).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{answer}");
}
