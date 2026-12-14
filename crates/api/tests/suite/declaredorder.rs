//! A table's fields stand in the order its blueprint declares them
//! (card 1057), not by name: a blueprint in JavaScript writes them as a
//! map, in the order they are to stand in, and that order is what the
//! table answers. Declared again it stands as it is declared then, with
//! the columns people added after; a declaration that says its `order`
//! outright names its own fields, each once.

use serde_json::{Value, json};

use crate::Rig;

/// A blueprint that declares `articles` with its fields written out of
/// the order of their names; told `author`, with one more after `title`.
/// Its case expects the answer as it is written, and is held to it as
/// the blueprint is loaded.
const SHELF: &str = r#"
var FIELDS = { title: { type: "text", required: true }, rating: { type: "number" }, notes: { type: "text" }, link: { type: "text" } };
var meta = {
  name: "shelf",
  takes: [{ name: "author", kind: "text", default: "" }, { name: "order", kind: "text", default: "" }],
  does: ["collection.ensure"],
  ends: ["on"],
  cases: [
    {
      name: "declares the articles",
      view: { about: { author: "", order: "" }, done: [] },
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
  var said = { name: "articles", fields: fields };
  if (about.order) said.order = about.order.split(",");
  var done = (view.done || []).filter(function (one) { return one.key === "table"; })[0];
  if (!done || done.status === "in hand") return { do: [{ key: "table", do: "collection.ensure", with: said }] };
  if (done.status === "failed") return { do: [{ key: "failed", do: "fail", with: { message: done.why || "" } }] };
  return { end: "on" };
}
"#;

/// Applies the shelf under `key` with `params`, and how its run ended, with why.
async fn applied(rig: &Rig, key: &str, params: Value) -> (String, String) {
    let body = json!({ "blueprint": "shelf", "project": "shop", "key": key, "params": params, "wait": true });
    let finished = rig.send("/api/apply", body).await["finished"].clone();
    let why = finished["steps"][0]["error"].as_str().or(finished["error"].as_str()).unwrap_or_default();
    (finished["status"].as_str().unwrap_or_default().to_string(), why.to_string())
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

#[tokio::test]
async fn a_tables_fields_stand_in_the_order_its_blueprint_declares_them_and_a_column_added_later_after_them()
{
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let loaded = rig.send("/api/blueprints", json!({ "source": SHELF, "file": "shelf.js" })).await;
    assert_eq!(loaded["name"], "shelf", "{loaded}");

    assert_eq!(applied(&rig, "first", json!({})).await, ("ok".to_string(), String::new()));
    assert_eq!(names(&rig).await, ["title", "rating", "notes", "link"]);

    // A column somebody adds stands after what is declared.
    let added =
        rig.send("/api/collections/shop/articles/fields", json!({ "label": "Mood", "kind": "text" })).await;
    assert!(added.get("error").is_none(), "{added}");
    assert_eq!(names(&rig).await, ["title", "rating", "notes", "link", "mood"]);

    // Declared again with one more, it stands as declared now, and the column added stays after.
    assert_eq!(applied(&rig, "again", json!({ "author": "yes" })).await.0, "ok");
    assert_eq!(names(&rig).await, ["title", "author", "rating", "notes", "link", "mood"]);

    // An order said outright stands first, and what it leaves out by name after.
    assert_eq!(applied(&rig, "said", json!({ "order": "link,title" })).await.0, "ok");
    assert_eq!(names(&rig).await, ["link", "title", "notes", "rating", "mood"]);

    // One that names what is no field, or a field twice, is refused and the table is left as it was.
    for (order, why) in [
        ("title,nope", "`order` names `nope`, which is none of the fields it declares"),
        ("title,link,title", "`order` names `title` twice: each field stands in one place"),
    ] {
        let (status, said) =
            applied(&rig, &format!("wrong-{}", order.len()), json!({ "order": order })).await;
        assert_eq!(status, "failed", "{order}");
        assert!(said.contains(why), "{order}: {said}");
    }
    assert_eq!(names(&rig).await, ["link", "title", "notes", "rating", "mood"]);
}
