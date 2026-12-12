//! What a card waits on (`after`) and what it is a fix for (`fixes`):
//! each names cards of its own board, as a relation names records, so a
//! card named there has to be on the board and readable by whoever names
//! it. A board made while the two were lists of words is made to name its
//! cards by them as the daemon starts, keeping every value, and its cards
//! wait as they did.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, card};
use crate::lanes::move_card;

/// A `shop` project with a board, and so with what looks after its cards.
async fn board(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let board = json!({ "blueprint": "std/board", "project": "shop", "wait": true });
    assert_eq!(rig.send("/api/apply", board).await["finished"]["status"], "ok");
}

/// Changes what `id` holds beyond a card's own, as `token`: how it went, and what was answered.
async fn change(rig: &Rig, token: &str, id: &str, fields: Value) -> (StatusCode, Value) {
    let change = json!({ "fields": fields });
    rig.call(Method::PATCH, &format!("/api/board/items/{id}"), Some(token), Some(change)).await
}

/// The board's field `name`, as the daemon hands it out.
async fn field(rig: &Rig, name: &str) -> Value {
    let tables = rig.read("/api/collections?project=shop").await;
    let board = tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == "board").unwrap();
    board["fields"].as_array().unwrap().iter().find(|one| one["name"] == name).cloned().unwrap()
}

/// Says to what looks after the cards that `id` was asked whether it may
/// begin, as whatever would begin it does.
async fn asked(rig: &Rig, id: &str) {
    let data = json!({ "card": id, "project": "shop" });
    rig.node().app.journal.emit("after.asked", kernel::Source::default(), data).await.unwrap();
}

/// Writes the board's `after` and `fixes` as they were declared before
/// they named cards, and what `writes` says of rows, as a daemon that is
/// away would find them.
async fn as_lists(rig: &mut Rig, writes: &[(&str, &str, Value)]) {
    let file = rig.kept_in("shop");
    rig.stop().await;
    let db = rusqlite::Connection::open(&file).unwrap();
    let read = "SELECT fields FROM collections WHERE project = 'shop' AND name = 'board'";
    let fields: String = db.query_row(read, [], |row| row.get(0)).unwrap();
    let mut fields: Vec<Value> = serde_json::from_str(&fields).unwrap();
    for field in fields.iter_mut().filter(|field| field["name"] == "after" || field["name"] == "fixes") {
        field["kind"] = json!("list");
        field.as_object_mut().unwrap().remove("of");
    }
    let write = "UPDATE collections SET fields = ?1 WHERE project = 'shop' AND name = 'board'";
    db.execute(write, [serde_json::to_string(&fields).unwrap()]).unwrap();
    for (id, name, value) in writes {
        let write = format!("UPDATE records SET data = json_set(data, '$.{name}', json(?2)) WHERE id = ?1");
        db.execute(&write, [*id, value.to_string().as_str()]).unwrap();
    }
    drop(db);
    rig.start().await;
}

