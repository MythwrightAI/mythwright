//! The views of a table are shared or private (`typed::whose`), and what
//! somebody changes of a shared one is theirs alone until they save it
//! for everybody (`people::drafted`), by the routes that read and change
//! them.
//!
//! Each journey has two people of the factory, Mira and Theo, and an
//! agent that joined it: a private view is nobody's but its maker's, by
//! any way of reading there is, an event included; a draft is one
//! person's; Save for everyone and Share with everyone write the shared
//! view; and every view kept from before is shared.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{Told, key, person, signed_in};

/// A `shop` project with a board, two cards on it (one labelled `ui`),
/// and an agent that joined the factory with what an agent usually holds:
/// its token.
async fn shop(rig: &Rig) -> String {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
    rig.send("/api/board/shop/items", json!({ "title": "Quay", "labels": ["ui"] })).await;
    rig.send("/api/board/shop/items", json!({ "title": "Jetty" })).await;
    let invited = rig
        .send("/api/agent/invite", json!({ "name": "walls", "project": "shop", "template": "helper" }))
        .await;
    let body = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    joined["token"].as_str().unwrap().to_string()
}

/// What `token` is answered, which is to go well.
async fn asks(rig: &Rig, token: &str, method: Method, path: &str, body: Option<Value>) -> Value {
    let (status, answer) = rig.call(method.clone(), path, Some(token), body).await;
    assert_eq!(status, StatusCode::OK, "{method} {path}: {answer}");
    answer
}

/// The views of the board `token` sees, by name, each with who sees it.
async fn views(rig: &Rig, token: &str) -> Vec<(String, String)> {
    let listed = asks(rig, token, Method::GET, "/api/collections/shop/board/views", None).await;
    let each = listed["views"].as_array().unwrap().iter();
    each.map(|view| (view["name"].as_str().unwrap().into(), view["visibility"].as_str().unwrap().into()))
        .collect()
}

/// Every way `token` could read the board's views: the views, the
/// project's tables, the rows of the view, and what they heard.
async fn anywhere(rig: &Rig, token: &str) -> String {
    let mut said = String::new();
    for path in ["/api/collections/shop/board/views", "/api/collections?project=shop", "/api/collections"] {
        said.push_str(&asks(rig, token, Method::GET, path, None).await.to_string());
    }
    said
}

