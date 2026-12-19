//! What a told line says each card it lists came to, whichever door it was
//! decided at: in the list, on the card's own page, by a move by hand; a
//! card brought back is asked about again; and the line is answered once
//! none is left. What it comes to is worked out in `kernel::parts`, with
//! its cases; here it is read from a node, with the history it keeps.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::lanes::{history, move_card};
use crate::reviewed::{TOLD, line, press};

/// A project `shop` with a board and no fleet, and its cards in `review`, each holding the label `round-1`.
async fn shop(rig: &Rig, titles: &[&str]) -> Vec<String> {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
    let mut cards = Vec::new();
    for title in titles {
        let said = json!({ "title": title, "status": "review", "labels": ["round-1"] });
        let card = rig.send("/api/board/shop/items", said).await;
        cards.push(card["id"].as_str().unwrap().to_string());
    }
    cards
}

/// Tells the rig's owner with one part of cards: its line.
async fn told(rig: &Rig, key: &str, part: Value) -> String {
    let said = json!({ "to": ["applier"], "parts": [part] });
    let body = json!({ "source": TOLD, "project": "shop", "key": key, "params": said, "wait": true });
    let applied = rig.send("/api/apply", body).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    line(rig, &rig.token).await
}

/// What the line says of its one part.
async fn read(rig: &Rig, line: &str) -> Value {
    rig.read(&format!("/api/inbox/{line}/parts")).await
}

/// What each card of the line's one part came to: the verdict, who, why and whether it stands, and whether it waits.
fn came(read: &Value) -> Vec<(String, bool, bool)> {
    let cards = read["parts"][0]["cards"].as_array().unwrap_or_else(|| panic!("{read}"));
    let each = cards.iter().map(|card| {
        let decided = &card["decided"];
        let said = match decided["verdict"].as_str() {
            Some(verdict) => {
                format!(
                    "{verdict} {}: {}",
                    decided["who"].as_str().unwrap(),
                    decided["why"].as_str().unwrap()
                )
            }
            None => String::new(),
        };
        (said, decided["stands"] == true, card["waits"] == true)
    });
    each.collect()
}

fn says(verdict: &str, stands: bool, waits: bool) -> (String, bool, bool) {
    (verdict.to_string(), stands, waits)
}

