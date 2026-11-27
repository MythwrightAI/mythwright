//! How long each card took, and a project's own tables, each declared by
//! a behaviour that ships as a script, stopped anywhere in what they do
//! and started again.
//!
//! The table of how long cards took is applied over a card done before
//! it, a card is moved to the last column and another added there: the
//! rows are those of a play never stopped, each card's once. A table of
//! the project's own, its library and its mockups are declared: wherever
//! the daemon goes, each is declared as it is with nothing in the way.

use kernel::Event;
use serde_json::{Value, json};

use crate::found::Grain;
use crate::observed::node_with_stand_ins;
use crate::simulation::{Came, Play, Scenario, simulate};

/// Applies `asked`, as somebody does who is not sure it took: where it
/// was not answered, as the daemon went, it is done again once it is back.
async fn applied(play: &mut Play, asked: Value) {
    let (status, _) =
        play.rig.call(reqwest::Method::POST, "/api/apply", Some(&play.rig.token), Some(asked)).await;
    if status != reqwest::StatusCode::OK {
        std::future::pending::<()>().await;
    }
}

/// How many runs of `of` that began for what it heard (`on.…`), or as it
/// was applied (`main`), are over.
fn over(play: &Play, of: &str, flow: &str) -> usize {
    play.times(|place| place.topic == "run.finished" && place.within(of) && place.flow.starts_with(flow))
}

/// The rows of how long Shop's cards took, by card, but for the minutes.
async fn rows(play: &Play) -> Value {
    let read = play.rig.read("/api/collections/shop/timed/records").await;
    let whole = |value: &Value| match value.as_f64() {
        Some(number) if value.is_number() && number.fract() == 0.0 => json!(number as i64),
        _ => value.clone(),
    };
    let mut rows: Vec<Value> = read["records"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|row| {
            // How long, in minutes, is the world's clock's, which a play
            // stopped and started again has more of: what each row is of,
            // how often its card came and went back and who worked it.
            let data = row["data"].as_object().cloned().unwrap_or_default();
            let timeless =
                data.iter().filter(|(name, _)| !name.starts_with("in_") && name.as_str() != "total");
            Value::Object(timeless.map(|(name, value)| (name.clone(), whole(value))).collect())
        })
        .collect();
    rows.sort_by_key(|row| row["card"].as_str().unwrap_or_default().to_string());
    json!(rows)
}

#[derive(Clone)]
struct Timed;

impl Scenario for Timed {
    const ACTS: usize = 3;