#[tokio::test]
async fn a_private_view_is_its_makers_alone_seen_by_no_other_person_nor_any_agent_until_it_is_shared() {
    let rig = Rig::new().await;
    let walls = shop(&rig).await;
    let (mira, theo) = (person(&rig, "Mira").await, person(&rig, "Theo").await);
    let (mut to_theo, mut to_walls) = (Told::of(&rig, &theo.token).await, Told::of(&rig, &walls).await);

    // Mira makes a view: it is hers alone, said so, with her as its owner.
    let body = json!({ "name": "Quince", "kind": "table" });
    let made = asks(&rig, &mira.token, Method::POST, "/api/collections/shop/board/views", Some(body)).await;
    let quince = made["views"].as_array().unwrap().iter().find(|view| view["name"] == "Quince").unwrap();
    assert_eq!((&quince["visibility"], &quince["owner"]), (&json!("private"), &json!(mira.actor)));
    let board = || vec![("board".to_string(), "shared".to_string()), ("order".into(), "shared".into())];
    assert_eq!(views(&rig, &mira.token).await, [board(), vec![("Quince".into(), "private".into())]].concat());
    // What says it was saved is hers to hear alone.
    let said = rig.event("collection.views", |event| event.data["view"] == "Quince").await;
    assert_eq!(said.source.takes.as_deref(), Some(kernel::principal::own(&mira.actor).as_str()));

    // Nobody else sees it, nor its name, by any way of reading: another
    // person, the owner of the factory, an agent.
    for token in [&theo.token, &rig.token, &walls] {
        assert_eq!(views(&rig, token).await, board());
        assert!(!anywhere(&rig, token).await.contains("Quince"), "{token}");
        let (status, _) =
            rig.call(Method::GET, "/api/collections/shop/board/rows?view=Quince", Some(token), None).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        for (method, path) in [
            (Method::DELETE, "/api/collections/shop/board/views/Quince"),
            (Method::POST, "/api/collections/shop/board/views/Quince/share"),
        ] {
            let (status, refused) = rig.call(method, path, Some(token), Some(json!({}))).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{path}: {refused}");
        }
    }
    // A view Theo makes under the name is his own, under a name of its own: he is not told hers is there.
    let body = json!({ "name": "Quince", "kind": "list" });
    asks(&rig, &theo.token, Method::POST, "/api/collections/shop/board/views", Some(body)).await;
    assert_eq!(
        views(&rig, &theo.token).await,
        [board(), vec![("Quince 2".into(), "private".into())]].concat()
    );
    assert_eq!(views(&rig, &mira.token).await.len(), 3);
    // A shared change is heard by everybody: nothing of hers came before it.
    let body = json!({ "name": "Medlar", "kind": "table" });
    let medlar = asks(&rig, &rig.token, Method::POST, "/api/collections/shop/board/views", Some(body)).await;
    assert!(medlar.to_string().contains("Medlar"));
    asks(&rig, &rig.token, Method::POST, "/api/collections/shop/board/views/Medlar/share", None).await;
    to_theo.until("Medlar").await;
    to_walls.until("Medlar").await;
    assert!(!to_theo.heard.contains("Quince\"") && !to_walls.heard.contains("Quince"), "{}", to_walls.heard);

    // Shared with everyone, it is everybody's: Theo's and the agent's.
    let shared =
        asks(&rig, &mira.token, Method::POST, "/api/collections/shop/board/views/Quince/share", None).await;
    let quince = shared["views"].as_array().unwrap().iter().find(|view| view["name"] == "Quince").unwrap();
    assert_eq!(quince["visibility"], "shared");
    to_walls.until("\"Quince\"").await;
    for token in [&theo.token, &walls] {
        assert!(views(&rig, token).await.contains(&("Quince".into(), "shared".into())));
    }
    asks(&rig, &walls, Method::GET, "/api/collections/shop/board/rows?view=Quince", None).await;
    // Sharing takes changing the table: a key of Theo's that only reads it shares nothing of his.
    let reads = key(&rig, &theo.token, &["projects:read", "board:read"]).await;
    let (status, _) = rig
        .call(Method::POST, "/api/collections/shop/board/views/Quince%202/share", Some(&reads), None)
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert!(views(&rig, &mira.token).await.iter().all(|(name, _)| name != "Quince 2"));
}

#[tokio::test]
async fn only_the_owner_can_make_a_shared_view_private_again_and_its_changes_survive_a_reload() {
    let rig = Rig::new().await;
    let walls = shop(&rig).await;
    let (mira, theo) = (person(&rig, "Mira").await, person(&rig, "Theo").await);
    let path = "/api/collections/shop/board/views";
    let share = &format!("{path}/Quince/share");
    let body = json!({"name": "Quince", "kind": "table"});
    asks(&rig, &mira.token, Method::POST, path, Some(body)).await;
    asks(&rig, &mira.token, Method::POST, share, None).await;
    let changed = json!({"name": "Quince", "kind": "list"});
    asks(&rig, &theo.token, Method::POST, path, Some(changed)).await;
    let reads = key(&rig, &mira.token, &["projects:read", "board:read"]).await;
    for token in [&theo.token, &reads] {
        let (status, _) = rig.call(Method::DELETE, share, Some(token), None).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }
    assert!(views(&rig, &theo.token).await.contains(&("Quince".into(), "shared".into())));
    let mut told = Told::of(&rig, &theo.token).await;
    asks(&rig, &mira.token, Method::DELETE, share, None).await;
    told.until("\"Quince\"").await;
    let listed = asks(&rig, &mira.token, Method::GET, path, None).await;
    let view = listed["views"].as_array().unwrap().iter().find(|v| v["name"] == "Quince").unwrap();
    assert_eq!(view["owner"], mira.actor);
    assert_eq!(view["visibility"], "private");
    assert_eq!(view["kind"], "list");
    for token in [&theo.token, &walls] {
        assert!(!anywhere(&rig, token).await.contains("Quince"));
    }
    asks(&rig, &mira.token, Method::POST, share, None).await;
    assert!(views(&rig, &theo.token).await.contains(&("Quince".into(), "shared".into())));
}

