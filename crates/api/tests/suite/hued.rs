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
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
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

/// A `shop` project with the board that ships.
async fn boarded(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let board = json!({ "blueprint": "std/board", "project": "shop", "wait": true });
    assert_eq!(rig.send("/api/apply", board).await["finished"]["status"], "ok");
}

#[tokio::test]
async fn a_boards_columns_that_ship_are_drawn_as_progress_and_a_colour_chosen_stands_over_its_columns() {
    let rig = &Rig::new().await;
    boarded(rig).await;
    let status = field(rig, "board", "status").await;
    assert_eq!(
        status["colours"],
        json!({ "backlog": "grey", "ready": "yellow", "doing": "blue", "review": "purple", "done": "green" }),
        "{status}"
    );

    // Chosen as any option's colour is, it stands over the column's, and the board applied again keeps it.
    let path = "/api/collections/shop/board/fields/status";
    let (status, changed) =
        rig.call(Method::PATCH, path, Some(&rig.token), Some(json!({ "colours": { "done": "red" } }))).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    let again = json!({ "blueprint": "std/board", "project": "shop", "wait": true, "force": true });
    assert_eq!(rig.send("/api/apply", again).await["finished"]["status"], "ok");
    let status = field(rig, "board", "status").await;
    assert_eq!(status["colours_chosen"], json!({ "done": "red" }), "{status}");
    assert_eq!(status["colours"]["done"], "green", "{status}");
}

/// Asks the board's door to draw its columns so: what was answered.
async fn draw(rig: &Rig, token: &str, body: Value) -> (StatusCode, Value) {
    rig.call(Method::POST, "/api/board/shop/columns", Some(token), Some(body)).await
}

