//! A project's parts as rows of the pages' table (card 905, B3): one row for
//! each part a project has, made and taken away by the keeper alone, each
//! called by its kind's word and holding no part's name; drawn nowhere and
//! written by no door until the project's tree is drawn; a row's number
//! never given again; a column somebody called Home before kept as theirs.
//! And who may arrange pages (B1b, `records:arrange`).

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use api::Node;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::hiddenrows::names_id;
use crate::{PATIENCE, Rig, in_time, soon};

/// What the keeper keeps of `project`'s parts: each part's key, the id of its row.
async fn parts(rig: &Rig, project: &str) -> BTreeMap<String, String> {
    let kept = rig.node().app.journal.kv_get(kernel::topics::PARTS, project).await.unwrap();
    kept.map(|kept| serde_json::from_value(kept).unwrap()).unwrap_or_default()
}

/// Waits until what the keeper keeps of `project`'s parts is as `wanted` says: what it is then.
pub(crate) async fn settled(
    rig: &Rig,
    project: &str,
    wanted: impl Fn(&BTreeMap<String, String>) -> bool,
) -> BTreeMap<String, String> {
    let mut heard = rig.follow("record.created,record.removed");
    let waited = tokio::time::timeout(PATIENCE, async {
        loop {
            let now = parts(rig, project).await;
            if wanted(&now) {
                return now;
            }
            heard.next().await.unwrap();
        }
    });
    match waited.await {
        Ok(now) => now,
        Err(_) => {
            panic!("timed out waiting for: {project}'s parts; they are {:?}", parts(rig, project).await)
        }
    }
}

/// Every row of the pages' table, as the owner reads the table.
async fn rows(rig: &Rig) -> Vec<Value> {
    let (status, read) = rig.get("/api/collections/@/topics/records").await;
    assert_eq!(status, StatusCode::OK, "{read}");
    read["records"].as_array().cloned().unwrap_or_default()
}

fn row<'a>(rows: &'a [Value], id: &str) -> &'a Value {
    rows.iter().find(|one| one["id"] == id).unwrap_or_else(|| panic!("no row `{id}` among {rows:?}"))
}

fn number_of(id: &str) -> i64 {
    id.rsplit('-').next().unwrap().parse().unwrap()
}

