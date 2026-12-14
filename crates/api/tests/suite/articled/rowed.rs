//! The row a link is (card 1048): where a page's link is word for word a text of a row of a table of the page's
//! project, that row, for the drawer the link is read beside; only rows of tables whoever asks may read, and nothing
//! where the link is no row's.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{key, person};

const TABLES: &str = r#"
blueprint: reading
permissions: [projects, records, private]
steps:
  articles:
    do: collection.ensure
    with:
      name: articles
      fields:
        title: { type: text, required: true }
        url: { type: text }
        rating: { type: choice, of: ["1", "2", "3", "4", "5"] }
        notes: { type: text }
  kept:
    do: collection.ensure
    with:
      name: kept
      reads: private:shop
      fields:
        title: { type: text, required: true }
        link: { type: text }
"#;

const QUEUES: &str = "https://example.com/queues";
const NONE: &str = "https://example.com/nobody";

async fn linked(rig: &Rig, token: &str, page: &str, url: &str) -> (StatusCode, Value) {
    let path = format!("/api/pages/{page}/rowed?url={}", url.replace(':', "%3A").replace('/', "%2F"));
    rig.call(Method::GET, &path, Some(token), None).await
}

/// A row of `table` holding `fields`, added by the owner.
async fn add(rig: &Rig, table: &str, fields: Value) -> Value {
    rig.send(&format!("/api/collections/shop/{table}/records"), json!({ "fields": fields })).await
}

/// The tables each row answered is of.
fn tables((status, said): (StatusCode, Value)) -> Vec<String> {
    assert_eq!(status, StatusCode::OK, "{said}");
    said["rows"].as_array().unwrap().iter().map(|one| one["table"].as_str().unwrap().to_string()).collect()
}

#[tokio::test]
async fn a_link_of_a_page_is_the_row_whose_text_it_is_to_whoever_may_read_that_rows_table_and_no_row_otherwise()
 {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let made = rig.send("/api/apply", json!({ "source": TABLES, "project": "shop", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    let row = add(&rig, "articles", json!({ "title": "Queues", "url": QUEUES, "rating": "3" })).await;
    // A text that only mentions the address is not the row the link is.
    add(&rig, "articles", json!({ "title": "About queues", "notes": format!("as {QUEUES} says") })).await;
    add(&rig, "kept", json!({ "title": "Kept queues", "link": QUEUES })).await;
    let body = format!("[Queues]({QUEUES})\n\n[Nobody]({NONE})\n");
    let page = rig.send("/api/pages", json!({ "title": "Today", "body": body, "project": "shop" })).await;
    let page = page["id"].as_str().unwrap().to_string();

    // The owner, who reads both tables, is told both rows, each with the text that holds the address.
    let (status, said) = linked(&rig, &rig.token, &page, QUEUES).await;
    assert_eq!(tables((status, said.clone())), ["articles", "kept"]);
    assert_eq!(
        (&said["rows"][0]["field"], &said["rows"][0]["row"]["id"]),
        (&json!("url"), &row["id"]),
        "{said}"
    );
    assert_eq!((&said["project"], &said["more"]), (&json!("shop"), &json!(false)), "{said}");
    // A member who may not read the private table is told the one row they may read, and nothing of the other.
    let theo = person(&rig, "Theo").await;
    let (status, his) = linked(&rig, &theo.token, &page, QUEUES).await;
    assert_eq!(tables((status, his.clone())), ["articles"]);
    assert!(!his.to_string().contains("Kept queues"), "{his}");
    // A key that may not read rows is told none.
    let board = key(&rig, &rig.token, &["board:read", "projects:read"]).await;
    let (status, none) = linked(&rig, &board, &page, QUEUES).await;
    if status == StatusCode::OK {
        assert!(tables((status, none)).is_empty());
    }
    // A link that is no row's is none; an address the page does not say is refused.
    assert!(tables(linked(&rig, &rig.token, &page, NONE).await).is_empty());
    let (status, refused) = linked(&rig, &rig.token, &page, "https://example.com/elsewhere").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
}