#[tokio::test]
async fn a_told_line_says_what_each_of_its_cards_came_to_whichever_door_decided_it_and_how_many_are_left() {
    let rig = &Rig::new().await;
    let cards = shop(rig, &["Fix the cart", "Add a shelf", "Label it", "Paint it"]).await;
    let [cart, shelf, label, paint] = [&cards[0], &cards[1], &cards[2], &cards[3]];
    let mine = told(rig, "column", json!({ "kind": "cards", "column": "review", "fail_to": "doing" })).await;
    let open = says("", false, true);

    // Nobody decided anything: all of them are left.
    let all = read(rig, &mine).await;
    assert_eq!(came(&all), vec![open.clone(); 4]);
    assert_eq!((&all["parts"][0]["left"], &all["answered"]), (&json!(4), &json!(false)), "{all}");

    // Passed and failed in the list: the passed one stays in its column and says so.
    assert_eq!(press(rig, &rig.token, &mine, 1, cart, "pass", "").await.0, StatusCode::OK);
    assert_eq!(press(rig, &rig.token, &mine, 1, shelf, "fail", "It leans.").await.0, StatusCode::OK);
    history(rig, cart, "Ada approved it, and it stays in review").await;
    history(rig, shelf, "Ada sent it back to doing, saying: It leans.").await;
    // Sent back from its own page, which is a move with what is wrong.
    let (status, answer) = rig
        .call(
            Method::PATCH,
            &format!("/api/board/items/{label}"),
            Some(&rig.token),
            Some(json!({ "status": "doing", "note": "It is crooked." })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    history(rig, label, "Ada moved it from review to doing, saying: It is crooked.").await;
    let some = read(rig, &mine).await;
    let (passed, leans) = (says("pass Ada: ", true, false), says("fail Ada: It leans.", true, false));
    let crooked = says("fail Ada: It is crooked.", true, false);
    assert_eq!(came(&some), [passed.clone(), leans.clone(), crooked.clone(), open]);
    assert_eq!((&some["parts"][0]["left"], &some["answered"]), (&json!(1), &json!(false)), "{some}");

    // Moved by hand to somewhere no verdict sends one, it is decided nothing, and is not there to be: none is left.
    move_card(rig, paint, "done", None).await;
    history(rig, paint, "Ada moved it from review to done").await;
    let none = read(rig, &mine).await;
    assert_eq!(came(&none), [passed.clone(), leans, crooked.clone(), says("", false, false)]);
    assert_eq!((&none["parts"][0]["left"], &none["answered"]), (&json!(0), &json!(true)), "{none}");

    // Brought back, a card is asked about again, with what was said of it last; and passed, it says that.
    move_card(rig, shelf, "review", None).await;
    history(rig, shelf, "Ada moved it from doing to review").await;
    let again = read(rig, &mine).await;
    assert_eq!(came(&again)[1], says("fail Ada: It leans.", false, true));
    assert_eq!((&again["parts"][0]["left"], &again["answered"]), (&json!(1), &json!(false)), "{again}");
    assert_eq!(press(rig, &rig.token, &mine, 1, shelf, "pass", "").await.0, StatusCode::OK);
    history(rig, shelf, "Ada approved it, and it stays in review").await;
    let after = read(rig, &mine).await;
    assert_eq!(came(&after)[..3], [passed.clone(), passed, crooked]);
    assert_eq!(after["answered"], true, "{after}");
}

#[tokio::test]
async fn a_labels_card_is_failed_as_it_leaves_where_it_stood_when_the_line_was_told() {
    let rig = &Rig::new().await;
    let cards = shop(rig, &["Fix the cart", "Add a shelf"]).await;
    let mine = told(rig, "label", json!({ "kind": "cards", "label": "round-1", "fail_to": "doing" })).await;
    assert_eq!(came(&read(rig, &mine).await), vec![says("", false, true); 2]);

    // Listed still where it went, being of the label, it waits no more.
    move_card(rig, &cards[0], "doing", None).await;
    history(rig, &cards[0], "Ada moved it from review to doing").await;
    let some = read(rig, &mine).await;
    assert_eq!(came(&some), [says("fail Ada: ", true, false), says("", false, true)]);
    // Asked about again where it stands and failed there, it is kept as failed with why, and moved nowhere.
    let again = told(rig, "again", json!({ "kind": "cards", "label": "round-1", "fail_to": "doing" })).await;
    let said = press(rig, &rig.token, &again, 1, &cards[0], "fail", "It still leans.").await;
    assert_eq!(said.0, StatusCode::OK, "{}", said.1);
    let kept = history(rig, &cards[0], "Ada failed it, and it stays in doing, saying: It still leans.").await;
    assert!(!kept.iter().any(|line| line.contains("position")), "{kept:?}");
    assert_eq!(came(&read(rig, &again).await)[0], says("fail Ada: It still leans.", true, false));
    let event = rig.event("card.failed", |_| true).await;
    let told_of = (&event.data["card"], &event.data["words"], &event.data["stays"]);
    assert_eq!(told_of, (&json!(cards[0]), &json!("It still leans."), &json!("doing")), "{:?}", event.data);
    let board = rig.read(&format!("/api/records/{}", cards[0])).await;
    assert_eq!(board["data"]["status"], "doing", "{board}");
    // One that has not come that far is not moved on by being failed.
    move_card(rig, &cards[1], "draft", None).await;
    history(rig, &cards[1], "Ada moved it from review to draft").await;
    let early = press(rig, &rig.token, &again, 1, &cards[1], "fail", "Not yet.").await;
    assert_eq!(early.0, StatusCode::OK, "{}", early.1);
    history(rig, &cards[1], "Ada failed it, and it stays in draft, saying: Not yet.").await;

    move_card(rig, &cards[0], "review", None).await;
    history(rig, &cards[0], "Ada moved it from doing to review").await;
    // At the foot of its column, as a card brought back is.
    assert_eq!(came(&read(rig, &mine).await)[1], says("fail Ada: It still leans.", false, true));
}

/// Approves a card as its own page does: how it went, and what was done.
async fn approve(rig: &Rig, token: &str, card: &str) -> (StatusCode, Value) {
    rig.call(Method::POST, &format!("/api/board/items/{card}/approve"), Some(token), Some(json!({}))).await
}

#[tokio::test]
async fn a_card_approved_on_its_own_page_is_passed_as_the_line_that_asks_about_it_passes_one() {
    let rig = &Rig::new().await;
    let cards = shop(rig, &["Fix the cart", "Add a shelf", "Label it"]).await;
    let [cart, shelf, label] = [&cards[0], &cards[1], &cards[2]];
    // With no line asking about it, it is approved and stays.
    let (status, done) = approve(rig, &rig.token, cart).await;
    assert_eq!((status, &done["did"]), (StatusCode::OK, &json!({ "approved": true })), "{done}");
    history(rig, cart, "Ada approved it, and it stays in review").await;
    // Asked about, it goes where the line says one passed goes, and the line says it was passed.
    let part = json!({ "kind": "cards", "column": "review", "fail_to": "doing", "pass_to": "done" });
    let mine = told(rig, "column", part).await;
    let (status, done) = approve(rig, &rig.token, shelf).await;
    assert_eq!(
        (status, &done["did"]),
        (StatusCode::OK, &json!({ "approved": true, "moved": "done" })),
        "{done}"
    );
    history(rig, shelf, "Ada approved it").await;
    let some = read(rig, &mine).await;
    let open = says("", false, true);
    assert_eq!(came(&some), [open.clone(), says("pass Ada: ", true, false), open], "{some}");
    assert_eq!(some["parts"][0]["left"], 2, "{some}");
    // Whoever may not change the board approves nothing on it.
    let narrow = crate::kept::key(rig, &rig.token, &["inbox", "board:read"]).await;
    assert_eq!(approve(rig, &narrow, label).await.0, StatusCode::FORBIDDEN);
}

/// Does one thing with every card of a line: how it went, and what came of it.
async fn every(rig: &Rig, line: &str, body: Value) -> (StatusCode, Value) {
    rig.call(Method::POST, &format!("/api/inbox/{line}/cards"), Some(&rig.token), Some(body)).await
}

#[tokio::test]
async fn every_card_a_line_lists_is_commented_on_once_and_those_left_are_passed_or_failed_in_one_act() {
    let rig = &Rig::new().await;
    let cards = shop(rig, &["Fix the cart", "Add a shelf", "Label it"]).await;
    let [cart, shelf, label] = [&cards[0], &cards[1], &cards[2]];
    let mine = told(rig, "column", json!({ "kind": "cards", "column": "review", "fail_to": "doing" })).await;
    // Said once on each, whatever was decided of it.
    assert_eq!(press(rig, &rig.token, &mine, 1, cart, "pass", "").await.0, StatusCode::OK);
    history(rig, cart, "Ada approved it, and it stays in review").await;
    let (status, said) = every(rig, &mine, json!({ "do": "comment", "body": "Mind the price." })).await;
    assert_eq!((status, &said["cards"]), (StatusCode::OK, &json!([cart, shelf, label])), "{said}");
    for card in &cards {
        let lines = history(rig, card, "Ada said: Mind the price.").await;
        assert_eq!(lines.iter().filter(|line| line.contains("Mind the price.")).count(), 1, "{lines:?}");
    }
    // Failed without why, none is touched; with it, those left are, each with the one reason, and the passed one is not.
    let (status, refused) = every(rig, &mine, json!({ "do": "fail", "reason": " " })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert_eq!(read(rig, &mine).await["parts"][0]["left"], 2);
    let (status, failed) = every(rig, &mine, json!({ "do": "fail", "reason": "No price on it." })).await;
    assert_eq!((status, &failed["cards"]), (StatusCode::OK, &json!([shelf, label])), "{failed}");
    for card in [shelf, label] {
        history(rig, card, "Ada sent it back to doing, saying: No price on it.").await;
    }
    assert_eq!(read(rig, &mine).await["answered"], true);
    // Those brought back are left again, and passed; with none left, nothing is done.
    for card in [shelf, label] {
        move_card(rig, card, "review", None).await;
        history(rig, card, "Ada moved it from doing to review").await;
    }
    let (status, passed) = every(rig, &mine, json!({ "do": "pass" })).await;
    assert_eq!((status, &passed["cards"]), (StatusCode::OK, &json!([shelf, label])), "{passed}");
    for card in [shelf, label] {
        history(rig, card, "Ada approved it, and it stays in review").await;
    }
    let (_, none) = every(rig, &mine, json!({ "do": "pass" })).await;
    assert_eq!((&none["cards"], &none["refused"]), (&json!([]), &json!([])), "{none}");
    let (status, odd) = every(rig, &mine, json!({ "do": "shelve" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{odd}");
}

#[tokio::test]
async fn what_was_said_on_a_listed_card_says_its_place_in_the_cards_history_a_reply_too() {
    let rig = &Rig::new().await;
    let cart = &shop(rig, &["Fix the cart"]).await[0];
    let mine = told(rig, "column", json!({ "kind": "cards", "column": "review", "fail_to": "doing" })).await;
    let said = format!("/api/records/{cart}/comments");
    rig.send(&said, json!({ "body": "Does it hold two?" })).await;
    history(rig, cart, "Ada said: Does it hold two?").await;
    let places = async |words: &str| {
        let kept = rig.read(&format!("/api/records/{cart}/history")).await;
        let lines = kept["history"].as_array().unwrap_or_else(|| panic!("{kept}")).clone();
        lines.iter().find(|line| line["data"]["body"] == words).unwrap_or_else(|| panic!("{kept}"))["seq"]
            .clone()
    };
    let first = places("Does it hold two?").await;
    rig.send(&said, json!({ "body": "It holds three.", "parent": first })).await;
    history(rig, cart, "Ada replied to Ada: It holds three.").await;
    let read = read(rig, &mine).await;
    let thread = read["parts"][0]["cards"][0]["thread"].as_array().unwrap_or_else(|| panic!("{read}"));
    let seqs: Vec<&Value> = thread.iter().map(|one| &one["seq"]).collect();
    assert_eq!(seqs, [&first, &places("It holds three.").await], "{read}");
}

#[tokio::test]
async fn a_review_alone_leaves_the_card_for_the_reader() {
    let rig = &Rig::new().await;
    let cards = shop(rig, &["Cart"]).await;
    let mine = told(rig, "column", json!({"kind":"cards","column":"review","pass_to":"done"})).await;
    // History adds through from the run that emitted the approval.
    let source = r#"blueprint: review-pass
permissions: [emit:card.approved]
steps:
  passed:
    do: emit
    with: { topic: card.approved, project: shop, card: shop-1, by: reviewer, words: Fine }
"#;
    let applied = rig.send("/api/apply", json!({"source":source,"project":"shop","wait":true})).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    rig.event("collection.history", |e| e.data["topic"] == "card.approved" && e.data["record"] == cards[0])
        .await;
    let open = read(rig, &mine).await;
    assert_eq!(came(&open), vec![says("", false, true)]);
    assert_eq!(open["parts"][0]["left"], 1);
    assert_eq!(open["answered"], false);
    move_card(rig, &cards[0], "done", None).await;
    rig.event("collection.history", |e| {
        e.data["topic"] == "board.item.moved" && e.data["record"] == cards[0]
    })
    .await;
    let passed = read(rig, &mine).await;
    assert_eq!(passed["parts"][0]["cards"][0]["decided"]["who"], "reviewer");
}
