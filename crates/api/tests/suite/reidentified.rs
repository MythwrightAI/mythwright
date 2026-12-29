//! A project given another id (card 1326: `PATCH /api/projects/{id}` with
//! an `id`, carried as the daemon starts by `folders::renamed`): its
//! board, its cards, its tables, its pipelines, its channel and the keys
//! that name it are found under the new id through every door, and the
//! old id answers for it as an alias for as many days as the factory
//! keeps one, after which it is refused, saying the new one. Its fleet
//! takes a new team and works its cards under it, and it runs the
//! blueprints of its own that it ran (card 1864). A daemon
//! stopped anywhere in the middle carries the rest as it starts. Refused
//! where the id cannot be, and while anything works in the project.

use std::sync::Arc;
use std::time::Duration;

use kernel::ManualClock;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::person;
use crate::outside::{key, told};
use crate::ownhidden::{SHIPS, text};
use crate::replaced::{finds, load_for, remove_for};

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
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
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
    let (status, taken) = rig.post("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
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

/// The names `project` runs blueprints of its own under, as the factory's keeper of them has it.
fn owns(rig: &Rig, project: &str) -> Vec<String> {
    let listed = rig.node.as_ref().unwrap().app.behaviours.list_own(project);
    listed.iter().map(|one| one["name"].as_str().unwrap().to_string()).collect()
}

/// The versions of the name that ships that whoever holds `token` is shown, but for those that ship.
async fn shown_to(rig: &Rig, token: &str) -> Vec<String> {
    let path = format!("/api/blueprints/{}", SHIPS.replace('/', "%2F"));
    let (status, shown) = rig.call(Method::GET, &path, Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{shown}");
    let versions = shown["versions"].as_array().unwrap().iter().filter(|one| one["shipped"] != true);
    versions.map(|one| one["version"].as_str().unwrap().to_string()).collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_project_given_another_id_even_stopped_anywhere_runs_the_blueprints_of_its_own_and_its_old_id_has_none()
 {
    use api::renamed::Stop;
    for stop in [None, Some(Stop::Journal), Some(Stop::Files)] {
        let (mut rig, _clock, _) = shop("reid-own").await;
        // One whose id begins with the shop's, and one whose version the shop ran before its own.
        for name in ["Shop2", "Yard"] {
            rig.send("/api/projects", json!({ "name": name, "set_up": false })).await;
        }
        for (project, name, version) in [
            ("yard", SHIPS, "yards-1"),
            ("shop", SHIPS, "yards-1"),
            ("shop", SHIPS, "own-2"),
            ("shop", "recipe", "soup-1"),
            ("shop2", SHIPS, "theirs-1"),
            ("shop2", "recipe", "stew-1"),
        ] {
            load_for(&rig, project, &text(name, version, "own")).await;
        }
        // Grace opens the shop and nothing else: what it runs and what it ran are there for her.
        let grace = person(&rig, "Grace").await;
        let home = rig.read("/api/workspaces").await["usual"].as_str().unwrap().to_string();
        for (path, body) in [
            (format!("/api/workspaces/{home}/members/{}", grace.actor), Some(json!({ "reach": "named" }))),
            (format!("/api/projects/shop/members/{}", grace.actor), None),
        ] {
            let (status, said) = rig.call(Method::PUT, &path, Some(&rig.token), body).await;
            assert_eq!(status, StatusCode::OK, "{path}: {said}");
        }
        assert_eq!(shown_to(&rig, &grace.token).await, ["yards-1", "own-2"]);

        change(&rig).await;
        rig.stop().await;
        if let Some(stop) = stop {
            assert!(api::renamed::carry(&rig.config.data_dir, Some(stop)).is_err(), "stopped at {stop:?}");
        }
        rig.start().await;
        rig.event("project.id.changed", |event| event.data["was"] == "shop").await;
        for (project, round, recipe) in
            [("argofab", "own-2", "soup-1"), ("shop2", "theirs-1", "stew-1"), ("yard", "yards-1", "")]
        {
            assert_eq!(finds(&rig, project, SHIPS).await, (round.into(), "project".into()), "{project}");
            if !recipe.is_empty() {
                assert_eq!(finds(&rig, project, "recipe").await, (recipe.into(), "project".into()));
            }
        }
        assert_eq!(owns(&rig, "argofab"), ["recipe", SHIPS]);
        assert!(owns(&rig, "shop").is_empty(), "the old id has none: {:?}", owns(&rig, "shop"));
        assert_eq!(shown_to(&rig, &grace.token).await, ["yards-1", "own-2"], "hers to see still");

        // Taken away it is gone for good, and no row under the id it had brings it back.
        remove_for(&rig, "argofab", SHIPS).await;
        rig.restart().await;
        assert_eq!(finds(&rig, "argofab", SHIPS).await.1, "program");
        assert_eq!(owns(&rig, "argofab"), ["recipe"]);
        assert_eq!(finds(&rig, "shop2", SHIPS).await, ("theirs-1".into(), "project".into()));
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_version_made_current_by_hand_stays_so_with_its_file_in_the_folder_as_the_projects_id_changes() {
    let (mut rig, _clock, _) = shop("reid-filed").await;
    rig.send("/api/projects", json!({ "name": "Depot", "set_up": false })).await;
    let (status, said) = rig
        .call(
            Method::PUT,
            "/api/projects/shop/settings/following",
            Some(&rig.token),
            Some(json!({ "on": true })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let dir = rig.read("/api/projects/shop").await["path"].as_str().unwrap().to_string();
    let folder = std::path::Path::new(&dir).join(brand::ID).join("blueprints");
    std::fs::create_dir_all(&folder).unwrap();
    // The recipe is loaded by hand, and then saved as another version, which takes its place; and the first is made
    // current again by hand, with the file as it was.
    load_for(&rig, "shop", &text("recipe", "soup-1", "by hand")).await;
    std::fs::write(folder.join("recipe.js"), text("recipe", "stew-1", "saved")).unwrap();
    rig.event("blueprint.current", |event| event.data["version"] == "stew-1").await;
    let body = json!({ "version": "soup-1", "project": "shop" });
    let (status, said) =
        rig.call(Method::PUT, "/api/blueprints/recipe/current", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{said}");

    change(&rig).await;
    rig.stop().await;
    std::fs::write(folder.join("sauce.js"), text("sauce", "1", "saved while it was away")).unwrap();
    rig.start().await;
    rig.event("project.id.changed", |event| event.data["was"] == "shop").await;
    // One look over the folder at a time: once a file saved after the first look is loaded, that look is over.
    rig.event("blueprint.current", |event| event.data["name"] == "sauce").await;
    std::fs::write(folder.join("salad.js"), text("salad", "1", "saved since")).unwrap();
    rig.event("blueprint.current", |event| event.data["name"] == "salad").await;
    assert_eq!(finds(&rig, "argofab", "recipe").await, ("soup-1".into(), "project".into()));

    // No project is given the id it had, made or given another: nothing of its folder is anybody else's to find.
    let (status, taken) = rig.post("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{taken}");
    let asked = Some(json!({ "id": "shop" }));
    let (status, refused) = rig.call(Method::PATCH, "/api/projects/depot", Some(&rig.token), asked).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    for answer in [taken, refused] {
        assert!(answer.to_string().contains("was the id of `argofab`"), "{answer}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_change_of_id_is_refused_where_the_id_cannot_be_and_while_anything_works_in_the_project() {
    let (rig, _clock, _) = shop("reid-refused").await;
    rig.send("/api/projects", json!({ "name": "Depot", "bare": true, "set_up": false })).await;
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

/// Each agent that takes work, by name.
async fn working(rig: &Rig) -> Vec<String> {
    let all = rig.read("/api/agents").await;
    let mut names: Vec<String> = all["agents"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|agent| agent["active"] == true)
        .map(|agent| agent["name"].as_str().unwrap().to_string())
        .collect();
    names.sort();
    names
}

/// Waits until the agents that take work are `wanted`, after each arrangement or agent's change: `what` names it.
async fn staffed_with(rig: &Rig, what: &str, wanted: &[&str]) {
    let mut changes = rig.follow_after(rig.mark(), "fleet.arranged,agent.slot.*,instance.*");
    crate::soon(what, async {
        while working(rig).await != wanted {
            changes.next().await.expect("the node to say what changed");
        }
    })
    .await;
}

/// A shop with its fleet (a worker and a reviewer) given the id `argofab`, carried as a start carries it, as far
/// as `stop` says before the start that carries the rest.
async fn fleet_renamed(rig: &mut Rig, stop: Option<api::renamed::Stop>) {
    crate::fleets::shop(rig, json!({})).await;
    assert_eq!(working(rig).await, ["shop-reviewer-1", "shop-worker-1"]);
    change(rig).await;
    rig.stop().await;
    if let Some(stop) = stop {
        let data = rig.config.data_dir.clone();
        assert!(api::renamed::carry(&data, Some(stop)).is_err(), "{stop:?}");
    }
    rig.start().await;
    rig.event("project.id.changed", |event| event.data["was"] == "shop").await;
}

/// The team's settings file of `argofab` with its worker's row called `builder`, applied as `mw settings apply
/// argofab team` applies it, and waited for: the fleet brings the builder up and lets the worker go.
async fn builder_for_worker(rig: &Rig) {
    let exported = rig.send("/api/projects/argofab/settings/team/export", json!({})).await;
    let text = exported["text"].as_str().unwrap().to_string();
    assert!(text.contains("title = \"worker\""), "{text}");
    let before = rig.mark();
    let body = json!({ "text": text.replacen("title = \"worker\"", "title = \"builder\"", 1) });
    let (status, applied) = rig
        .call(Method::POST, "/api/projects/argofab/settings/team/apply", Some(&rig.token), Some(body))
        .await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    let arranged = rig
        .event("fleet.arranged", move |event| event.seq > before && event.data["project"] == "argofab")
        .await;
    assert_eq!(arranged.data["agents"], 2, "{}", arranged.data);
    staffed_with(
        rig,
        "the builder to be up and the worker gone",
        &["argofab-builder-1", "argofab-reviewer-1"],
    )
    .await;
}

/// A card moved to ready on the renamed project is worked by its builder and reviewed by its reviewer.
async fn a_card_goes_round(rig: &Rig) {
    let card = rig.send("/api/board/argofab/items", json!({ "title": "Add a cart" })).await;
    let id = card["id"].as_str().unwrap().to_string();
    crate::lanes::move_card(rig, &id, "ready", None).await;
    crate::lanes::moved(rig, &id, "done", 0).await;
    let turns = rig.read("/api/agents/argofab-builder-1/turns").await;
    assert_eq!(turns["turns"].as_array().map_or(0, Vec::len), 1, "{turns}");
}

/// Card 1356: the fleet of a project given another id heard nothing said in the project's own journal, which is
/// called for the id the project had when it was made, so a team applied after brought nobody up and the agents
/// from before stayed. Carried whole, and stopped after its journal or after every file but the factory's.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_project_given_another_id_even_stopped_anywhere_has_its_fleet_take_a_new_team_and_work_its_cards() {
    use api::renamed::Stop;
    for stop in [None, Some(Stop::Journal), Some(Stop::Files)] {
        let (mut rig, _at) = crate::fleets::rig().await;
        fleet_renamed(&mut rig, stop).await;
        builder_for_worker(&rig).await;
        a_card_goes_round(&rig).await;
    }
}

/// Card 1441: the channel a project's fleet reports in, named after the project, takes its new id with it, and the
/// fleet goes on reporting there under it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_project_given_another_id_has_its_fleets_channel_called_by_it_and_the_fleet_reports_there() {
    let (mut rig, _at) = crate::fleets::rig().await;
    fleet_renamed(&mut rig, None).await;
    let listed = rig.read("/api/channels").await;
    let names: Vec<&str> =
        listed["channels"].as_array().unwrap().iter().filter_map(|one| one["name"].as_str()).collect();
    assert!(names.contains(&"argofab"), "{names:?}");
    assert!(!names.contains(&"shop"), "{names:?}");
    let changed = rig.event("project.id.changed", |event| event.data["was"] == "shop").await;
    assert_eq!(changed.data["carried"]["channel"], true, "{}", changed.data);
}

/// Card 1441: a channel called by the old id that is not the project's keeps its name, and the change of id is said
/// there with why and how to call it by the new; nothing is said in a channel of another's called by the new id.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_channel_called_by_the_old_id_that_is_not_the_projects_keeps_its_name_and_hears_why() {
    for (taken, why) in [(false, "nobody's"), (true, "taken")] {
        let mut rig = Rig::new().await;
        rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
        // Made for no project, so a workspace's.
        rig.send("/api/channels", json!({ "name": "shop" })).await;
        if taken {
            rig.send("/api/projects", json!({ "name": "Yard", "set_up": false })).await;
            rig.send("/api/channels", json!({ "name": "argofab", "project": "yard" })).await;
        }
        change(&rig).await;
        rig.stop().await;
        rig.start().await;
        let changed = rig.event("project.id.changed", |event| event.data["was"] == "shop").await;
        assert_eq!(changed.data["carried"]["channel"], false, "{}", changed.data);
        assert_eq!(changed.data["carried"]["channel_kept"], why, "{}", changed.data);
        let read = rig.read("/api/channels/shop/messages").await;
        let said: Vec<&str> =
            read["messages"].as_array().unwrap().iter().filter_map(|one| one["body"].as_str()).collect();
        let told =
            said.iter().find(|one| one.contains("is now `argofab`")).unwrap_or_else(|| panic!("{said:?}"));
        assert!(told.contains("The channel #shop keeps its name"), "{told}");
        assert!(told.contains("channel rename shop argofab"), "{told}");
        if taken {
            let theirs = rig.read("/api/channels/argofab/messages").await;
            let theirs = theirs["messages"].as_array().unwrap();
            assert!(
                theirs.iter().all(|one| !one["body"].as_str().unwrap_or_default().contains("is now")),
                "{theirs:?}"
            );
        }
    }
}