#[tokio::test]
async fn a_change_to_a_shared_view_is_one_persons_alone_until_they_save_it_for_everybody() {
    let rig = Rig::new().await;
    let walls = shop(&rig).await;
    let (mira, theo) = (person(&rig, "Mira").await, person(&rig, "Theo").await);
    let mut to_mira = Told::of(&rig, &mira.token).await;
    let counted = |token: String| {
        let rig = &rig;
        async move {
            asks(rig, &token, Method::GET, "/api/collections/shop/board/rows/counted?view=board", None).await
                ["count"]
                .clone()
        }
    };
    let held = json!({ "kind": "board", "by": "status", "only": { "labels": ["ui"] }, "sort": "newest" });

    // Theo holds the board to `ui` and orders it: kept as his own, with his account.
    let draft = "/api/collections/shop/board/views/board/draft";
    let kept = asks(&rig, &theo.token, Method::PUT, draft, Some(held.clone())).await;
    assert_eq!(kept["drafts"][0]["only"], json!({ "labels": ["ui"] }), "{kept}");
    assert_eq!(kept["drafts"][0]["visibility"], "shared");
    let said = rig.event("drafted.kept", |event| event.data["owner"] == json!(theo.actor)).await;
    assert_eq!(said.source.takes.as_deref(), Some(kernel::principal::own(&theo.actor).as_str()));
    // There for him signed in again, as in another browser; and his rows are read as he has the view.
    let elsewhere = signed_in(&rig, "Theo").await;
    let listed = asks(&rig, &elsewhere, Method::GET, "/api/collections/shop/board/views", None).await;
    assert_eq!(listed["drafts"][0]["sort"], "newest");
    assert_eq!((counted(theo.token.clone()).await, counted(mira.token.clone()).await), (json!(1), json!(2)));
    // Nobody else has it, hears of it, or is shown the view as he has it: not Mira, the owner nor an agent.
    for token in [&mira.token, &rig.token, &walls] {
        let listed = asks(&rig, token, Method::GET, "/api/collections/shop/board/views", None).await;
        assert_eq!(listed["drafts"], json!([]), "{listed}");
        assert!(!anywhere(&rig, token).await.contains("newest"));
    }
    let body = json!({ "name": "Damson", "kind": "table" });
    asks(&rig, &mira.token, Method::POST, "/api/collections/shop/board/views", Some(body)).await;
    to_mira.until("Damson").await;
    assert!(!to_mira.heard.contains("drafted.kept"), "{}", to_mira.heard);
    // An agent keeps no changes of its own: it is told to save the view, or to be a person.
    let (status, refused) = rig.call(Method::PUT, draft, Some(&walls), Some(held.clone())).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("sign in as a person"), "{refused}");

    // Somebody who may only read the table keeps changes of their own too, and cannot save them for everybody.
    let reads = key(&rig, &theo.token, &["projects:read", "board:read"]).await;
    asks(&rig, &reads, Method::PUT, draft, Some(json!({ "kind": "board", "by": "status", "sort": "due" })))
        .await;
    let (status, _) = rig.call(Method::POST, &format!("{draft}/save"), Some(&reads), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let listed = asks(&rig, &mira.token, Method::GET, "/api/collections/shop/board/views", None).await;
    assert_eq!(listed["views"][0]["sort"], Value::Null, "nothing was saved: {listed}");

    // Reset takes it back to the view as it is saved.
    asks(&rig, &theo.token, Method::DELETE, draft, None).await;
    assert_eq!(counted(theo.token.clone()).await, json!(2));
    asks(&rig, &theo.token, Method::PUT, draft, Some(held)).await;

    // Saved for everybody, it is the view everybody sees, and his own changes are no more.
    let saved = asks(&rig, &theo.token, Method::POST, &format!("{draft}/save"), None).await;
    assert_eq!(saved["drafts"], json!([]));
    rig.event("collection.views", |event| event.data["view"] == "board" && event.source.takes.is_none())
        .await;
    let listed = asks(&rig, &mira.token, Method::GET, "/api/collections/shop/board/views", None).await;
    let board = &listed["views"][0];
    assert_eq!(
        (&board["only"], &board["sort"], &board["visibility"]),
        (&json!({ "labels": ["ui"] }), &json!("newest"), &json!("shared"))
    );
    assert_eq!((counted(mira.token.clone()).await, counted(walls.clone()).await), (json!(1), json!(1)));
}