#[tokio::test]
async fn a_cards_after_and_fixes_take_the_ids_of_cards_of_its_board_and_refuse_one_that_is_not_there_or_not_readable()
 {
    let rig = Rig::new().await;
    board(&rig).await;
    for name in ["after", "fixes"] {
        let field = field(&rig, name).await;
        assert_eq!((&field["kind"], &field["of"]), (&json!("records"), &json!(["board"])), "{field}");
    }
    let floor = add(&rig, "Lay the floor", &[]).await;
    let walls = add(&rig, "Paint the walls", &[]).await;
    let shelves = add(&rig, "Put the shelves up", &[floor.as_str()]).await;
    assert_eq!(card(&rig, &shelves).await["more"]["after"], json!([floor]));

    // Several at once, as a command line writes them, and what it fixes.
    let (status, changed) =
        change(&rig, &rig.token, &shelves, json!({ "after": format!("{floor}, {walls}"), "fixes": [walls] }))
            .await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    assert_eq!(changed["more"]["after"], json!([floor, walls]), "{changed}");
    assert_eq!(changed["more"]["fixes"], json!([walls]), "{changed}");

    // A card that is not on the board is refused, changed or added.
    for name in ["after", "fixes"] {
        let (status, refused) = change(&rig, &rig.token, &shelves, json!({ name: ["shop-9"] })).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
        let message = refused["error"]["message"].as_str().unwrap();
        assert!(message.contains("`shop-9` is not a record of `board`"), "{message}");
    }
    let new = json!({ "title": "Hang the lamp", "fields": { "after": ["shop-9"] } });
    let (status, refused) =
        rig.call(Method::POST, "/api/board/shop/items", Some(&rig.token), Some(new)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert_eq!(card(&rig, &shelves).await["more"]["after"], json!([floor, walls]));

    // Whoever may change cards and not read them names none, and still
    // changes the rest of a card that names some.
    let lamp = add(&rig, "Hang the lamp", &[]).await;
    let blind = crate::kept::key(&rig, &rig.token, &["board:write"]).await;
    let (status, refused) = change(&rig, &blind, &shelves, json!({ "after": [lamp] })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let message = refused["error"]["message"].as_str().unwrap();
    assert!(message.contains("naming one takes being able to read it"), "{message}");
    let (status, kept) = change(&rig, &blind, &shelves, json!({ "priority": "high" })).await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    assert_eq!(card(&rig, &shelves).await["more"]["after"], json!([floor, walls]));

    // One that names a card since taken off the board is changed all the same.
    let (status, _) =
        rig.call(Method::DELETE, &format!("/api/board/items/{walls}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, kept) = change(&rig, &rig.token, &shelves, json!({ "priority": "low" })).await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    assert_eq!(kept["more"]["after"], json!([floor, walls]), "{kept}");
}

#[tokio::test]
async fn a_board_made_while_after_and_fixes_were_lists_names_its_cards_by_them_from_the_next_start_and_its_cards_wait_as_they_did()
 {
    let mut rig = Rig::new().await;
    board(&rig).await;
    let floor = add(&rig, "Lay the floor", &[]).await;
    let shelves = add(&rig, "Put the shelves up", &[floor.as_str()]).await;
    let fix = add(&rig, "Level the floor", &[]).await;
    // A card that names one since taken away still names it by its id.
    let gone = add(&rig, "Paint the walls", &[]).await;
    rig.call(Method::DELETE, &format!("/api/board/items/{gone}"), Some(&rig.token), None).await;
    let mark = rig.mark();
    as_lists(&mut rig, &[(&fix, "fixes", json!([floor, gone]))]).await;

    // Made to name the board's cards, in one write that says so, with
    // nothing else given and every value as it was.
    let grown =
        rig.event("collection.grown", move |event| event.seq > mark && event.data["name"] == "board").await;
    assert_eq!(grown.data["fields"], json!([]), "{:?}", grown.data);
    assert_eq!(grown.data["retyped"], json!(["after", "fixes"]), "{:?}", grown.data);
    for name in ["after", "fixes"] {
        let field = field(&rig, name).await;
        assert_eq!((&field["kind"], &field["of"]), (&json!("records"), &json!(["board"])), "{field}");
    }
    assert_eq!(card(&rig, &shelves).await["more"]["after"], json!([floor]));
    assert_eq!(card(&rig, &fix).await["more"]["fixes"], json!([floor, gone]));

    // The shelves wait on the floor, and are free once it is done.
    asked(&rig, &shelves).await;
    let (id, waits) = (shelves.clone(), format!("after {floor}, not done yet"));
    let told = rig.event("card.waiting", move |event| event.data["card"] == id.as_str()).await;
    assert_eq!(told.data["what"], waits.as_str());
    move_card(&rig, &floor, "done", None).await;
    let id = shelves.clone();
    rig.event("card.freed", move |event| event.data["card"] == id.as_str()).await;

    // A start after finds nothing to change, and says nothing.
    rig.restart().await;
    let walls = add(&rig, "Paint the walls again", &[floor.as_str()]).await;
    assert_eq!(card(&rig, &walls).await["more"]["after"], json!([floor]));
    assert_eq!(rig.count_of("collection.grown").await, 1);
}

#[tokio::test]
async fn a_board_whose_list_holds_what_is_not_a_cards_id_keeps_it_a_list_says_why_once_and_names_cards_once_it_is_put_right()
 {
    let (mut rig, _) = crate::fleets::rig().await;
    crate::fleets::shop(&rig, json!({})).await;
    let floor = add(&rig, "Lay the floor", &[]).await;
    let shelves = add(&rig, "Put the shelves up", &[]).await;
    as_lists(&mut rig, &[(&shelves, "after", json!([floor, "the floor"]))]).await;

    // `fixes` holds only ids, and names cards; `after` is left as it was.
    let grown = rig.event("collection.grown", |event| event.data["name"] == "board").await;
    assert_eq!(grown.data["retyped"], json!(["fixes"]), "{:?}", grown.data);
    assert_eq!(field(&rig, "after").await["kind"], "list");
    assert_eq!(card(&rig, &shelves).await["more"]["after"], json!([floor, "the floor"]));
    let left = |said: &str| said.lines().filter(|line| line.contains("when its `after` held words")).count();
    let said = crate::soon("the note in the project's channel", async {
        let mut messages = rig.follow("channel.message");
        loop {
            let said = crate::lanes::said(&rig).await;
            if left(&said) == 1 {
                return said;
            }
            messages.next().await.unwrap();
        }
    })
    .await;
    let line = said.lines().find(|line| line.contains("when its `after` held words")).unwrap();
    assert!(line.contains(&format!("as `{shelves}` holds `the floor`")), "{line}");

    // Said once: a start that finds it so again says nothing.
    rig.restart().await;
    fixed(&rig, &shelves, json!([floor])).await;
    assert_eq!(left(&crate::lanes::said(&rig).await), 1);

    // Put right, it names cards from the next start.
    let mark = rig.mark();
    rig.restart().await;
    let grown =
        rig.event("collection.grown", move |event| event.seq > mark && event.data["name"] == "board").await;
    assert_eq!(grown.data["retyped"], json!(["after"]), "{:?}", grown.data);
    assert_eq!(field(&rig, "after").await["kind"], "records");
    assert_eq!(card(&rig, &shelves).await["more"]["after"], json!([floor]));
}

/// Gives `id` what it waits on, as a list, while it is one.
async fn fixed(rig: &Rig, id: &str, after: Value) {
    let (status, changed) = change(rig, &rig.token, id, json!({ "after": after })).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
}