/// A table of `project`'s, called `name`, declared with what `more` adds (`reads: …`, `beside: …`).
pub(crate) async fn table(rig: &Rig, project: &str, name: &str, more: &str) {
    let text = format!(
        "blueprint: {name}-table\nsteps:\n  made:\n    do: collection.ensure\n    with: {{ name: {name}{more}, fields: {{ title: {{ type: text, required: true }} }} }}\n"
    );
    let applied = rig.send("/api/apply", json!({ "source": text, "project": project, "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
}

/// The factory's first page, which makes the pages' table: its id.
async fn page(rig: &Rig, title: &str) -> String {
    let made = rig.send("/api/pages", json!({ "title": title, "body": "Written." })).await;
    made["id"].as_str().unwrap().to_string()
}

/// What is asked as `token`: its status and what was said.
async fn asked(
    rig: &Rig,
    token: &str,
    method: Method,
    path: &str,
    body: Option<Value>,
) -> (StatusCode, String) {
    let (status, said) = rig.call(method, path, Some(token), body).await;
    (status, said["error"]["message"].as_str().map_or_else(|| said.to_string(), str::to_string))
}

/// A key of the owner's holding `scopes` and nothing else: its token.
async fn key(rig: &Rig, scopes: &[&str]) -> String {
    let made = rig.send("/api/credentials", json!({ "name": "arranger", "scopes": scopes })).await;
    made["token"].as_str().unwrap().to_string()
}

/// Asserts each of `doors` refused with words that have `saying` in them.
async fn each_refused(rig: &Rig, doors: Vec<(Method, String, Option<Value>)>, saying: &str) {
    for (method, path, body) in doors {
        let (status, said) = asked(rig, &rig.token, method.clone(), &path, body).await;
        assert!(status.is_client_error(), "{method} {path} is refused: {status} {said}");
        assert!(said.contains(saying), "{method} {path} says `{saying}`: {said}");
    }
}

const WORDS: &[(&str, &str)] = &[
    ("blueprints", "Blueprints"),
    ("board", "Board"),
    ("design", "Design"),
    ("environments", "Environments"),
    ("git", "Git"),
    ("insights", "Insights"),
    ("pipelines", "Pipelines"),
    ("repo", "Repo"),
    ("root", "Home"),
    ("table:customers", "Table"),
];

#[tokio::test]
async fn a_projects_parts_are_rows_called_by_their_kinds_that_hold_no_name_and_are_listed_nowhere() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["docs"] })).await;
    rig.board("shop").await;
    table(&rig, "shop", "customers", "").await;
    table(&rig, "shop", "secrets", ", reads: private:shop").await;
    // A factory with projects and no page has no pages' table, and so no rows.
    let (status, _) = rig.get("/api/collections/@/topics/records").await;
    assert_ne!(status, StatusCode::OK, "no pages' table before the first page");
    assert!(parts(&rig, "shop").await.is_empty());

    let first = page(&rig, "Board").await;
    let kept = settled(&rig, "shop", |kept| kept.len() == WORDS.len()).await;
    let keys: Vec<&str> = kept.keys().map(String::as_str).collect();
    let wanted: Vec<&str> = WORDS.iter().map(|(key, _)| *key).collect();
    assert_eq!(keys, wanted, "a row for each part, the library and the private table none");
    let all = rows(&rig).await;
    for (key, word) in WORDS {
        let one = row(&all, &kept[*key]);
        assert_eq!(one["data"]["title"], *word, "{one}");
        assert_eq!(one["data"]["home"], key.split(':').next().unwrap(), "{one}");
        assert_eq!(one["data"]["project"], "shop");
        assert_eq!(one["data"]["discussion"], false, "a part's row has no discussion: {one}");
        for name in ["customers", "secrets"] {
            assert!(!one.to_string().contains(name), "no row holds a part's name: {one}");
        }
        // The keeper begins as the first page makes the pages' table, and numbers its rows beside that page's:
        // whichever comes first, the page keeps a row of its own (card 905, B3).
        assert_ne!(kept[*key], first, "the page made keeps its own row");
    }
    // Listed nowhere, and passed over by title: the page called Board is found by it.
    let listed = rig.read("/api/pages").await;
    // The library's pages are its own wiki's, listed as they were.
    let ids: Vec<&str> = listed["pages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["id"].as_str().unwrap())
        .filter(|id| id.starts_with("@-topics-"))
        .collect();
    assert_eq!(ids, [first.as_str()], "{listed}");
    assert_eq!(rig.read("/api/pages/Board").await["page"]["id"], first.as_str());
    let (status, _) = rig.get("/api/pages/Table").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "a part's row is found by its id alone");
    let board = &kept["board"];
    assert_eq!(
        rig.read(&format!("/api/pages/{board}")).await["page"]["data"]["title"],
        "Board",
        "read by its id"
    );
    let searched = rig.read("/api/search?q=Environments").await.to_string();
    assert!(!names_id(&searched, &kept["environments"]), "searched for nowhere: {searched}");
    let space = rig.read("/api/workspaces").await["usual"].as_str().unwrap().to_string();
    let graph = rig.read(&format!("/api/workspaces/{space}/graph")).await.to_string();
    assert!(!names_id(&graph, board), "drawn in no graph: {graph}");
    // Told by no history, once what made them is written in it: the first page's own line.
    rig.event("collection.history", |event| event.data["record"] == first.as_str()).await;
    let history = rig.read("/api/history").await.to_string();
    assert!(kept.values().all(|id| !history.contains(&format!("\"{id}\""))), "{history}");
}

/// A factory with running blocks on where a package says runners, a project Shop with a board and a table of
/// customers, and its first page: Shop's parts, and the page.
async fn shop_with_parts(rig: &Rig) -> (BTreeMap<String, String>, String) {
    let packages = rig.read("/api/packages").await;
    let runners = packages["offered"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|package| !package["runners"].is_null())
        .map(|package| package["name"].as_str().unwrap().to_string());
    if let Some(name) = runners {
        rig.send("/api/packages", json!({ "name": name })).await;
    }
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["docs"] })).await;
    rig.board("shop").await;
    table(rig, "shop", "customers", "").await;
    let written = page(rig, "Notes").await;
    let kept = settled(rig, "shop", |kept| kept.len() == WORDS.len()).await;
    (kept, written)
}

