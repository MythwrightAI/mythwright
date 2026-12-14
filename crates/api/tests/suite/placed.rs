//! A table's columns in the order people put them in (card 1138), as
//! Notion keeps a database's properties: one column moved just after
//! another, before them all or after them all, through `PATCH
//! …/fields/{field}`; one order for the table, for everybody who reads it,
//! said once as `collection.fields` with `placed`, and standing when the
//! table is declared again, with what is declared since beside the column
//! it is declared after.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// A blueprint that declares `articles` with four fields, and told
/// `author`, one more after `title`.
const SHELF: &str = r#"
var FIELDS = { title: { type: "text", required: true }, rating: { type: "number" }, notes: { type: "text" }, link: { type: "text" } };
var meta = {
  name: "shelf",
  takes: [{ name: "author", kind: "text", default: "" }],
  does: ["collection.ensure"],
  ends: ["on"],
  cases: [
    {
      name: "declares the articles",
      view: { about: { author: "" }, done: [] },
      answer: { do: [{ key: "table", do: "collection.ensure", with: { name: "articles", fields: FIELDS } }] },
    },
  ],
};
function next(view) {
  var about = view.about || {};
  var fields = FIELDS;
  if (about.author) {
    fields = { title: FIELDS.title, author: { type: "text" }, rating: FIELDS.rating, notes: FIELDS.notes, link: FIELDS.link };
  }
  var done = (view.done || []).filter(function (one) { return one.key === "table"; })[0];
  if (!done || done.status === "in hand") return { do: [{ key: "table", do: "collection.ensure", with: { name: "articles", fields: fields } }] };
  if (done.status === "failed") return { do: [{ key: "failed", do: "fail", with: { message: done.why || "" } }] };
  return { end: "on" };
}
"#;

/// The shop, with its articles declared by the shelf.
async fn shelf(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let loaded = rig.send("/api/blueprints", json!({ "source": SHELF, "file": "shelf.js" })).await;
    assert_eq!(loaded["name"], "shelf", "{loaded}");
    applied(rig, "first", json!({})).await;
}

async fn applied(rig: &Rig, key: &str, params: Value) {
    let body = json!({ "blueprint": "shelf", "project": "shop", "key": key, "params": params, "wait": true });
    let finished = rig.send("/api/apply", body).await["finished"].clone();
    assert_eq!(finished["status"], "ok", "{finished}");
}

/// The articles' fields, by name, in the order the daemon hands them out.
async fn names(rig: &Rig) -> Vec<String> {
    let tables = rig.read("/api/collections?project=shop").await;
    let articles =
        tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == "articles").cloned();
    let articles = articles.unwrap_or_else(|| panic!("the shop has no articles: {tables}"));
    articles["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["name"].as_str().unwrap().to_string())
        .collect()
}

/// `field` of the articles put where `body` says: the answer's status, and the table or why not.
async fn put(rig: &Rig, field: &str, body: Value) -> (StatusCode, Value) {
    let path = format!("/api/collections/shop/articles/fields/{field}");
    rig.call(Method::PATCH, &path, Some(&rig.token), Some(body)).await
}

/// What was said of the articles' columns, each its field and what was done.
async fn said(rig: &Rig) -> Vec<(String, String)> {
    let query =
        journal::EventQuery { topics: "collection.fields".to_string(), limit: 1000, ..Default::default() };
    let text = |data: &Value, key: &str| data[key].as_str().unwrap_or_default().to_string();
    rig.said(query)
        .await
        .into_iter()
        .filter(|event| event.data["name"] == "articles")
        .map(|event| (text(&event.data, "field"), text(&event.data, "did")))
        .collect()
}

