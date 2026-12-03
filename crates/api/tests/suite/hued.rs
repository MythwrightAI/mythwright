//! The colour each option of a choice is drawn in (`typed::hues`): said
//! where its table is declared, chosen through the door by whoever may
//! change the table's columns, of a table kept by what declares it too,
//! standing over the declaration and kept when it is said again; and the
//! words that are no colour, or no option, refused in sentences.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::held::{key, said};

const TABLES: &str = "blueprint: hued
permissions: [projects]
steps:
  stock:
    do: collection.ensure
    with:
      name: stock
      fields:
        title: { type: text, required: true }
        stage: { type: choice, of: [new, old, gone], colours: { old: red, New: Gray } }
  runs:
    do: collection.ensure
    with:
      name: runs
      by_hand: false
      fields:
        title: { type: text, required: true }
        result: { type: choice, of: [passed, failed] }
";

async fn applied(rig: &Rig, source: &str) -> Value {
    rig.send("/api/apply", json!({ "source": source, "project": "shop", "wait": true })).await
}

/// One field of a table as the daemon hands it out to the rig's owner.
async fn field(rig: &Rig, table: &str, name: &str) -> Value {
    let tables = rig.read("/api/collections?project=shop").await;
    let found = tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == table).cloned();
    let table = found.unwrap_or_else(|| panic!("the shop has no {table}: {tables}"));
    table["fields"].as_array().unwrap().iter().find(|one| one["name"] == name).cloned().unwrap()
}

#[tokio::test]
async fn a_choices_options_are_drawn_in_the_colours_declared_and_chosen_and_what_is_chosen_stands_and_is_kept()
 {
    let rig = &Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop" })).await;
    assert_eq!(applied(rig, TABLES).await["finished"]["status"], "ok");
    // As declared: each option's word as the field has it, each colour as it is kept, `gray` the same as `grey`.
    let stage = field(rig, "stock", "stage").await;
    assert_eq!(stage["colours"], json!({ "new": "grey", "old": "red" }), "{stage}");
    assert_eq!(stage.get("colours_chosen"), None, "{stage}");
    // A field that says nothing of colours says nothing, as one kept before colours did.
    assert_eq!(field(rig, "runs", "result").await.get("colours"), None);

    let path = |table: &str, name: &str| format!("/api/collections/shop/{table}/fields/{name}");
    let ask = |token: String, at: String, body: Value| async move {
        rig.call(Method::PATCH, &at, Some(&token), Some(body)).await
    };
    let owner = rig.token.clone();
    let (status, changed) =
        ask(owner.clone(), path("stock", "stage"), json!({ "colours": { "new": "green", "old": "red" } }))
            .await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    let told = rig.event("collection.fields", |event| event.data["did"] == "coloured").await;
    assert_eq!(told.data, json!({ "project": "shop", "name": "stock", "field": "stage", "did": "coloured" }));
    let stage = field(rig, "stock", "stage").await;
    assert_eq!(stage["colours_chosen"], json!({ "new": "green", "old": "red" }), "{stage}");
    assert_eq!(
        stage["colours"],
        json!({ "new": "grey", "old": "red" }),
        "what is declared is kept beside it"
    );

    // Declared again with other colours, what was chosen stands, the one chosen as declared too.
    let again = TABLES.replace("colours: { old: red, New: Gray }", "colours: { old: blue, gone: brown }");
    assert_eq!(applied(rig, &again).await["finished"]["status"], "ok");
    let stage = field(rig, "stock", "stage").await;
    assert_eq!(stage["colours"], json!({ "gone": "brown", "old": "blue" }), "{stage}");
    assert_eq!(stage["colours_chosen"], json!({ "new": "green", "old": "red" }), "{stage}");

    // One let go is drawn as declared again.
    let (status, _) = ask(owner.clone(), path("stock", "stage"), json!({ "colours": { "old": null } })).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(field(rig, "stock", "stage").await["colours_chosen"], json!({ "new": "green" }));

    // Of a table its rows are not written by hand in, the colours are chosen all the same: they give nothing.
    let (status, kept) = ask(
        owner.clone(),
        path("runs", "result"),
        json!({ "colours": { "failed": "red", "passed": "green" } }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    assert_eq!(
        field(rig, "runs", "result").await["colours_chosen"],
        json!({ "failed": "red", "passed": "green" })
    );

    // What is no colour, no option, or no choice, is refused, saying what would be.
    for (at, body, words) in [
        (
            path("stock", "stage"),
            json!({ "colours": { "old": "teal" } }),
            "`teal` is no colour an option is drawn in; there are: default, grey, brown, orange, yellow, green, blue, purple, pink, red",
        ),
        (
            path("stock", "stage"),
            json!({ "colours": { "older": "red" } }),
            "`older` is not something `stage` offers: new, old, gone",
        ),
        (
            path("stock", "title"),
            json!({ "colours": { "x": "red" } }),
            "`title` holds a `text`, and only the options of a choice are drawn in colours",
        ),
        (path("stock", "stage"), json!({ "colours": ["red"] }), "`colours` says a colour for each option"),
    ] {
        let (status, refused) = ask(owner.clone(), at.clone(), body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{at}: {refused}");
        assert!(said(&refused).contains(words), "{refused}");
    }

    // Whoever may save a view and not change the table's columns is refused, as they are adding one.
    let clerk = key(rig, &["projects:read", "records"]).await;
    let (status, refused) = ask(clerk, path("stock", "stage"), json!({ "colours": { "old": "red" } })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("needs `columns`"), "{refused}");

    // A declaration that says a colour of nothing it offers, or a colour of a field that is no choice, is refused.
    for (written, words) in [
        (
            "colours: { older: red }",
            "the field `stage` says `colours`, of `older`, which is not one of what it offers",
        ),
        ("colours: { old: teal }", "the field `stage` says `colours`, and `teal` is no colour"),
    ] {
        let applied = applied(rig, &TABLES.replace("colours: { old: red, New: Gray }", written)).await;
        assert_ne!(applied["finished"]["status"], "ok", "{applied}");
        assert!(applied.to_string().contains(words), "{words}: {applied}");
    }
}