#[tokio::test]
async fn a_boards_door_draws_its_columns_in_colours_and_refuses_a_word_that_is_no_colour_naming_the_column() {
    let rig = &Rig::new().await;
    boarded(rig).await;
    let board = rig.read("/api/board/shop").await;
    let shipped =
        json!({ "backlog": "grey", "ready": "yellow", "doing": "blue", "review": "purple", "done": "green" });
    assert_eq!(board["colours"], shipped, "{board}");

    // A column added has none until it is given one; given one, it is chosen over nothing declared.
    let columns = json!(["backlog", "ready", "doing", "blocked", "review", "done"]);
    let (status, set) = draw(rig, &rig.token, json!({ "columns": columns })).await;
    assert_eq!(status, StatusCode::OK, "{set}");
    assert_eq!(set["colours"], shipped, "{set}");
    let (status, set) =
        draw(rig, &rig.token, json!({ "colours": { "blocked": "red", "done": "Gray" } })).await;
    assert_eq!(status, StatusCode::OK, "{set}");
    assert_eq!(set["colours"]["blocked"], "red", "{set}");
    assert_eq!(set["colours"]["done"], "grey", "{set}");
    let status_field = field(rig, "board", "status").await;
    assert_eq!(status_field["colours_chosen"], json!({ "blocked": "red", "done": "grey" }), "{status_field}");
    assert_eq!(status_field["colours"]["done"], "green", "what the board declares is kept beside it");
    // Drawn as declared again: done is green once more.
    let (status, set) = draw(rig, &rig.token, json!({ "colours": { "done": null } })).await;
    assert_eq!(status, StatusCode::OK, "{set}");
    assert_eq!(set["colours"]["done"], "green", "{set}");

    for (body, words) in [
        (
            json!({ "colours": { "done": "teal" } }),
            "the column `done` cannot be drawn in `teal`: the colours are default, grey, brown, orange, yellow, green, blue, purple, pink, red",
        ),
        (
            json!({ "colours": { "shipped": "green" } }),
            "`shipped` is not a column of this board; its columns are: backlog, ready, doing, blocked, review, done",
        ),
        (json!({ "colours": ["green"] }), "`colours` says a colour for each column"),
        (json!({}), "say `columns`"),
    ] {
        let (status, refused) = draw(rig, &rig.token, body.clone()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}: {refused}");
        assert!(said(&refused).contains(words), "{words}: {refused}");
    }
    assert_eq!(rig.read("/api/board/shop").await["colours"]["blocked"], "red", "nothing refused was written");

    // It takes what changing the board's columns and a table's columns takes.
    let clerk = key(rig, &["projects:read", "board"]).await;
    let (status, refused) = draw(rig, &clerk, json!({ "colours": { "done": "pink" } })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
}

#[tokio::test]
async fn the_boards_file_says_the_colour_of_each_column_and_applied_draws_them_so() {
    let rig = &Rig::new().await;
    boarded(rig).await;
    rig.send("/api/projects/shop/settings/board/export", json!({})).await;
    let dir = std::path::PathBuf::from(rig.read("/api/projects/shop").await["path"].as_str().unwrap());
    let file = dir.join(brand::ID).join(settings::file::kind("board").unwrap().folder).join("shop.toml");
    let text = std::fs::read_to_string(&file).unwrap();
    let shipped = "colours = { backlog = \"grey\", ready = \"yellow\", doing = \"blue\", review = \"purple\", done = \"green\" }";
    assert!(text.contains(shipped), "{text}");
    let apply = |text: String| async move {
        let body = json!({ "text": text, "over": true });
        rig.call(Method::POST, "/api/projects/shop/settings/board/apply", Some(&rig.token), Some(body)).await
    };

    // Done drawn pink, and backlog left out: drawn as the board declares, grey.
    let pinked = text.replace(shipped, "colours = { done = \"pink\", ready = \"yellow\", doing = \"blue\" }");
    let (status, applied) = apply(pinked).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    let status_field = field(rig, "board", "status").await;
    assert_eq!(status_field["colours_chosen"], json!({ "done": "pink" }), "{status_field}");
    // Written again as the rows say, left to right, what was left out with it.
    let written = std::fs::read_to_string(&file).unwrap();
    let now = "colours = { backlog = \"grey\", ready = \"yellow\", doing = \"blue\", review = \"purple\", done = \"pink\" }";
    assert!(written.contains(now), "{written}");
    let versions = rig.read("/api/projects/shop/settings/board").await;
    assert!(versions.to_string().contains("drew the board's columns `done` pink"), "{versions}");

    // A word that is no colour, or a column the board does not have, is refused, and nothing is drawn.
    for (wrong, words) in [
        (
            "colours = { done = \"teal\" }",
            "the column `done` cannot be drawn in `teal`: the colours are default",
        ),
        ("colours = { shipped = \"green\" }", "`shipped` is not a column of this board"),
        ("colours = \"green\"", "`colours` is the colour each of the board's columns is drawn in"),
    ] {
        let (status, refused) = apply(written.replace(now, wrong)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{wrong}: {refused}");
        assert!(said(&refused).contains(words), "{words}: {refused}");
    }
    assert_eq!(field(rig, "board", "status").await["colours_chosen"], json!({ "done": "pink" }));
}

#[tokio::test]
async fn a_board_made_before_its_columns_had_colours_is_given_those_of_the_columns_that_ship_and_nothing_else()
 {
    let mut rig = Rig::new().await;
    boarded(&rig).await;
    let columns = json!(["backlog", "ready", "doing", "waiting", "done"]);
    assert_eq!(draw(&rig, &rig.token.clone(), json!({ "columns": columns })).await.0, StatusCode::OK);
    // Left as an earlier version made it, with the daemon away: its status says no colours.
    let file = rig.kept_in("shop");
    rig.stop().await;
    let db = rusqlite::Connection::open(&file).unwrap();
    let read = "SELECT fields FROM collections WHERE project = 'shop' AND name = 'board'";
    let fields: String = db.query_row(read, [], |row| row.get(0)).unwrap();
    let mut fields: Vec<Value> = serde_json::from_str(&fields).unwrap();
    // As it was, but for the colour declared of a column it no longer offers, which it is not given again.
    let mut before = fields.clone();
    for field in before.iter_mut().filter(|field| field["name"] == "status") {
        field["colours"].as_object_mut().unwrap().remove("review");
    }
    for field in fields.iter_mut().filter(|field| field["name"] == "status") {
        field.as_object_mut().unwrap().remove("colours");
    }
    let write = "UPDATE collections SET fields = ?1 WHERE project = 'shop' AND name = 'board'";
    db.execute(write, [serde_json::to_string(&fields).unwrap()]).unwrap();
    drop(db);
    rig.start().await;

    let board = rig.read("/api/board/shop").await;
    let given = json!({ "backlog": "grey", "ready": "yellow", "doing": "blue", "done": "green" });
    assert_eq!(board["colours"], given, "the shipped names, and none for a column of its own: {board}");
    // Nothing else of it changed.
    let db = rusqlite::Connection::open(rig.kept_in("shop")).unwrap();
    let fields: String = db.query_row(read, [], |row| row.get(0)).unwrap();
    let after: Vec<Value> = serde_json::from_str(&fields).unwrap();
    assert_eq!(after, before, "the board is as it was before its colours were taken away, of what it offers");
}
