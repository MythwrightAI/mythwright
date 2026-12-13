//! A card that waits on a card of another project's board (card 1079):
//! named only by whoever may read that board as well as change this card;
//! named back, on the other card, as it is read and never written there;
//! a card they may not read shown only as that; no ring across boards, nor
//! one given back from the Trash; looked at again as the card it waits on
//! moves, as one of its own board is; and moved to Ready by the bot where
//! its board says so, as whoever chose that may, and not where they may no
//! longer or the board says it stays: as the board says at the move, before
//! the move is answered (card 1361); one whose move fails says why, and
//! the rest are freed all the same.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::lanes::{history, move_card};

/// Adds a card to `project`'s board waiting on `after`: its id.
async fn add(rig: &Rig, project: &str, title: &str, after: &[&str]) -> String {
    let card = json!({ "title": title, "fields": { "after": after } });
    rig.send(&format!("/api/board/{project}/items"), card).await["id"].as_str().unwrap().to_string()
}

/// Changes what `id` holds beyond a card's own, as `token`: how it went, and what was answered.
async fn change(rig: &Rig, token: &str, id: &str, fields: Value) -> (StatusCode, Value) {
    let change = json!({ "fields": fields });
    rig.call(Method::PATCH, &format!("/api/board/items/{id}"), Some(token), Some(change)).await
}

/// A card as the board reads it.
async fn card(rig: &Rig, id: &str) -> Value {
    rig.read(&format!("/api/board/items/{id}")).await
}

/// What a card waits on, nothing said being none.
async fn after(rig: &Rig, id: &str) -> Value {
    let after = card(rig, id).await["more"]["after"].clone();
    if after.is_null() { json!([]) } else { after }
}