#[tokio::test]
async fn views_kept_from_before_a_view_could_be_private_are_shared() {
    let mut rig = Rig::new().await;
    shop(&rig).await;
    for name in ["Sloe", "Bullace"] {
        let body = json!({ "name": name, "kind": "table" });
        rig.send("/api/collections/shop/board/views", body).await;
        rig.send(&format!("/api/collections/shop/board/views/{name}/share"), json!({})).await;
    }
    let file = rig.kept_in("shop");
    rig.stop().await;
    // The table as a program from before kept it: its views say nothing of who sees them, and the step is to come
    // (with those after it, which keep a field's earlier text, what automations did and a table's type).
    let database = rusqlite::Connection::open(&file).unwrap();
    database
        .execute_batch(
            "UPDATE collections SET views = (
                 SELECT json_group_array(json_remove(json_remove(value, '$.visibility'), '$.owner')) FROM json_each(collections.views)
             ) WHERE name = 'board';
             UPDATE schema_versions SET version = 19 WHERE namespace = 'collections';
             -- The steps after it, which keep earlier text, what automations did, a table's type and each time a
             -- form was sent, the marks on logs, and who wrote a row last, are to come too.
             ALTER TABLE record_attachments DROP COLUMN log;
             ALTER TABLE records DROP COLUMN written_by;
             ALTER TABLE record_history DROP COLUMN log_id;
             DROP TABLE record_earlier;
             DROP TABLE automation_acts;
             DROP TABLE form_sent;
             DROP INDEX collections_automated;
             ALTER TABLE collections DROP COLUMN type;
             ALTER TABLE collections DROP COLUMN type_version;",
        )
        .unwrap();
    let before: String = database
        .query_row("SELECT views FROM collections WHERE name = 'board'", [], |row| row.get(0))
        .unwrap();
    assert!(!before.contains("visibility") && before.contains("Bullace"), "{before}");
    drop(database);
    rig.start().await;

    // Each is shared, in the order it was kept, as the step wrote it into the row.
    let database = rusqlite::Connection::open(&file).unwrap();
    let after: String = database
        .query_row("SELECT views FROM collections WHERE name = 'board'", [], |row| row.get(0))
        .unwrap();
    let after: Vec<Value> = serde_json::from_str(&after).unwrap();
    let said: Vec<(&str, &str)> = after
        .iter()
        .map(|view| (view["name"].as_str().unwrap(), view["visibility"].as_str().unwrap()))
        .collect();
    assert_eq!(said, [("board", "shared"), ("order", "shared"), ("Sloe", "shared"), ("Bullace", "shared")]);
    let mira = person(&rig, "Mira").await;
    assert_eq!(views(&rig, &mira.token).await.len(), 4);
}