async fn with_runners() -> Rig {
    let rig = Rig::with("api-parts", |config, _| {
        config.packages_dir = Some(PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../extensions")));
    })
    .await;
    Rig::owned(rig).await
}

#[tokio::test]
async fn no_door_but_the_keeper_writes_places_or_removes_a_parts_row() {
    let rig = with_runners().await;
    let (kept, written) = shop_with_parts(&rig).await;
    let (board, customers) = (kept["board"].clone(), kept["table:customers"].clone());
    let before = rows(&rig).await;

    // `home` is the keeper's alone, both ways, and nothing is added holding it.
    let set = |id: &str, fields: Value| {
        (Method::PATCH, format!("/api/records/{id}"), Some(json!({ "fields": fields })))
    };
    each_refused(
        &rig,
        vec![
            set(&written, json!({ "home": "table" })),
            (
                Method::POST,
                "/api/collections/@/topics/records".into(),
                Some(json!({ "fields": { "title": "Hid", "home": "table" } })),
            ),
        ],
        "home",
    )
    .await;
    // Every door that writes a page, or keeps something under its id.
    let page_at = |path: &str| format!("/api/pages/{board}{path}");
    let anchored = json!({ "body": "Which?", "anchor": { "quote": "Board" } });
    let steps = json!({ "client": "c1", "room": "r", "version": 0, "steps": [{ "stepType": "replace" }] });
    each_refused(
        &rig,
        vec![
            set(&board, json!({ "home": "" })),
            set(&board, json!({ "body": "Ours." })),
            set(&board, json!({ "title": "Shop's board" })),
            (Method::POST, page_at("/follow"), Some(json!({ "follows": true }))),
            (Method::POST, page_at("/visuals"), Some(json!({ "kind": "passage", "passage": "Board" }))),
            (Method::POST, page_at("/visuals/pick"), Some(json!({}))),
            (Method::POST, page_at("/live/steps"), Some(steps)),
            (Method::POST, format!("/api/records/{board}/comments"), Some(json!({ "body": "Why?" }))),
            (Method::POST, format!("/api/records/{board}/comments"), Some(anchored)),
            (Method::PUT, "/api/code/tests".into(), Some(json!({ "page": format!("topic:{board}"), "name": "t", "tests": "x" }))),
            (Method::POST, "/api/code/run".into(), Some(json!({ "page": format!("topic:{board}"), "block": 0, "code": "print(1)", "language": "python" }))),
        ],
        "written once the project's tree is drawn",
    )
    .await;
    let attached = rig
        .client
        .post(format!("{}/api/records/{board}/attachments?name=a.png", rig.url))
        .bearer_auth(&rig.token)
        .header("content-type", "image/png")
        .body(b"\x89PNG".to_vec())
        .send()
        .await
        .unwrap();
    let status = attached.status();
    let said = attached.text().await.unwrap();
    assert!(
        status.is_client_error() && said.contains("written once the project's tree is drawn"),
        "{status} {said}"
    );
    // Nothing goes under one, and none is moved or given to another owner.
    let move_of = |id: &str, body: Value| (Method::POST, format!("/api/pages/{id}/move"), Some(body));
    each_refused(
        &rig,
        vec![
            (Method::POST, "/api/pages".into(), Some(json!({ "title": "Under", "under": board }))),
            move_of(&written, json!({ "under": board })),
        ],
        "pages go under Board once the project's tree is drawn",
    )
    .await;
    each_refused(
        &rig,
        vec![
            move_of(&board, json!({ "under": null })),
            move_of(&board, json!({ "under": written })),
            move_of(&written, json!({ "under": null, "before": board })),
            (Method::POST, page_at("/place"), Some(json!({ "project": "shop" }))),
        ],
        "moves with its project's tree once it is drawn",
    )
    .await;
    // Removed by no door: the project's own goes with the project, a table's with the table.
    each_refused(
        &rig,
        vec![(Method::DELETE, format!("/api/records/{board}"), None)],
        "it goes only with the project",
    )
    .await;
    each_refused(&rig, vec![(Method::DELETE, format!("/api/records/{customers}"), None)], "remove the table")
        .await;
    // What is read of one still answers.
    let read = rig.read(&format!("/api/pages/{board}")).await;
    assert_eq!(read["page"]["data"]["title"], "Board");
    let (status, runs) = rig.get(&format!("/api/code/runs?page=topic:{board}")).await;
    assert!(status == StatusCode::OK || status == StatusCode::NOT_FOUND, "{status} {runs}");
    assert_eq!(rows(&rig).await, before, "no row changed");
    assert_eq!(parts(&rig, "shop").await, kept);
}

/// Applies a blueprint of Shop's that keeps a page under `number` of the pages' table: how it ended, and why.
async fn kept_under(rig: &Rig, number: i64) -> (String, String) {
    let text = format!(
        "blueprint: keeps\nsteps:\n  kept:\n    do: record.keep\n    with: {{ project: \"@\", collection: topics, number: {number}, fields: {{ title: Again }} }}\n"
    );
    let applied = rig.send("/api/apply", json!({ "source": text, "project": "shop", "wait": true })).await;
    let ended = applied["finished"]["status"].as_str().unwrap_or_default().to_string();
    (ended, applied["finished"]["error"].to_string())
}

#[tokio::test]
async fn the_keeper_keeps_the_rows_with_the_parts_and_a_rows_number_is_never_given_again() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["docs"] })).await;
    // A table beside a board that is not there yet sits beside nothing, and has a row, until the board is made.
    table(&rig, "shop", "sprints", ", beside: board").await;
    table(&rig, "shop", "customers", "").await;
    page(&rig, "Notes").await;
    let kept = settled(&rig, "shop", |kept| {
        kept.contains_key("table:sprints") && kept.contains_key("table:customers")
    })
    .await;
    let sprints = kept["table:sprints"].clone();
    rig.board("shop").await;
    let kept =
        settled(&rig, "shop", |kept| kept.contains_key("board") && !kept.contains_key("table:sprints")).await;
    assert!(!rows(&rig).await.iter().any(|one| one["id"] == sprints.as_str()), "its row went for good");

    // Made private, a table's row goes, for good; made public again, it has another.
    let customers = kept["table:customers"].clone();
    table(&rig, "shop", "customers", ", reads: private:shop").await;
    settled(&rig, "shop", |kept| !kept.contains_key("table:customers")).await;
    let trash = rig.read("/api/trash").await.to_string();
    assert!(!names_id(&trash, &customers), "never through the Trash: {trash}");
    table(&rig, "shop", "customers", "").await;
    let again = settled(&rig, "shop", |kept| kept.contains_key("table:customers")).await;
    assert_ne!(again["table:customers"], customers);

    // The highest number a row went with is given to nothing again: not to a page made, nor to one kept under it.
    let gone = number_of(&sprints).max(number_of(&customers));
    let made = page(&rig, "Later").await;
    assert!(number_of(&made) > gone, "{made} after {gone}");
    let (ended, why) = kept_under(&rig, gone).await;
    assert_ne!(ended, "ok", "{why}");
    assert!(why.contains("its number is not given again"), "{why}");
    let listed = rig.read("/api/pages").await.to_string();
    assert!(!listed.contains("Again"), "{listed}");

    // A table removed keeps its row while it is in the Trash, and is given it back; deleted for good, its row goes.
    let customers = again["table:customers"].clone();
    let (status, trashed) =
        rig.call(Method::DELETE, "/api/collections/shop/customers", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{trashed}");
    let trash = trashed["trash"].as_str().unwrap().to_string();
    rig.send(&format!("/api/trash/{trash}/restore"), json!({})).await;
    assert_eq!(parts(&rig, "shop").await["table:customers"], customers, "the same row, given back");
    let (_, trashed) =
        rig.call(Method::DELETE, "/api/collections/shop/customers", Some(&rig.token), None).await;
    let trash = trashed["trash"].as_str().unwrap().to_string();
    let (status, gone) =
        rig.call(Method::DELETE, &format!("/api/trash/{trash}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    settled(&rig, "shop", |kept| !kept.contains_key("table:customers")).await;
    assert!(!rows(&rig).await.iter().any(|one| one["id"] == customers.as_str()));
}

#[tokio::test]
async fn a_project_in_the_trash_keeps_its_rows_and_one_deleted_for_good_takes_them_and_made_anew_has_its_own()
{
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    page(&rig, "Notes").await;
    let kept = settled(&rig, "shop", |kept| kept.contains_key("root")).await;
    let trashed = rig.call(Method::DELETE, "/api/projects/shop", Some(&rig.token), None).await.1;
    let trash = trashed["trash"].as_str().unwrap().to_string();
    rig.send(&format!("/api/trash/{trash}/restore"), json!({})).await;
    assert_eq!(settled(&rig, "shop", |now| now == &kept).await, kept, "given back with the same rows");
    for id in kept.values() {
        row(&rows(&rig).await, id);
    }

    let trashed = rig.call(Method::DELETE, "/api/projects/shop", Some(&rig.token), None).await.1;
    let trash = trashed["trash"].as_str().unwrap().to_string();
    let (status, gone) =
        rig.call(Method::DELETE, &format!("/api/trash/{trash}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    let mut heard = rig.follow("record.removed");
    while rows(&rig).await.iter().any(|one| one["data"]["project"] == "shop") {
        tokio::time::timeout(PATIENCE, heard.next()).await.expect("its rows go").unwrap();
    }
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let anew = settled(&rig, "shop", |now| now.contains_key("root")).await;
    assert!(anew.values().all(|id| !kept.values().any(|old| old == id)), "rows of its own: {anew:?}");
}

#[tokio::test]
async fn a_column_called_home_before_is_called_something_else_with_its_cells_and_a_page_in_the_trash_keeps_its_own()
 {
    let mut rig = Rig::new().await;
    let kept = page(&rig, "Kitchen").await;
    let binned = page(&rig, "Pantry").await;
    let (status, gone) =
        rig.call(Method::DELETE, &format!("/api/records/{binned}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    // As a factory from before left it: a column of people's own called `home`, written in on a page and on one in
    // the Trash.
    let file = rig.kept_in("@");
    rig.stop().await;
    let db = rusqlite::Connection::open(&file).unwrap();
    let field = json!({ "name": "home", "kind": "text", "added": true });
    db.execute(
        "UPDATE collections SET fields = json_insert(fields, '$[#]', json(?1)) WHERE project = '@' AND name = 'topics'",
        [field.to_string()],
    )
    .unwrap();
    db.execute("UPDATE records SET data = json_set(data, '$.home', 'downstairs') WHERE id = ?1", [&kept])
        .unwrap();
    let changed = db
        .execute(
            "UPDATE trash SET kept = json_set(kept, '$.data.home', 'upstairs') WHERE thing = ?1",
            [&binned],
        )
        .unwrap();
    assert_eq!(changed, 1);
    drop(db);
    // Read the moment it answers, held before it takes up anything or starts what follows (card 1246): read as the
    // parts keeper's sweep beside it came to the column, or before, the column was as it was, now and then.
    let held = Arc::new(api::resuming::Held::default());
    let mut config = rig.config.clone();
    config.held = Some(held.clone());
    let starting = tokio::spawn(Node::start(config));
    rig.url = format!("http://{}", soon("the start to reach its taking up", held.reached()).await);

    let tables = rig.read("/api/collections?project=@").await;
    let fields = tables.to_string();
    let table = tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == "topics").unwrap();
    let renamed = table["fields"]
        .as_array()
        .unwrap_or_else(|| panic!("{fields}"))
        .iter()
        .find(|one| one["added"] == true && one["name"].as_str().is_some_and(|name| name.starts_with("home")))
        .unwrap_or_else(|| panic!("{fields}"))["name"]
        .as_str()
        .unwrap()
        .to_string();
    assert_ne!(renamed, "home", "{fields}");
    let listed = rig.read("/api/pages").await;
    let titles = listed.to_string();
    assert!(titles.contains("Kitchen"), "still a page: {titles}");
    let read = rig.read(&format!("/api/records/{kept}")).await;
    assert_eq!(read["data"][&renamed], "downstairs", "{read}");
    assert!(read["data"].get("home").is_none(), "{read}");
    held.go();
    let node = in_time("the node to take up what it was doing", starting).await.unwrap().unwrap();
    rig.url = node.url();
    rig.node = Some(node);

    let trash = rig.read("/api/trash").await;
    let entry =
        trash["trash"].as_array().unwrap().iter().find(|one| one["thing"] == binned.as_str()).unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string();
    rig.send(&format!("/api/trash/{entry}/restore"), json!({})).await;
    let read = rig.read(&format!("/api/records/{binned}")).await;
    assert_eq!(read["data"][&renamed], "upstairs", "given back under the column's new name: {read}");
    assert!(read["data"].get("home").is_none(), "{read}");
    assert!(rig.read("/api/pages").await.to_string().contains("Pantry"), "a page again");
}

#[tokio::test]
async fn a_key_that_may_arrange_pages_moves_them_within_their_owner_and_changes_nothing_they_say() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["docs"] })).await;
    rig.send("/api/projects", json!({ "name": "Till", "set_up": false })).await;
    let made = |title: &str, project: &str| json!({ "title": title, "body": "Said.", "project": project });
    let id = |made: Value| made["id"].as_str().unwrap().to_string();
    let top = id(rig.send("/api/pages", made("Top", "shop")).await);
    let moved = id(rig.send("/api/pages", made("Moved", "shop")).await);
    let other = id(rig.send("/api/pages", made("Elsewhere", "till")).await);
    let arranger = key(&rig, &["records:read", "records:arrange"]).await;
    let move_at = format!("/api/pages/{moved}/move");

    let (status, said) = asked(&rig, &arranger, Method::POST, &move_at, Some(json!({ "under": top }))).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let read = rig.read(&format!("/api/records/{moved}")).await;
    assert_eq!(read["data"]["parent"], top.as_str());

    // Nothing it says, nothing made, and nothing given to another owner.
    let refused = [
        (Method::PATCH, format!("/api/records/{moved}"), json!({ "fields": { "body": "Mine." } })),
        (Method::PATCH, format!("/api/records/{moved}"), json!({ "fields": { "title": "Renamed" } })),
        (Method::POST, format!("/api/pages/{moved}/place"), json!({ "project": "till" })),
        (Method::POST, "/api/pages".to_string(), json!({ "title": "New", "under": top })),
        (Method::POST, move_at.clone(), json!({ "under": other })),
    ];
    for (method, path, body) in refused {
        let (status, said) = asked(&rig, &arranger, method.clone(), &path, Some(body)).await;
        assert!(status.is_client_error(), "{method} {path} is refused for the arranger: {status} {said}");
    }
    // A library's document moves its file: only whoever may write it moves it.
    let library = rig.read("/api/pages").await;
    let document = library["pages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["data"]["kind"] == "document")
        .map(|one| one["id"].as_str().unwrap().to_string());
    if let Some(document) = document {
        let path = format!("/api/pages/{document}/move");
        let (status, said) =
            asked(&rig, &arranger, Method::POST, &path, Some(json!({ "under": null }))).await;
        assert!(status.is_client_error(), "{said}");
    }
    let read = rig.read(&format!("/api/records/{moved}")).await;
    assert_eq!((&read["data"]["title"], &read["data"]["body"]), (&json!("Moved"), &json!("Said.")));

    // Without reading records it finds nothing; with writing them alone it moves one still.
    let blind = key(&rig, &["records:arrange"]).await;
    let (status, said) = asked(&rig, &blind, Method::POST, &move_at, Some(json!({ "under": null }))).await;
    assert!(status.is_client_error(), "{said}");
    let writer = key(&rig, &["records:read", "records:write"]).await;
    let (status, said) = asked(&rig, &writer, Method::POST, &move_at, Some(json!({ "under": null }))).await;
    assert_eq!(status, StatusCode::OK, "{said}");
}

/// The keeper read a project's tables and its Trash apart, and a table given back between the two reads was in
/// neither: its row was taken away and made again with another number (the gate, 2026-12-05). Put in the Trash and
/// given back over and over, as fast as they are asked, a table keeps the one row throughout.
#[tokio::test]
async fn a_table_put_in_the_trash_and_given_back_over_and_over_keeps_its_one_row() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["docs"] })).await;
    table(&rig, "shop", "customers", "").await;
    page(&rig, "Notes").await;
    let customers =
        settled(&rig, "shop", |kept| kept.contains_key("table:customers")).await["table:customers"].clone();
    let mark = rig.mark();
    for _ in 0..20 {
        let (status, trashed) =
            rig.call(Method::DELETE, "/api/collections/shop/customers", Some(&rig.token), None).await;
        assert_eq!(status, StatusCode::OK, "{trashed}");
        let trash = trashed["trash"].as_str().unwrap().to_string();
        rig.send(&format!("/api/trash/{trash}/restore"), json!({})).await;
        assert_eq!(
            parts(&rig, "shop").await.get("table:customers"),
            Some(&customers),
            "the same row, given back"
        );
    }
    // The keeper has come to all that was said, once a project made after it has rows of its own.
    rig.send("/api/projects", json!({ "name": "Yard", "set_up": ["docs"] })).await;
    settled(&rig, "yard", |kept| !kept.is_empty()).await;
    let removed = rig
        .said(journal::EventQuery {
            after: mark,
            topics: "record.removed".into(),
            limit: 1000,
            ..Default::default()
        })
        .await;
    let taken: Vec<&Value> =
        removed.iter().map(|event| &event.data).filter(|data| data["id"] == customers.as_str()).collect();
    assert!(
        taken.is_empty(),
        "the row of a table only ever in the Trash or out of it was taken away: {taken:?}"
    );
    assert_eq!(parts(&rig, "shop").await.get("table:customers"), Some(&customers));
}