/// What `id` waits on of other boards and what of them waits on it, as `token` reads it.
async fn across(rig: &Rig, token: &str, id: &str) -> Value {
    let (status, across) =
        rig.call(Method::GET, &format!("/api/board/items/{id}/across"), Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{across}");
    across
}

/// Says, as `token`, what becomes of a card of `project`'s board freed.
async fn freed(rig: &Rig, token: &str, project: &str, to: &str) -> (StatusCode, Value) {
    let path = format!("/api/collections/{project}/board/fields/after");
    rig.call(Method::PATCH, &path, Some(token), Some(json!({ "freed": to }))).await
}

/// The message of what was refused.
fn refusal(said: &Value) -> &str {
    said["error"]["message"].as_str().unwrap_or_default()
}

#[tokio::test]
async fn a_card_waits_on_a_card_of_another_board_whoever_names_it_may_read_and_one_they_may_not_is_refused_with_nothing_written()
 {
    let rig = Rig::new().await;
    // Grace opens `a` alone; the owner opens every project.
    let grace = crate::opening::given_a(&rig).await;
    let ours = add(&rig, "a", "Ship the release", &[]).await;
    let theirs = add(&rig, "b", "Sign the contract", &[]).await;

    // Grace may change the card and not read the other board: refused, in the very words of a card that is not there.
    let (status, refused) = change(&rig, &grace, &ours, json!({ "after": [theirs] })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refusal(&refused).starts_with(&format!("`{theirs}` is not a record of `board`")), "{refused}");
    let (status, missing) = change(&rig, &grace, &ours, json!({ "after": ["b-99"] })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{missing}");
    assert_eq!(refusal(&missing).replace("b-99", &theirs), refusal(&refused), "{missing}");
    assert_eq!(after(&rig, &ours).await, json!([]));

    // The owner reads both: named, kept on the waiting card alone, nothing written on the other.
    let (status, changed) = change(&rig, &rig.token, &ours, json!({ "after": [theirs] })).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    assert_eq!(changed["more"]["after"], json!([theirs]));
    assert!(card(&rig, &theirs).await["more"]["blocking"].as_array().is_none_or(Vec::is_empty));
    // Its history says nothing of the card of the other board, which some who read it may not read (card 1119).
    history(&rig, &ours, "Ada now waits on a card of another board").await;

    // Added waiting on it, the same.
    let more = add(&rig, "a", "Announce the release", &[theirs.as_str()]).await;
    assert_eq!(after(&rig, &more).await, json!([theirs]));
}

#[tokio::test]
async fn what_waits_on_a_card_from_another_board_is_read_as_it_is_asked_for_and_a_card_one_may_not_read_is_shown_only_as_that()
 {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let contract = add(&rig, "b", "Sign the contract", &[]).await;
    let release = add(&rig, "a", "Ship the release", &[contract.as_str()]).await;
    let party = add(&rig, "c", "Plan the party", &[release.as_str()]).await;

    // The owner reads every board: what the release waits on, and what of other boards waits on it.
    let owner = across(&rig, &rig.token, &release).await;
    assert_eq!(
        owner["waits_on"],
        json!([{ "id": contract, "project": "b", "title": "Sign the contract", "status": "draft", "done": false }])
    );
    assert_eq!(
        owner["blocking"],
        json!([{ "id": party, "project": "c", "title": "Plan the party", "status": "draft", "done": false }])
    );
    let blocked = across(&rig, &rig.token, &contract).await;
    assert_eq!(blocked["blocking"][0]["id"], json!(release), "{blocked}");

    // Grace reads the release and neither other board: each is a card she may not read, not even by its id.
    let hers = across(&rig, &grace, &release).await;
    assert_eq!(hers["waits_on"], json!([{ "hidden": true }]));
    assert_eq!(hers["blocking"], json!([{ "hidden": true }]));
    let said = hers.to_string();
    assert!(
        !said.contains("Sign the contract")
            && !said.contains("Plan the party")
            && !said.contains(&party)
            && !said.contains(&contract),
        "{said}"
    );

    // Taken off what it waits on, it is no longer said.
    let (status, _) = change(&rig, &rig.token, &party, json!({ "after": [] })).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(across(&rig, &rig.token, &release).await["blocking"], json!([]));

    // What is offered to wait on: cards of other boards whoever asks may read.
    let offered = rig.read("/api/board/a/elsewhere?q=contract").await;
    assert_eq!(offered["cards"][0]["id"], json!(contract), "{offered}");
    let (status, theirs) =
        rig.call(Method::GET, "/api/board/a/elsewhere?q=contract", Some(&grace), None).await;
    assert_eq!(status, StatusCode::OK, "{theirs}");
    assert_eq!(theirs["cards"], json!([]), "{theirs}");
}

#[tokio::test]
async fn a_ring_across_boards_is_refused_and_a_card_given_back_from_the_trash_leaves_out_what_would_close_one()
 {
    let rig = Rig::new().await;
    crate::opening::given_a(&rig).await;
    let ours = add(&rig, "a", "Ship the release", &[]).await;
    let theirs = add(&rig, "b", "Sign the contract", &[ours.as_str()]).await;
    let (status, refused) = change(&rig, &rig.token, &ours, json!({ "after": [theirs] })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(refusal(&refused).contains(&format!("{ours} → {theirs} → {ours}")), "{refused}");
    assert_eq!(after(&rig, &ours).await, json!([]));
    // Through a card of its own board too.
    let docs = add(&rig, "a", "Write the notes", &[theirs.as_str()]).await;
    let (status, refused) = change(&rig, &rig.token, &ours, json!({ "after": [docs] })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(refusal(&refused).contains(&format!("{ours} → {docs} → {theirs} → {ours}")), "{refused}");

    // The notes wait on the contract; the release goes to the Trash. While it is there, the contract is made to
    // wait on what waits on the release: given back, the release would close a ring, and leaves the notes out.
    let (status, _) = change(&rig, &rig.token, &theirs, json!({ "after": [] })).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = change(&rig, &rig.token, &ours, json!({ "after": [theirs] })).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = change(&rig, &rig.token, &docs, json!({ "after": [ours] })).await;
    assert_eq!(status, StatusCode::OK);
    let (status, gone) =
        rig.call(Method::DELETE, &format!("/api/board/items/{ours}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    let (status, changed) = change(&rig, &rig.token, &theirs, json!({ "after": [docs] })).await;
    assert_eq!(status, StatusCode::OK, "no ring while the release is away: {changed}");
    let trash = gone["trash"].as_str().unwrap();
    let (status, back) = rig
        .call(Method::POST, &format!("/api/trash/{trash}/restore"), Some(&rig.token), Some(json!({})))
        .await;
    assert_eq!(status, StatusCode::OK, "{back}");
    assert_eq!(after(&rig, &ours).await, json!([]));
    let line = format!(
        "Ada gave it back no longer waiting on a card of another board, which would wait on it in a ring by now \
         ({ours} → a card of another board → {docs} → {ours})"
    );
    history(&rig, &ours, &line).await;
}

#[tokio::test]
async fn a_card_freed_by_a_card_of_another_board_is_moved_to_ready_where_its_board_says_and_stays_where_it_says_stays()
 {
    let rig = Rig::new().await;
    crate::opening::given_a(&rig).await;
    let contract = add(&rig, "b", "Sign the contract", &[]).await;
    let review = add(&rig, "b", "Review the contract", &[]).await;
    let release = add(&rig, "a", "Ship the release", &[contract.as_str(), review.as_str()]).await;
    let party = add(&rig, "c", "Plan the party", &[contract.as_str(), review.as_str()]).await;
    let (status, set) = freed(&rig, &rig.token, "a", "ready").await;
    assert_eq!(status, StatusCode::OK, "{set}");

    // Not the last of what it waits on: nothing moves.
    move_card(&rig, &contract, "done", None).await;
    assert_eq!(card(&rig, &release).await["status"], "draft");
    // The last: the bot moves it, as whoever chose it, and says so; `c` says nothing, and its card stays.
    let mark = rig.mark();
    move_card(&rig, &review, "done", None).await;
    crate::lanes::moved(&rig, &release, "ready", mark).await;
    assert_eq!(card(&rig, &release).await["status"], "ready");
    history(&rig, &release, "A conductor moved it from draft to ready, saying: what it waited on is done")
        .await;
    assert_eq!(card(&rig, &party).await["status"], "draft");

    // The rules say it, in Ready.
    let rules = rig.read("/api/board/a/rules").await;
    let ready =
        rules["columns"].as_array().unwrap().iter().find(|column| column["column"] == "ready").unwrap();
    assert!(
        ready["brings"]
            .to_string()
            .contains("brings a card here from Draft once the last card it waits on is done"),
        "{ready}"
    );
}

#[tokio::test]
async fn a_card_freed_by_a_move_to_done_is_where_its_board_said_at_the_move_once_the_move_is_answered() {
    let rig = Rig::new().await;
    crate::opening::given_a(&rig).await;
    let contract = add(&rig, "b", "Sign the contract", &[]).await;
    let release = add(&rig, "a", "Ship the release", &[contract.as_str()]).await;
    let (status, set) = freed(&rig, &rig.token, "a", "ready").await;
    assert_eq!(status, StatusCode::OK, "{set}");

    // Its board frees it to Ready as the move is made, and `stays` is chosen at once after: it is in Ready as the
    // move is answered, and stays there (card 1361).
    move_card(&rig, &contract, "done", None).await;
    let (status, set) = freed(&rig, &rig.token, "a", "stays").await;
    assert_eq!(status, StatusCode::OK, "{set}");
    assert_eq!(card(&rig, &release).await["status"], "ready");
    history(&rig, &release, "A conductor moved it from draft to ready, saying: what it waited on is done")
        .await;

    // Its board leaves it where it is as the move is made, and `ready` is chosen at once after: it is left in Draft.
    let invoice = add(&rig, "b", "Send the invoice", &[]).await;
    let paid = add(&rig, "a", "Book the payment", &[invoice.as_str()]).await;
    move_card(&rig, &invoice, "done", None).await;
    let (status, set) = freed(&rig, &rig.token, "a", "ready").await;
    assert_eq!(status, StatusCode::OK, "{set}");
    assert_eq!(card(&rig, &paid).await["status"], "draft");
}

#[tokio::test]
async fn a_card_freed_where_whoever_chose_it_may_no_longer_move_it_stays_and_says_why() {
    let rig = Rig::new().await;
    crate::opening::given_a(&rig).await;
    let made =
        rig.send("/api/credentials", json!({ "name": "chooser", "scopes": ["board", "columns"] })).await;
    let (chooser, key) =
        (made["token"].as_str().unwrap().to_string(), made["id"].as_str().unwrap().to_string());
    let (status, set) = freed(&rig, &chooser, "a", "ready").await;
    assert_eq!(status, StatusCode::OK, "{set}");
    let contract = add(&rig, "b", "Sign the contract", &[]).await;
    let release = add(&rig, "a", "Ship the release", &[contract.as_str()]).await;

    // The key that chose it is taken away: the card stays, and its history says why.
    let (status, gone) =
        rig.call(Method::DELETE, &format!("/api/credentials/{key}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    move_card(&rig, &contract, "done", None).await;
    assert_eq!(card(&rig, &release).await["status"], "draft");
    let said = rig.event("board.item.stays", |event| event.data["id"].is_string()).await;
    assert_eq!(said.data["id"], json!(release));
    let why = said.data["why"].as_str().unwrap();
    assert!(why.contains("is nobody here any more"), "{why}");
}

#[tokio::test]
async fn the_fleets_waiting_reads_a_card_of_another_board_as_one_of_its_own_and_blocked_start_refuses_it() {
    let rig = Rig::new().await;
    crate::opening::given_a(&rig).await;
    let contract = add(&rig, "b", "Sign the contract", &[]).await;
    let release = add(&rig, "a", "Ship the release", &[contract.as_str()]).await;

    // Asked whether it may begin, it waits; told the contract is done, from its own board's journal, it is free.
    let data = json!({ "card": release, "project": "a" });
    rig.node().app.journal.emit("after.asked", kernel::Source::default(), data).await.unwrap();
    let (id, waits) = (release.clone(), "after a card of another board, not done yet");
    let told = rig.event("card.waiting", move |event| event.data["card"] == id.as_str()).await;
    assert_eq!(told.data["what"], waits);
    move_card(&rig, &contract, "done", None).await;
    let id = release.clone();
    rig.event("card.freed", move |event| event.data["card"] == id.as_str()).await;

    // A board that begins no blocked card refuses one blocked by a card of another board, never saying its title.
    let other = add(&rig, "b", "Count the money", &[]).await;
    let later = add(&rig, "a", "Ship the patch", &[other.as_str()]).await;
    let path = "/api/collections/a/board/fields/after";
    let (status, _) =
        rig.call(Method::PATCH, path, Some(&rig.token), Some(json!({ "blocked_start": "refuse" }))).await;
    assert_eq!(status, StatusCode::OK);
    let (status, refused) = rig
        .call(
            Method::PATCH,
            &format!("/api/board/items/{later}"),
            Some(&rig.token),
            Some(json!({ "status": "doing" })),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(refusal(&refused).contains("waits on a card of another board, not done yet"), "{refused}");
    assert!(
        !refusal(&refused).contains("Count the money") && !refusal(&refused).contains(&other),
        "{refused}"
    );
}

#[tokio::test]
async fn a_card_freed_whose_move_fails_says_why_in_its_history_and_the_cards_after_it_are_freed_all_the_same()
{
    let rig = Rig::new().await;
    crate::opening::given_a(&rig).await;
    // A board kept by a store service, which stops: what waits on one of its cards cannot be weighed.
    let own = crate::ports::free();
    let address = std::net::SocketAddr::from(([127, 0, 0, 1], own.number()));
    let store =
        api::store::StoreServer::start(&rig.dir.join("store").join("cards.db"), address).await.unwrap();
    rig.send("/api/projects", json!({ "name": "Books", "set_up": false })).await;
    let params = json!({ "store": "service", "database": store.url(), "columns": ["backlog", "done"] });
    let body = json!({ "blueprint": "std/board", "project": "books", "params": params, "wait": true });
    assert_eq!(rig.send("/api/apply", body).await["finished"]["status"], "ok");
    let ledger = rig.send("/api/board/books/items", json!({ "title": "Keep the ledger" })).await["id"]
        .as_str()
        .unwrap()
        .to_string();
    let contract = add(&rig, "b", "Sign the contract", &[]).await;
    // Freed first, and failing: the second is freed all the same.
    let release = add(&rig, "a", "Ship the release", &[contract.as_str(), ledger.as_str()]).await;
    let party = add(&rig, "a", "Plan the party", &[contract.as_str()]).await;
    let (status, set) = freed(&rig, &rig.token, "a", "ready").await;
    assert_eq!(status, StatusCode::OK, "{set}");
    store.stop().await;

    move_card(&rig, &contract, "done", None).await;
    assert_eq!(card(&rig, &party).await["status"], "ready");
    let id = release.clone();
    let said = rig.event("board.item.stays", move |event| event.data["id"] == id.as_str()).await;
    let why = said.data["why"].as_str().unwrap();
    assert!(
        why.starts_with("it could not be moved: ") && why.contains("nothing is answering there"),
        "{why}"
    );
    // With the store back, the card that stayed is read where it was left.
    let store =
        api::store::StoreServer::start(&rig.dir.join("store").join("cards.db"), address).await.unwrap();
    assert_eq!(card(&rig, &release).await["status"], "draft");
    store.stop().await;
}
