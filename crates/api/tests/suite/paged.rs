//! A view read a page at a time (`pages`, Notion's load limit): how many
//! rows a page of it shows is kept with the view, the reader's own until
//! saved for everybody as any change to a shared view is, and refused past
//! what one reading answers; and a page of a board's column is read by the
//! rank its first card has, so that a page is asked for directly.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// A view laid out as a chart, whose settings are kept with it as its pages are.
#[path = "chartviews.rs"]
mod chartviews;

/// What colours a view's rows and cells, kept with it as its pages are.
#[path = "colouredviews.rs"]
mod colouredviews;

async fn shop() -> Rig {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
    rig
}

fn named<'a>(table: &'a Value, list: &str, name: &str) -> &'a Value {
    table[list].as_array().unwrap().iter().find(|one| one["name"] == name).unwrap_or(&Value::Null)
}

#[tokio::test]
async fn how_many_rows_a_page_shows_is_kept_with_the_view_drafted_until_saved_and_refused_past_a_reading() {
    let rig = shop().await;
    let (status, saved) = rig
        .post("/api/collections/shop/board/views", json!({ "name": "paged", "kind": "table", "pages": 25 }))
        .await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(named(&saved, "views", "paged")["pages"], 25, "{saved}");
    // Shared, a change of it is the reader's own until they save it for everybody.
    let (status, shared) = rig.post("/api/collections/shop/board/views/paged/share", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{shared}");
    let drafted = rig
        .call(
            Method::PUT,
            "/api/collections/shop/board/views/paged/draft",
            Some(&rig.token),
            Some(json!({ "name": "paged", "kind": "table", "pages": 100 })),
        )
        .await;
    assert_eq!(drafted.0, StatusCode::OK, "{}", drafted.1);
    assert_eq!(named(&drafted.1, "drafts", "paged")["pages"], 100, "{}", drafted.1);
    assert_eq!(named(&drafted.1, "views", "paged")["pages"], 25, "the view as everybody sees it");
    let (status, kept) = rig.post("/api/collections/shop/board/views/paged/draft/save", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    assert_eq!(named(&kept, "views", "paged")["pages"], 100, "{kept}");
    // Off is said, nought, and kept apart from nothing said, drafted over a view that says a size as any change is.
    let off = rig
        .call(
            Method::PUT,
            "/api/collections/shop/board/views/paged/draft",
            Some(&rig.token),
            Some(json!({ "name": "paged", "kind": "table", "pages": 0 })),
        )
        .await;
    assert_eq!((off.0, &named(&off.1, "drafts", "paged")["pages"]), (StatusCode::OK, &json!(0)), "{}", off.1);
    // Nothing said is as the reader's own setting has it: no `pages` at all.
    let (_, plain) =
        rig.post("/api/collections/shop/board/views", json!({ "name": "plain", "kind": "table" })).await;
    assert!(named(&plain, "views", "plain").get("pages").is_none(), "{plain}");
    for wrong in [json!(-1), json!(201), json!(2.5), json!("fifty")] {
        let (status, refused) = rig
            .post(
                "/api/collections/shop/board/views",
                json!({ "name": "odd", "kind": "table", "pages": wrong }),
            )
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
        assert!(refused.to_string().contains("a whole number from 1 to 200"), "{refused}");
    }
}

#[tokio::test]
async fn a_page_of_a_column_is_read_by_the_rank_of_its_first_card_in_the_order_it_is_shown() {
    let rig = shop().await;
    let mut done = Vec::new();
    for nth in 0..30 {
        let card = json!({ "title": format!("Done {nth}"), "status": "done" });
        done.push(rig.send("/api/board/shop/items", card).await["id"].as_str().unwrap().to_string());
    }
    let ids = |cards: &Value| -> Vec<String> {
        cards.as_array().unwrap().iter().map(|card| card["id"].as_str().unwrap().to_string()).collect()
    };
    let page = rig.read("/api/board/shop/columns/done/cards?sort=placed&at=10&limit=10").await;
    assert_eq!(ids(&page["cards"]), done[10..20].to_vec(), "{page}");
    assert_eq!(page["total"], 30);
    assert!(page["after"].is_string(), "more after it: {page}");
    let last = rig.read("/api/board/shop/columns/done/cards?sort=placed&at=25&limit=10").await;
    assert_eq!(ids(&last["cards"]), done[25..].to_vec());
    assert!(last["after"].is_null(), "{last}");
    let past = rig.read("/api/board/shop/columns/done/cards?sort=placed&at=40&limit=10").await;
    assert_eq!(past["cards"], json!([]), "a page past the end has nothing");
    let after = page["after"].as_str().unwrap();
    let (status, refused) =
        rig.get(&format!("/api/board/shop/columns/done/cards?sort=placed&at=10&after={after}")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
}
