//! A card passed from a told line is approved in the write of what
//! follows the approval, the press or the move its part says
//! (`studio::Approval`, `told::press`): stopped as the approval is said,
//! a daemon started again has the card approved and pressed or moved, or
//! neither; and somebody else changing the card in between leaves no
//! approval with nothing after it.

use std::future::Future;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use kernel::{ErrorKind, Principal};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, card, shop_with};
use crate::lanes::{history, move_card};
use crate::reviewed::{TOLD, fleet, line, press};

/// A shop whose staging offers Signed, two cards there, and the owner
/// told of them: the first part's cards have Signed pressed on them once
/// passed, the second's go to `done`. The line, and the two cards.
async fn told(rig: &Rig) -> (String, String, String) {
    shop_with(rig, &["draft", "ready", "doing", "staging", "done"], fleet()).await;
    let row = json!({ "title": "Signed", "column": "staging", "says": "signed it" });
    crate::fleets::add_row(rig, "actions", row).await;
    let (cart, shelf) = (add(rig, "Fix the cart", &[]).await, add(rig, "Add a shelf", &[]).await);
    move_card(rig, &cart, "staging", None).await;
    move_card(rig, &shelf, "staging", None).await;
    let said = json!({
        "to": ["applier"],
        "parts": [
            { "kind": "cards", "column": "staging", "pass_press": "signed" },
            { "kind": "cards", "column": "staging", "pass_to": "done" },
        ],
    });
    let body = json!({ "source": TOLD, "project": "shop", "key": "told", "params": said, "wait": true });
    assert_eq!(rig.send("/api/apply", body).await["finished"]["status"], "ok");
    (line(rig, &rig.token).await, cart, shelf)
}

/// How many times a card has been said to be approved.
async fn approvals(rig: &Rig, id: &str) -> usize {
    let query = journal::EventQuery { topics: "card.approved".into(), ..Default::default() };
    rig.said(query).await.iter().filter(|event| event.data["card"] == id).count()
}

/// Whether what a pass of the card's part is followed by was done: Signed
/// pressed on it (part 1), or the card moved to `done` (part 2).
fn followed(part: usize, card: &Value) -> bool {
    match part {
        1 => card["pressed"] != json!([]),
        _ => card["status"] == "done",
    }
}

#[tokio::test]
async fn a_daemon_stopped_as_a_card_passed_from_a_told_line_is_approved_has_it_approved_and_pressed_or_moved_or_neither()
 {
    let (mut rig, _) = crate::fleets::rig().await;
    let (mine, cart, shelf) = told(&rig).await;
    for (part, id) in [(1, &cart), (2, &shelf)] {
        let journal = rig.node().app.journal.clone();
        let approved = id.clone();
        journal.shut_after(move |event| {
            event.topic == "card.approved" && event.data["card"] == approved.as_str()
        });
        // Whoever asks anything once the journal has shut is never answered.
        tokio::select! {
            _ = press(&rig, &rig.token, &mine, part, id, "pass", "") => {}
            () = journal.shut() => {}
        }
        crate::soon(&format!("the daemon to stop as {id} is approved"), journal.shut()).await;
        rig.restart().await;

        let (approved, now) = (approvals(&rig, id).await, card(&rig, id).await);
        assert!(approved <= 1, "part {part}: approved {approved} times");
        assert_eq!(
            approved == 1,
            followed(part, &now),
            "part {part}: approved {approved} times, and now {now}"
        );
        if approved == 0 {
            let passed = press(&rig, &rig.token, &mine, part, id, "pass", "").await;
            assert_eq!(passed.0, reqwest::StatusCode::OK, "{}", passed.1);
        }
        history(&rig, id, "Ada approved it").await;
    }
    history(&rig, &cart, "Ada signed it").await;
    assert_eq!(card(&rig, &shelf).await["status"], "done");
}

/// What a future comes to when it is first asked, where it has come to
/// anything: for what is done where nothing may be waited for.
fn at_once<T>(work: impl Future<Output = T>) -> Option<T> {
    let mut work = std::pin::pin!(work);
    match work.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(came) => Some(came),
        Poll::Pending => None,
    }
}

#[tokio::test]
async fn a_card_changed_by_somebody_else_as_it_is_passed_from_a_told_line_is_approved_only_with_what_follows()
{
    let (rig, _) = crate::fleets::rig().await;
    let rig = &rig;
    let (mine, cart, shelf) = told(rig).await;
    let app = &rig.node().app;

    // Somebody else takes the card's turn as its approval is kept, where
    // nobody holds it then, and moves it back to doing while holding it.
    let held = Arc::new(Mutex::new(None));
    let (turned, collections, at) = (held.clone(), app.studio.collections.clone(), cart.clone());
    app.journal.shut_after(move |event| {
        if event.topic == "card.approved" && event.data["card"] == at.as_str() {
            *turned.lock().unwrap() = at_once(collections.changing(&at));
        }
        false
    });
    let other = async {
        rig.event("card.approved", |event| event.data["card"] == cart.as_str()).await;
        let turn = held.lock().unwrap().take();
        if let Some(turn) = turn {
            let (board, mut record) = app.studio.collections.record(&cart).await.unwrap();
            record.data.insert("status".into(), json!("doing"));
            app.studio.collections.put(&board, record).await.unwrap();
            drop(turn);
        }
    };
    let (passed, ()) = tokio::join!(press(rig, &rig.token, &mine, 1, &cart, "pass", ""), other);
    let now = card(rig, &cart).await;
    assert_eq!(approvals(rig, &cart).await == 1, followed(1, &now), "{passed:?}, and now {now}");
    assert_eq!(passed.0, reqwest::StatusCode::OK, "{}", passed.1);

    // And a pass of a card as it was seen before it was moved, though it
    // is back where it was seen, approves, presses and moves nothing.
    let seen = app.studio.board.get(&shelf).await.unwrap();
    move_card(rig, &shelf, "doing", None).await;
    move_card(rig, &shelf, "staging", None).await;
    let mark = rig.mark();
    let approval = studio::Approval { words: "", seen: &seen, looked: None };
    let owner = Principal::system();
    let pressing = app.studio.board.press(&shelf, ("signed", false), &owner, (None, None, Some(&approval)));
    let moving = app.studio.board.move_approved(&shelf, "done", &owner, "system", &approval);
    let alone = app.studio.board.approve(&shelf, &owner, None, &approval);
    for refused in [pressing.await.map(drop), moving.await.map(drop), alone.await] {
        let refused = refused.unwrap_err();
        assert_eq!(refused.kind, ErrorKind::Conflict, "{refused}");
        assert!(
            refused.message.contains("was moved since it was looked at: it is in `staging` now"),
            "{refused}"
        );
    }
    // What `std/cards` writes on the card after its moves (`taken`) may
    // come after the mark; nothing of what was refused does.
    for topic in ["card.approved", "board.item.pressed", "board.item.moved"] {
        let query = journal::EventQuery { after: mark, topics: topic.into(), ..Default::default() };
        let said = rig.said(query).await;
        assert!(
            said.iter()
                .all(|event| event.data["card"] != shelf.as_str() && event.data["id"] != shelf.as_str()),
            "{topic} was said: {said:?}"
        );
    }
    let now = card(rig, &shelf).await;
    assert_eq!((&now["status"], &now["pressed"]), (&json!("staging"), &json!([])), "{now}");
}
