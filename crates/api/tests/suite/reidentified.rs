//! A project given another id (card 1326: `PATCH /api/projects/{id}` with
//! an `id`, carried as the daemon starts by `folders::renamed`): its
//! board, its cards, its tables, its pipelines, its channel and the keys
//! that name it are found under the new id through every door, and the
//! old id answers for it as an alias for as many days as the factory
//! keeps one, after which it is refused, saying the new one. A daemon
//! stopped anywhere in the middle carries the rest as it starts. Refused
//! where the id cannot be, and while anything works in the project.

use std::sync::Arc;
use std::time::Duration;

use kernel::ManualClock;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::outside::{key, told};

/// A pipeline that fills `builds` from what a script says on `shop.build`: a topic named after the project.
const BUILDS: &str = "name = \"builds\"\nfills = \"builds\"\n\n[source]\nkind = \"event\"\ntopic = \"shop.build\"\n\n\
                      [sync]\nwhen = \"each\"\n\n[[fields]]\nfrom = \"ok\"\nto = \"ok\"\nkind = \"number\"\n";

const DAY: u64 = 86_400_000;

/// A shop whose clock the test moves, with a board and a card, its channel,
/// a pipeline whose table has a row, and a key that may say its topic: the
/// rig, the clock and the key.
async fn shop(label: &str) -> (Rig, ManualClock, String) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::owned(Rig::with(label, |config, _| config.clock = Some(Arc::new(moved))).await).await;
    rig.send("/api/projects", json!({ "name": "Shop" })).await;
    rig.board("shop").await;
    rig.send("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
    let card = rig.send("/api/board/shop/items", json!({ "title": "Hello" })).await;
    assert_eq!(card["id"], "shop-1", "{card}");
    let token = key(&rig, &["emit:shop.build"]).await;
    let (status, set) =
        rig.call(Method::PUT, "/api/fills/shop", Some(&rig.token), Some(json!({ "contract": BUILDS }))).await;
    assert_eq!(status, StatusCode::OK, "{set}");
    told(&rig, &token, "shop.build", json!({ "ok": 1 }), 1).await;
    (rig, clock, token)
}

/// Asks for `shop` to be `argofab`, which is carried at the next start.
async fn change(rig: &Rig) -> Value {
    let (status, asked) = rig
        .call(Method::PATCH, "/api/projects/shop", Some(&rig.token), Some(json!({ "id": "argofab" })))
        .await;
    assert_eq!(status, StatusCode::OK, "{asked}");
    asked
}

fn ids(listed: &Value) -> Vec<String> {
    listed["projects"].as_array().unwrap().iter().map(|one| one["id"].as_str().unwrap().to_string()).collect()
}

fn rows(read: &Value) -> usize {
    read["records"].as_array().map_or(0, Vec::len)
}

/// What the project's channel says, as one text.
async fn said(rig: &Rig) -> String {
    let read = rig.read("/api/channels/argofab/messages").await;
    let lines = read["messages"].as_array().cloned().unwrap_or_default();
    lines.iter().map(|line| line["body"].as_str().unwrap_or_default()).collect::<Vec<_>>().join("\n")
}

