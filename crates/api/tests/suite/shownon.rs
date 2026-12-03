//! What names a row, shown on it (card 851): a relation turned on for its
//! column (`shown_on`, `PATCH …/fields/{field}`) shows, on each row it
//! names, the rows that name it (`GET /api/records/{id}/named`), read from
//! the rows as they are, so in step with them as they change; one asked
//! for by its table and column is said turned on or not, as a page's
//! Linked entries block asks. Only a relation is shown so, and a table
//! whoever asks may not read says nothing.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

const NOTES: &str = "blueprint: notes
steps:
  weeks:
    do: collection.ensure
    with: { name: weeks, fields: { title: { type: text, required: true } } }
  days:
    needs: [weeks]
    do: collection.ensure
    with:
      name: days
      fields:
        title: { type: text, required: true }
        week: { type: record, of: weeks }
        also: { type: records, of: weeks }
";

/// Adds a row to `table` of the shop, and says its id.
async fn add(rig: &Rig, table: &str, fields: Value) -> String {
    let made = rig.send(&format!("/api/collections/shop/{table}/records"), json!({ "fields": fields })).await;
    made["id"].as_str().unwrap().to_string()
}

/// Of what is said to name `id`, each relation's table, column and the titles of its rows.
async fn named(rig: &Rig, id: &str, asked: &str) -> Vec<(String, String, Vec<String>)> {
    let said = rig.read(&format!("/api/records/{id}/named{asked}")).await;
    let text = |one: &Value, key: &str| one[key].as_str().unwrap().to_string();
    said["named"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            let rows =
                one["rows"].as_array().unwrap().iter().map(|row| text(&row["data"], "title")).collect();
            (text(one, "table"), text(one, "field"), rows)
        })
        .collect()
}

/// Turns showing on the rows it names on or off for `field` of `days`.
async fn shown_on(rig: &Rig, field: &str, on: bool) -> (StatusCode, Value) {
    let path = format!("/api/collections/shop/days/fields/{field}");
    rig.call(Method::PATCH, &path, Some(&rig.token), Some(json!({ "shown_on": on }))).await
}

#[tokio::test]
async fn a_relation_turned_on_shows_on_each_row_it_names_the_rows_that_name_it_as_they_change() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": [] })).await;
    let made = rig.send("/api/apply", json!({ "source": NOTES, "project": "shop", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    let (one, two) = (
        add(&rig, "weeks", json!({ "title": "Week 48" })).await,
        add(&rig, "weeks", json!({ "title": "Week 49" })).await,
    );
    add(&rig, "days", json!({ "title": "Monday", "week": one, "also": [two] })).await;
    let tuesday = add(&rig, "days", json!({ "title": "Tuesday", "week": one })).await;
    add(&rig, "days", json!({ "title": "Sunday", "week": two, "also": [one, two] })).await;

    // Nothing is shown until somebody turns it on.
    assert_eq!(named(&rig, &one, "").await, []);
    let (status, said) = shown_on(&rig, "week", true).await;
    assert!(status.is_success(), "{said}");
    let week = said["fields"].as_array().unwrap().iter().find(|field| field["name"] == "week").unwrap();
    assert_eq!(week["shown_on"], true, "{week:#}");
    assert_eq!(
        named(&rig, &one, "").await,
        [("days".into(), "week".into(), vec!["Monday".into(), "Tuesday".into()])]
    );

    // A row that names another week leaves this one's, as it is changed.
    let path = format!("/api/records/{tuesday}");
    let (status, said) =
        rig.call(Method::PATCH, &path, Some(&rig.token), Some(json!({ "fields": { "week": two } }))).await;
    assert!(status.is_success(), "{said}");
    assert_eq!(named(&rig, &one, "").await, [("days".into(), "week".into(), vec!["Monday".into()])]);
    assert_eq!(
        named(&rig, &two, "").await,
        [("days".into(), "week".into(), vec!["Tuesday".into(), "Sunday".into()])]
    );

    // A relation of several rows, each of them named back; two shown, in the order of the table's columns
    // (a declaration's fields are kept by their names).
    let (status, said) = shown_on(&rig, "also", true).await;
    assert!(status.is_success(), "{said}");
    assert_eq!(
        named(&rig, &two, "").await,
        [
            ("days".into(), "also".into(), vec!["Monday".into(), "Sunday".into()]),
            ("days".into(), "week".into(), vec!["Tuesday".into(), "Sunday".into()])
        ]
    );

    // Turned off, it is not shown; asked for by its table and column, as a page's block asks, it is said all the same.
    shown_on(&rig, "week", false).await;
    shown_on(&rig, "also", false).await;
    assert_eq!(named(&rig, &one, "").await, []);
    assert_eq!(
        named(&rig, &one, "?table=days&field=also").await,
        [("days".into(), "also".into(), vec!["Sunday".into()])]
    );

    // Only a relation shows on the rows it names, and only one to the row's own table is asked for so.
    let (status, refused) = shown_on(&rig, "title", true).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(crate::held::said(&refused).contains("only a relation"), "{refused}");
    let path = format!("/api/records/{one}/named?table=days&field=title");
    let (status, refused) = rig.call(Method::GET, &path, Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");

    // Whoever may not read the row is refused.
    let less = crate::held::key(&rig, &["projects:read"]).await;
    let (status, refused) =
        rig.call(Method::GET, &format!("/api/records/{one}/named"), Some(&less), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
}
