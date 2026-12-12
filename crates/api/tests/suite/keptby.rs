//! Whether people write a table's rows, said of it by whoever may change
//! its columns (`PUT /api/collections/{project}/{name}/by-hand`): both
//! ways, each said in the write that keeps it, kept when the table is
//! declared again, and never over a blueprint that declares the table
//! `by_hand: false`. Said so, its rows are refused to every door but what
//! keeps it, and mended by hand only by a deliberate override.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::held::{applied, key, said};

/// A table declared by the blueprint `name`, with `more` said of it.
fn declared(name: &str, more: &str) -> String {
    format!(
        "blueprint: {name}\nsteps:\n  made:\n    do: collection.ensure\n    with:\n      name: {name}\n{more}      fields:\n        title: {{ type: text, required: true }}\n"
    )
}

/// Shop, with a board and a table made from the side panel, `reading`.
async fn shop() -> Rig {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let board = json!({ "blueprint": "std/board", "project": "shop", "wait": true });
    assert_eq!(rig.send("/api/apply", board).await["finished"]["status"], "ok");
    let params = json!({ "name": "reading", "layout": "table" });
    let made = json!({ "blueprint": "std/table", "project": "shop", "key": "table-reading", "params": params, "wait": true });
    assert_eq!(rig.send("/api/apply", made).await["finished"]["status"], "ok");
    rig
}

/// Says whether people write `name`'s rows, as whoever `token` is.
async fn switched(rig: &Rig, token: &str, name: &str, by_hand: bool) -> (StatusCode, Value) {
    let at = format!("/api/collections/shop/{name}/by-hand");
    rig.call(Method::PUT, &at, Some(token), Some(json!({ "by_hand": by_hand }))).await
}

/// What the shop's table `name` says of itself to whoever reads its tables.
async fn table(rig: &Rig, name: &str) -> Value {
    let tables = rig.read("/api/collections?project=shop").await;
    let found = tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == name).cloned();
    found.unwrap_or_else(|| panic!("the shop has no table called {name}: {tables}"))
}

/// What was said of the shop's tables being written by hand or not, oldest first.
async fn said_of(rig: &Rig) -> Vec<Value> {
    let query =
        journal::EventQuery { topics: "collection.by_hand".to_string(), limit: 100, ..Default::default() };
    rig.said(query).await.into_iter().map(|event| event.data.clone()).collect()
}