    async fn stage(&self) -> Play {
        let (rig, at) = node_with_stand_ins("api-timedplayed").await;
        rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["board"] })).await;
        // Before the play begins, so that none of it is a place to be stopped at.
        let mut ids = Vec::new();
        for title in ["Sell the first loaf", "Bake the bread"] {
            let added = rig.send("/api/board/shop/items", json!({ "title": title })).await;
            let id = added["id"].as_str().unwrap().to_string();
            crate::lanes::move_card(&rig, &id, "doing", None).await;
            ids.push(id);
        }
        crate::lanes::move_card(&rig, &ids[0], "done", None).await;
        crate::simulation::rested(&rig).await;
        let mut play = Play::on(rig, &at).await;
        play.notes.insert("second", ids[1].clone());
        play
    }

    async fn act(&self, nth: usize, play: &mut Play) {
        // A person looks first: what they did before the daemon went is done.
        let second = play.note("second").to_string();
        let board = play.rig.read("/api/board/shop").await;
        let cards = board["items"].as_array().cloned().unwrap_or_default();
        match nth {
            0 => {
                let asked = json!({ "blueprint": "std/timed", "project": "shop", "params": { "project": "shop" }, "wait": true });
                applied(play, asked).await;
                play.notes.insert("applied", "yes".into());
            }
            1 => {
                let there = cards.iter().find(|card| card["id"] == second.as_str());
                if there.is_some_and(|card| card["status"] != "done") {
                    crate::lanes::move_card(&play.rig, &second, "done", None).await;
                }
            }
            _ => {
                if !cards.iter().any(|card| card["title"] == "Found in the oven") {
                    let added = json!({ "title": "Found in the oven", "status": "done" });
                    play.rig.send("/api/board/shop/items", added).await;
                }
            }
        }
    }

    fn heard(&self, nth: usize, play: &Play, _: &Event) -> bool {
        match nth {
            0 => play.notes.contains_key("applied") && over(play, "std/timed", "main") > 0,
            // Each heard run that kept a row is over: the move, then the adding.
            _ => {
                over(play, "std/timed", "on.heard-1") >= 1
                    && (nth == 1 || over(play, "std/timed", "on.heard-2") >= 1)
            }
        }
    }

    async fn came_to(&self, play: &Play) -> Came {
        Came::default().with("how long each card took", rows(play).await)
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn how_long_each_card_took_is_kept_once_a_card_wherever_the_daemon_is_stopped() {
    let grain =
        Grain::asked_or(Grain::Where(|place| place.within("std/timed") || place.within("std/timed-cards")));
    let found = simulate("card times applied over a card done, and two cards done after", Timed, grain).await;
    found.holds();
    let by_hand = ["SIMULATE", "SIMULATE_AT"].iter().any(|said| std::env::var(said).is_ok());
    assert!(by_hand || found.tried.len() >= 10, "{} places of card times were played", found.tried.len());
}

#[derive(Clone)]
struct Declared;

/// What is applied, in turn: a table of the project's own, its library, its mockups.
const DECLARED: [(&str, &str); 3] =
    [("std/table", "table-reading"), ("std/docs", "std/docs"), ("std/mockups", "std/mockups")];

impl Scenario for Declared {
    const ACTS: usize = 3;

    async fn stage(&self) -> Play {
        let (rig, at) = node_with_stand_ins("api-declaredplayed").await;
        rig.send("/api/projects", json!({ "name": "Shop", "set_up": [] })).await;
        Play::on(rig, &at).await
    }

    async fn act(&self, nth: usize, play: &mut Play) {
        let (blueprint, key) = DECLARED[nth];
        let params = match blueprint {
            "std/table" => json!({ "name": "reading", "layout": "list" }),
            _ => json!({}),
        };
        let asked =
            json!({ "blueprint": blueprint, "key": key, "project": "shop", "params": params, "wait": true });
        applied(play, asked).await;
        play.notes.insert(key, "applied".into());
    }

    fn heard(&self, nth: usize, play: &Play, _: &Event) -> bool {
        let (blueprint, key) = DECLARED[nth];
        play.notes.contains_key(key) && over(play, blueprint, "main") > 0
    }

    async fn came_to(&self, play: &Play) -> Came {
        let tables = play.rig.read("/api/collections?project=shop").await;
        let declared: Vec<Value> = tables["collections"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|one| json!([one["name"], one["fields"], one["views"], one["history"], one["at"]]))
            .collect();
        let instances = play.rig.read("/api/instances?project=shop&limit=100").await;
        let mut keys: Vec<Value> =
            instances["instances"].as_array().into_iter().flatten().map(|one| one["key"].clone()).collect();
        keys.sort_by_key(|key| key.to_string());
        Came::default()
            .with("what the project's tables are", json!(declared))
            .with("what was applied", json!(keys))
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_table_a_library_and_mockups_are_each_declared_once_wherever_the_daemon_is_stopped() {
    let grain = Grain::asked_or(Grain::Where(|place| {
        ["std/table", "std/docs", "std/mockups"].iter().any(|one| place.within(one))
    }));
    let found = simulate("a table, a library and mockups declared", Declared, grain).await;
    found.holds();
    let by_hand = ["SIMULATE", "SIMULATE_AT"].iter().any(|said| std::env::var(said).is_ok());
    assert!(
        by_hand || found.tried.len() >= 9,
        "{} places of the declarations were played",
        found.tried.len()
    );
}