#[tokio::test]
async fn a_column_put_somewhere_stands_there_for_everybody_and_stays_there_when_its_table_is_declared_again()
{
    let rig = Rig::new().await;
    shelf(&rig).await;
    assert_eq!(names(&rig).await, ["title", "rating", "notes", "link"]);

    // Just after another, before them all and after them all, each one write said once.
    let (status, table) = put(&rig, "link", json!({ "after": "title" })).await;
    assert_eq!(status, StatusCode::OK, "{table}");
    let answered: Vec<&str> =
        table["fields"].as_array().unwrap().iter().filter_map(|one| one["name"].as_str()).collect();
    assert_eq!(answered, ["title", "link", "rating", "notes"], "the table as it now is, in its answer");
    assert_eq!(table["order_chosen"], json!(["title", "link", "rating", "notes"]));
    assert_eq!(put(&rig, "notes", json!({ "first": true })).await.0, StatusCode::OK);
    assert_eq!(names(&rig).await, ["notes", "title", "link", "rating"]);
    assert_eq!(put(&rig, "title", json!({ "last": true })).await.0, StatusCode::OK);
    assert_eq!(names(&rig).await, ["notes", "link", "rating", "title"]);
    let placed: Vec<(String, String)> =
        said(&rig).await.into_iter().filter(|(_, did)| did == "placed").collect();
    let fields: Vec<&str> = placed.iter().map(|(field, _)| field.as_str()).collect();
    assert_eq!(fields, ["link", "notes", "title"], "each put somewhere said once");

    // Said of the order whoever put it sees, which a client that shows the columns otherwise sends.
    let seen = json!({ "after": "rating", "standing": ["title", "rating", "notes", "link"] });
    assert_eq!(put(&rig, "link", seen).await.0, StatusCode::OK);
    assert_eq!(names(&rig).await, ["title", "rating", "link", "notes"]);

    // A column somebody adds stands after them; declared again, the order chosen stands, and what is
    // declared since stands just after the field it is declared after.
    let added =
        rig.send("/api/collections/shop/articles/fields", json!({ "label": "Mood", "kind": "text" })).await;
    assert!(added.get("error").is_none(), "{added}");
    assert_eq!(names(&rig).await, ["title", "rating", "link", "notes", "mood"]);
    assert_eq!(put(&rig, "mood", json!({ "after": "title" })).await.0, StatusCode::OK);
    applied(&rig, "again", json!({ "author": "yes" })).await;
    assert_eq!(names(&rig).await, ["title", "author", "mood", "rating", "link", "notes"]);

    // A column taken away leaves the rest where they stood.
    let path = "/api/collections/shop/articles/fields/mood";
    assert_eq!(rig.call(Method::DELETE, path, Some(&rig.token), None).await.0, StatusCode::OK);
    applied(&rig, "third", json!({ "author": "still" })).await;
    assert_eq!(names(&rig).await, ["title", "author", "rating", "link", "notes"]);
}

#[tokio::test]
async fn a_column_put_nowhere_it_can_stand_is_refused_in_a_sentence_and_the_order_is_left_as_it_was() {
    let rig = Rig::new().await;
    shelf(&rig).await;
    for (field, body, why) in [
        ("link", json!({ "after": "link" }), "cannot stand after itself"),
        ("link", json!({ "after": "nope" }), "has no field called `nope`"),
        ("nope", json!({ "first": true }), "has no field called `nope`"),
        ("link", json!({ "first": true, "last": true }), "say where the column stands, one way"),
        ("link", json!({ "first": "yes" }), "say where the column stands, one way"),
        ("link", json!({ "last": true, "standing": "title" }), "`standing` is the table's columns by name"),
    ] {
        let (status, answer) = put(&rig, field, body.clone()).await;
        assert!(status.is_client_error(), "{body}: {status} {answer}");
        assert!(answer.to_string().contains(why), "{body}: {answer}");
    }
    assert_eq!(names(&rig).await, ["title", "rating", "notes", "link"]);
    assert!(said(&rig).await.iter().all(|(_, did)| did != "placed"));
    // Nobody put it in order: nothing chosen is kept.
    let tables = rig.read("/api/collections?project=shop").await;
    let articles =
        tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == "articles").cloned();
    assert!(articles.unwrap().get("order_chosen").is_none());
}