#[tokio::test]
async fn a_table_made_from_the_side_panel_is_said_to_be_written_by_what_keeps_it_and_by_hand_again_each_said_once()
 {
    let rig = shop().await;
    assert!(table(&rig, "reading").await.get("by_hand_chosen").is_none(), "written by hand, as it was made");
    let (status, kept) = switched(&rig, &rig.token, "reading", false).await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    assert_eq!(kept["by_hand_chosen"], json!(false), "{kept}");
    assert_eq!(table(&rig, "reading").await["by_hand_chosen"], json!(false));
    let heard = rig.event("collection.by_hand", |event| event.data["name"] == "reading").await;
    assert_eq!((heard.data["project"].clone(), heard.data["by_hand"].clone()), (json!("shop"), json!(false)));
    assert!(heard.data["by"].as_str().is_some_and(|by| !by.is_empty()), "{:?}", heard.data);
    // Said again, it is so already: no write, and nothing said.
    assert_eq!(switched(&rig, &rig.token, "reading", false).await.0, StatusCode::OK);
    assert_eq!(said_of(&rig).await.len(), 1);
    // And back: people write its rows again, said once.
    let (status, back) = switched(&rig, &rig.token, "reading", true).await;
    assert_eq!(status, StatusCode::OK, "{back}");
    assert!(back.get("by_hand_chosen").is_none(), "{back}");
    let heard = said_of(&rig).await;
    assert_eq!(
        heard.iter().map(|one| one["by_hand"].clone()).collect::<Vec<_>>(),
        [json!(false), json!(true)]
    );
    // Asked with no `by_hand`, it is refused in a sentence that says what is needed.
    let at = "/api/collections/shop/reading/by-hand";
    let (status, refused) = rig.call(Method::PUT, at, Some(&rig.token), Some(json!({ "kept": true }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(said(&refused).contains("`by_hand` is needed"), "{refused}");
}

#[tokio::test]
async fn whoever_may_not_change_a_tables_columns_is_refused_and_a_board_is_never_said_to_be_kept() {
    let rig = shop().await;
    // Changing columns takes `columns` beside writing records: a key that writes records and no more is refused.
    let writes = key(&rig, &["projects", "records"]).await;
    let (status, refused) = switched(&rig, &writes, "reading", false).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let reads = key(&rig, &["projects:read", "records:read", "columns"]).await;
    assert_eq!(switched(&rig, &reads, "reading", false).await.0, StatusCode::FORBIDDEN);
    assert!(table(&rig, "reading").await.get("by_hand_chosen").is_none(), "as it was");
    assert!(said_of(&rig).await.is_empty());
    let shapes = key(&rig, &["projects", "records", "columns"]).await;
    assert_eq!(switched(&rig, &shapes, "reading", false).await.0, StatusCode::OK);
    // A board has a page of its own kind, and a table the project has not got is not there.
    let (status, refused) = switched(&rig, &rig.token, "board", false).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(said(&refused).contains("only a table of plain records"), "{refused}");
    assert_eq!(switched(&rig, &rig.token, "nowhere", false).await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_table_its_blueprint_declares_not_written_by_hand_is_refused_being_written_by_hand_in_words_naming_the_blueprint()
 {
    let rig = shop().await;
    let runs = declared("runs", "      by_hand: false\n");
    assert_eq!(applied(&rig, &rig.token, &runs).await, ("ok".to_string(), String::new()));
    let (status, refused) = switched(&rig, &rig.token, "runs", true).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(said(&refused).contains("declared by the blueprint `runs` with `by_hand: false`"), "{refused}");
    assert_eq!(table(&rig, "runs").await["by_hand"], json!(false), "as it was");
    // Said to be kept, it is so already: nothing is written or said.
    assert_eq!(switched(&rig, &rig.token, "runs", false).await.0, StatusCode::OK);
    assert!(table(&rig, "runs").await.get("by_hand_chosen").is_none());
    assert!(said_of(&rig).await.is_empty());

    // Declared saying nothing, somebody's choice is kept when it is declared again, and stands under a declaration
    // that says `by_hand: false` too; declared saying nothing again, the choice is what it was.
    // (A text applied again as it was is the same done twice, and declares nothing: each declaration is called
    // something else.)
    let notes = |title: &str| declared("notes", &format!("      title: {title}\n"));
    assert_eq!(applied(&rig, &rig.token, &notes("Notes")).await.0, "ok");
    assert_eq!(switched(&rig, &rig.token, "notes", false).await.0, StatusCode::OK);
    assert_eq!(applied(&rig, &rig.token, &notes("Our notes")).await.0, "ok");
    assert_eq!(table(&rig, "notes").await["by_hand_chosen"], json!(false), "kept across a declaration");
    assert_eq!(applied(&rig, &rig.token, &declared("notes", "      by_hand: false\n")).await.0, "ok");
    assert_eq!(switched(&rig, &rig.token, "notes", true).await.0, StatusCode::CONFLICT);
    assert_eq!(applied(&rig, &rig.token, &notes("Notes kept")).await.0, "ok");
    let notes = table(&rig, "notes").await;
    assert!(notes.get("by_hand").is_none() && notes["by_hand_chosen"] == json!(false), "{notes}");
    assert_eq!(switched(&rig, &rig.token, "notes", true).await.0, StatusCode::OK);
}

#[tokio::test]
async fn a_table_said_to_be_kept_is_refused_a_row_by_hand_and_mended_by_a_deliberate_override() {
    let rig = shop().await;
    assert_eq!(switched(&rig, &rig.token, "reading", false).await.0, StatusCode::OK);
    // What `mw record add` asks, and what changes a row: refused, saying how to have people write it again.
    let at = "/api/collections/shop/reading/records";
    let row = json!({ "fields": { "title": "Dune" } });
    let (status, refused) = rig.call(Method::POST, at, Some(&rig.token), Some(row.clone())).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    for words in ["as somebody said in its Details", "record kept shop reading by-hand", "--override"] {
        assert!(said(&refused).contains(words), "{words}: {refused}");
    }
    let over = format!("{at}?override=true");
    let (status, added) = rig.call(Method::POST, &over, Some(&rig.token), Some(row)).await;
    assert_eq!(status, StatusCode::OK, "{added}");
    let id = added["id"].as_str().unwrap().to_string();
    let change = Some(json!({ "fields": { "title": "Emma" } }));
    let (status, _) =
        rig.call(Method::PATCH, &format!("/api/records/{id}"), Some(&rig.token), change.clone()).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, changed) =
        rig.call(Method::PATCH, &format!("/api/records/{id}?override=true"), Some(&rig.token), change).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    // A blueprint of the project's own that does not keep it is refused too.
    let adds = "blueprint: adds\nsteps:\n  added:\n    do: record.add\n    with:\n      collection: reading\n      fields: { title: Ulysses }\n";
    let (ended, why) = applied(&rig, &rig.token, adds).await;
    assert!(ended != "ok" && why.contains("as somebody said in its Details"), "{ended}: {why}");
    let rows = rig.read("/api/collections/shop/reading/records").await;
    let titles: Vec<&str> = rows["records"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["data"]["title"].as_str().unwrap_or_default())
        .collect();
    assert_eq!(titles, ["Emma"], "{rows}");
    assert_eq!(table(&rig, "reading").await["by_hand_chosen"], json!(false), "and it is kept as it was said");
}
