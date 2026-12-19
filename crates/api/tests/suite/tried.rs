//! Where a card's change can be tried (`try`, card 1708): a web address, and what to call it, set as the
//! card is added or by its name after, refused in a sentence where it is no address a link may lead to, said beside
//! the card where a line lists it, and kept on a board made before a card could say it.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::card;
use crate::lanes::history;
use crate::reviewed::{TOLD, line};

const AT: &str = "https://staging.example/cart The new cart";

async fn shop(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
}

async fn patch(rig: &Rig, id: &str, body: Value) -> (StatusCode, Value) {
    rig.call(Method::PATCH, &format!("/api/board/items/{id}"), Some(&rig.token), Some(body)).await
}

#[tokio::test]
async fn a_card_says_where_it_can_be_tried_and_anything_but_a_web_address_is_refused_with_nothing_written() {
    let rig = Rig::new().await;
    shop(&rig).await;
    // Said as it is added, and by its name after.
    let added =
        rig.send("/api/board/shop/items", json!({ "title": "A cart", "fields": { "try": AT } })).await;
    assert_eq!(added["try"], AT, "{added}");
    let shelf = rig.send("/api/board/shop/items", json!({ "title": "A shelf" })).await;
    assert_eq!(shelf["try"], Value::Null, "a card that says nothing says nothing of it: {shelf}");
    let shelf = shelf["id"].as_str().unwrap().to_string();
    let (status, changed) = patch(&rig, &shelf, json!({ "try": "http://127.0.0.1:7922/try/" })).await;
    assert_eq!(
        (status, &changed["try"]),
        (StatusCode::OK, &json!("http://127.0.0.1:7922/try/")),
        "{changed}"
    );
    history(&rig, &shelf, "Ada changed where it can be tried from nothing to http://127.0.0.1:7922/try/")
        .await;

    // No address a link may lead to: refused at each door, in a sentence, and the card is as it was.
    for wrong in [
        "javascript:alert(1)",
        "staging.example/cart",
        "file:///etc/hosts",
        "https://:443",
        "https://example.org:99999",
    ] {
        let (status, refused) = patch(&rig, &shelf, json!({ "fields": { "try": wrong } })).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{wrong}: {refused}");
        let why = refused["error"]["message"].as_str().or(refused["error"].as_str()).unwrap_or_default();
        assert!(why.contains(&format!("`{wrong}` is nowhere a card can be tried")), "{refused}");
        let asked = json!({ "title": "A bin", "fields": { "try": wrong } });
        let (status, refused) =
            rig.call(Method::POST, "/api/board/shop/items", Some(&rig.token), Some(asked)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{wrong}: {refused}");
    }
    assert_eq!(card(&rig, &shelf).await["try"], "http://127.0.0.1:7922/try/");
    assert_eq!(rig.read("/api/board/shop").await["items"].as_array().unwrap().len(), 2, "none was added");

    // Taken away with nothing said.
    let (status, changed) = patch(&rig, &shelf, json!({ "try": "" })).await;
    assert_eq!((status, &changed["try"]), (StatusCode::OK, &Value::Null), "{changed}");
}

#[tokio::test]
async fn a_line_that_lists_cards_says_beside_each_where_it_can_be_tried() {
    let rig = Rig::new().await;
    shop(&rig).await;
    for (title, fields) in [("A cart", json!({ "try": AT })), ("A shelf", json!({}))] {
        let said = json!({ "title": title, "status": "review", "fields": fields });
        rig.send("/api/board/shop/items", said).await;
    }
    let part = json!({ "kind": "cards", "column": "review", "fail_to": "doing" });
    let said = json!({ "to": ["applier"], "parts": [part] });
    let body = json!({ "source": TOLD, "project": "shop", "key": "tried", "params": said, "wait": true });
    let applied = rig.send("/api/apply", body).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let mine = line(&rig, &rig.token).await;
    let read = rig.read(&format!("/api/inbox/{mine}/parts")).await;
    let cards = read["parts"][0]["cards"].as_array().unwrap();
    let each: Vec<(&Value, &Value)> = cards.iter().map(|card| (&card["title"], &card["try"])).collect();
    assert_eq!(each, [(&json!("A cart"), &json!(AT)), (&json!("A shelf"), &Value::Null)], "{read}");
}

#[tokio::test]
async fn a_board_made_before_a_card_said_where_it_can_be_tried_is_given_the_field_as_the_daemon_starts() {
    let mut rig = Rig::new().await;
    shop(&rig).await;
    let cart = rig.send("/api/board/shop/items", json!({ "title": "A cart" })).await;
    let cart = cart["id"].as_str().unwrap().to_string();
    // Left as an earlier version made it, with the daemon away: no `try`.
    let file = rig.kept_in("shop");
    rig.stop().await;
    let db = rusqlite::Connection::open(&file).unwrap();
    let read = "SELECT fields FROM collections WHERE project = 'shop' AND name = 'board'";
    let fields: String = db.query_row(read, [], |row| row.get(0)).unwrap();
    let mut fields: Vec<Value> = serde_json::from_str(&fields).unwrap();
    let had = fields.len();
    fields.retain(|field| field["name"] != "try");
    assert_eq!(fields.len(), had - 1);
    let write = "UPDATE collections SET fields = ?1 WHERE project = 'shop' AND name = 'board'";
    db.execute(write, [serde_json::to_string(&fields).unwrap()]).unwrap();
    drop(db);
    rig.start().await;

    let (status, changed) = patch(&rig, &cart, json!({ "try": AT })).await;
    assert_eq!((status, &changed["try"]), (StatusCode::OK, &json!(AT)), "{changed}");
    let board = rig.read("/api/collections?project=shop").await;
    let board =
        board["collections"].as_array().unwrap().iter().find(|one| one["name"] == "board").unwrap().clone();
    let field = board["fields"].as_array().unwrap().iter().find(|one| one["name"] == "try").unwrap().clone();
    assert_eq!((&field["kind"], &field["hidden"]), (&json!("text"), &json!(true)), "{field}");
}