/// Everything a project given another id is found by, under the new id and the old.
async fn found_both_ways(rig: &Rig) {
    assert!(ids(&rig.read("/api/projects").await).contains(&"argofab".to_string()));
    assert!(!ids(&rig.read("/api/projects").await).contains(&"shop".to_string()));
    assert_eq!(rig.read("/api/projects/argofab").await["id"], "argofab");
    assert_eq!(rig.read("/api/projects/shop").await["id"], "argofab", "the old id answers for it");
    for at in ["argofab", "shop"] {
        let board = rig.read(&format!("/api/board/{at}")).await;
        assert!(board.to_string().contains("\"shop-1\""), "{at}: {board}");
        assert_eq!(rows(&rig.read(&format!("/api/collections/{at}/builds/records")).await), 1, "{at}");
    }
    let card = rig.read("/api/board/items/shop-1").await;
    assert_eq!(
        card["project"], "argofab",
        "a card keeps its id, and is the project's under its new one: {card}"
    );
    let fills = rig.read("/api/fills/argofab/builds").await.to_string();
    assert!(fills.contains("argofab.build") && !fills.contains("shop.build"), "{fills}");
    let keys = rig.read("/api/credentials").await;
    let scopes: Vec<Value> =
        keys["credentials"].as_array().unwrap().iter().map(|key| key["scopes"].clone()).collect();
    assert!(
        scopes.contains(&json!(["emit:argofab.build"])),
        "the key is the same, naming the new id: {scopes:?}"
    );
    let told_of = said(rig).await;
    assert_eq!(told_of.matches("This project's id is now `argofab` (it was `shop`)").count(), 1, "{told_of}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_project_given_another_id_is_found_by_it_through_every_door_and_its_old_id_answers_for_it_a_while()
{
    let (mut rig, clock, token) = shop("reid-doors").await;
    let asked = change(&rig).await;
    assert_eq!(asked["id_change"]["restarts"], false, "nothing keeps a test's node running: {asked}");
    assert!(asked["id_change"]["said"].as_str().unwrap().contains("next starts"), "{asked}");
    assert_eq!(rig.read("/api/projects/shop").await["id"], "shop", "carried as the daemon next starts");

    rig.restart().await;
    let changed = rig.event("project.id.changed", |event| event.data["was"] == "shop").await;
    assert_eq!(changed.data["project"], "argofab");
    assert_eq!(changed.data["carried"]["channel"], true, "{}", changed.data);
    found_both_ways(&rig).await;

    // A card added under the old id is the project's, numbered on under the new.
    let added = rig.send("/api/board/shop/items", json!({ "title": "Second" })).await;
    assert_eq!(added["id"], "argofab-2", "{added}");
    // The script says the topic it always said, and its key and the pipeline hear it under the new id.
    crate::soon(
        "the pipeline to hear what the script says",
        told(&rig, &token, "shop.build", json!({ "ok": 2 }), 1),
    )
    .await;
    assert_eq!(rows(&rig.read("/api/collections/argofab/builds/records").await), 2);
    let listed = rig.read("/api/project-aliases").await;
    assert_eq!(listed["days"], 30);
    assert_eq!(listed["aliases"][0]["alias"], "shop");
    assert_eq!(listed["aliases"][0]["answers"], true, "{listed}");

    // Past the days an alias answers, the old id is refused, saying the new; its cards are still found by theirs.
    // Said by the owner to answer for a day, and two days on (a month would outlast the session itself).
    rig.call(Method::PUT, "/api/project-aliases", Some(&rig.token), Some(json!({ "days": 1 }))).await;
    clock.advance(Duration::from_millis(2 * DAY));
    let (status, refused) = rig.get("/api/projects/shop").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
    assert!(refused.to_string().contains("it is `argofab` now"), "{refused}");
    assert_eq!(rig.read("/api/board/items/shop-1").await["project"], "argofab");
    // And no other project is ever given it: its cards' ids begin with it.
    let (status, taken) = rig.post("/api/projects", json!({ "name": "Shop" })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{taken}");
    assert!(taken.to_string().contains("was the id of `argofab`"), "{taken}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn how_long_an_old_id_answers_is_the_factory_owners_to_say_and_holds_at_once() {
    let (mut rig, clock, _) = shop("reid-days").await;
    change(&rig).await;
    rig.restart().await;
    rig.event("project.id.changed", |_| true).await;
    let (status, kept) =
        rig.call(Method::PUT, "/api/project-aliases", Some(&rig.token), Some(json!({ "days": 2 }))).await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    clock.advance(Duration::from_millis(DAY));
    assert!(rig.read("/api/board/shop").await.to_string().contains("shop-1"), "a day in, it answers");
    clock.advance(Duration::from_millis(2 * DAY));
    assert_eq!(rig.get("/api/board/shop").await.0, StatusCode::NOT_FOUND, "two days have gone");
    let (status, refused) =
        rig.call(Method::PUT, "/api/project-aliases", Some(&rig.token), Some(json!({ "days": 4000 }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    // Said again at more, it answers again: worked out from when the id was changed, each time it is asked.
    rig.call(Method::PUT, "/api/project-aliases", Some(&rig.token), Some(json!({ "days": 30 }))).await;
    assert_eq!(rig.read("/api/projects/shop").await["id"], "argofab");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_change_of_id_stopped_anywhere_is_carried_as_the_daemon_starts_and_every_door_finds_the_new_id() {
    use api::renamed::Stop;
    // Noted and never carried; stopped after the project's journal; after every file but the factory's; and
    // carried whole with the old id not yet made an alias.
    for (stop, carried) in
        [(None, false), (Some(Stop::Journal), false), (Some(Stop::Files), false), (None, true)]
    {
        let (mut rig, _clock, _) = shop("reid-stopped").await;
        change(&rig).await;
        rig.stop().await;
        let data = rig.config.data_dir.clone();
        match (stop, carried) {
            (Some(stop), _) => {
                let cut = api::renamed::carry(&data, Some(stop))
                    .map(|_| String::new())
                    .unwrap_or_else(|why| why.message);
                assert!(cut.contains("stopped at"), "{stop:?}: {cut}");
            }
            (None, true) => assert_eq!(api::renamed::carry(&data, None).unwrap().len(), 1),
            (None, false) => {}
        }
        rig.start().await;
        rig.event("project.id.changed", |event| event.data["was"] == "shop").await;
        found_both_ways(&rig).await;
        // Started again, nothing is carried twice nor said twice.
        rig.restart().await;
        found_both_ways(&rig).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_change_of_id_is_refused_where_the_id_cannot_be_and_while_anything_works_in_the_project() {
    let (rig, _clock, _) = shop("reid-refused").await;
    rig.send("/api/projects", json!({ "name": "Depot", "bare": true })).await;
    let rig = &rig;
    let ask = |id: &str| {
        let body = json!({ "id": id });
        async move { rig.call(Method::PATCH, "/api/projects/shop", Some(&rig.token), Some(body)).await }
    };
    for (id, says) in [
        ("Argo Fab", "lowercase letters and digits"),
        ("depot", "there is already a project `depot`"),
        ("shop", "is its id already"),
        ("api", "where this factory's own pages"),
    ] {
        let (status, refused) = ask(id).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{id}: {refused}");
        assert!(refused.to_string().contains(says), "{id}: {refused}");
    }
    let held = rig.node().app.studio.projects.using("shop", "a test's own work").await;
    let (status, refused) = ask("argofab").await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(refused.to_string().contains("a test's own work"), "{refused}");
    drop(held);
    assert_eq!(ask("argofab").await.0, StatusCode::OK);
    let (status, again) = ask("argo").await;
    assert_eq!(status, StatusCode::CONFLICT, "one change of it waits for the next start: {again}");
    assert_eq!(rig.read("/api/projects/shop").await["id"], "shop", "nothing refused changed anything");
}
