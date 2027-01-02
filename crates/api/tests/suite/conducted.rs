//! A factory the program from before the conductors left, taken up by
//! this one: everything live at the top of each place is looked after by
//! that place's conductor as it starts, and nothing of it is stopped,
//! begun again or said for it.
//!
//! What is taken up is a factory release `09e3e3ff2` made and left as it
//! left it (`fixtures/conducted`, made by a script with stand-in agents
//! and stopped with `down`): a project `shop` with its board and a fleet
//! of two workers and a reviewer, a card in `doing` with the worker's turn
//! in hand, one in `review` with the reviewer's turn in hand, one done and
//! one waiting; automations on its table `reading`, one due with the turn
//! of the agent it asks in hand; a table filled by `std/fills` and one
//! kept in sync with a file (`std/connect`, `std/synced`); a `std/bot`, a
//! `std/table` and a package's blueprint, as that package installed; a
//! blueprint of its own that had failed (`broken`); a council applied for
//! no project; and a second project, `yard`, in a journal of its own.
//! Where it was made and the machine's name were written over after with
//! neutral ones (`/srv/conducted`, `play`), the files compacted so that no
//! page keeps the old (the `homes` gate).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{Value, json};

use crate::Rig;
use crate::conductors::conducted;

fn fixture(file: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/conducted").join(file)
}

fn copied(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for one in std::fs::read_dir(from).unwrap() {
        let one = one.unwrap().path();
        let there = to.join(one.file_name().unwrap());
        match one.is_dir() {
            true => copied(&one, &there),
            false => drop(std::fs::copy(&one, &there).unwrap()),
        }
    }
}

/// A row of what was live, as the program from before left it: what it
/// was called, what it was under, as whom, with what, and its text.
type Kept = (String, Option<String>, String, String, String, String);

/// What was live in each database, by id, and where each handler was.
#[derive(Default)]
pub(crate) struct Before {
    live: BTreeMap<String, Kept>,
    places: BTreeMap<(String, String, String), i64>,
}

const LIVE: &str = "SELECT id, key, parent, principal, params, state, source FROM instances
                    WHERE status IN ('starting', 'active')";

fn read(file: &Path, before: &mut Before) {
    let connection = rusqlite::Connection::open(file).unwrap();
    let mut statement = connection.prepare(LIVE).unwrap();
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                (row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?, row.get(6)?),
            ))
        })
        .unwrap();
    before.live.extend(rows.map(Result::unwrap));
    let mut statement = connection.prepare("SELECT instance, handler, journal, seq FROM places").unwrap();
    let rows = statement
        .query_map([], |row| Ok(((row.get(0)?, row.get(1)?, row.get(2)?), row.get::<_, i64>(3)?)))
        .unwrap();
    before.places.extend(rows.map(Result::unwrap));
}

impl Before {
    /// Each fleet's arrangement with what it brings up: its roles and their agents, its pools and its stages. Not
    /// what a stage began for a card.
    fn arranged(&self) -> BTreeSet<String> {
        let key = |id: &str| self.live.get(id).map_or("", |row| row.0.as_str());
        let within = |id: &String| {
            let parent = self.live[id].1.as_deref().unwrap_or_default();
            let above = self.live.get(parent).and_then(|row| row.1.as_deref()).unwrap_or_default();
            key(id) == "arrangement"
                || key(parent) == "arrangement"
                || (key(parent).starts_with("role-") && key(above) == "arrangement")
        };
        self.live.keys().filter(|id| within(id)).cloned().collect()
    }
}

/// Whether `now` says all `was` said, each thing as it was: it may say more, a setting there was none of before.
fn still_says(was: &Value, now: &Value) -> bool {
    match (was, now) {
        (Value::Object(was), Value::Object(now)) => {
            was.iter().all(|(name, value)| now.get(name).is_some_and(|now| still_says(value, now)))
        }
        (Value::Array(was), Value::Array(now)) => {
            was.len() == now.len() && was.iter().zip(now).all(|(was, now)| still_says(was, now))
        }
        _ => was == now,
    }
}

/// The factory the program from before left, laid out in `data`, each
/// project's folder made in `dir` from the repository it held; and what
/// was live in it, read before anything of this program opened it.
pub(crate) fn laid(data: &Path, dir: &Path, package: bool) -> Before {
    std::fs::create_dir_all(data.join("journals")).unwrap();
    std::fs::copy(fixture("factory.db"), data.join("journal.db")).unwrap();
    for project in ["shop", "yard"] {
        std::fs::copy(fixture(&format!("{project}.db")), data.join(format!("journals/{project}.db")))
            .unwrap();
    }
    copied(&fixture("run"), &data.join("run"));
    // The package whose blueprint a process of it runs, installed as the program from before installed it: what
    // ships of it now, by the name its process says (`<package>/<blueprint>`), which is none of this suite's to say.
    let shop = rusqlite::Connection::open(data.join("journals/shop.db")).unwrap();
    let named: String = shop
        .query_row(
            "SELECT substr(behaviour, 1, instr(behaviour, '/') - 1) FROM instances
             WHERE parent IS NULL AND instr(behaviour, '/') > 0 AND behaviour NOT LIKE 'std/%'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    drop(shop);
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../extensions").join(&named);
    if package {
        copied(&shipped, &data.join("extensions").join(&named));
    }
    let git = |at: &Path, args: &[&str]| {
        let done = crate::lanes::asking(at).args(args).status().unwrap();
        assert!(done.success(), "git {args:?}");
    };
    for project in ["shop", "yard"] {
        let bundle = fixture(&format!("{project}.bundle"));
        git(dir, &["clone", "-q", bundle.to_str().unwrap(), project]);
        crate::lanes::committer(&dir.join(project));
    }
    // Each card in hand's place, on its branch, as the program from before left it.
    let shop = dir.join("shop");
    // The bundle carries no Git configuration. Both worktrees need a committer to finish their cards.
    git(&shop, &["config", "user.name", "Ada"]);
    git(&shop, &["config", "user.email", "ada@example.invalid"]);
    for card in ["shop-2", "shop-3"] {
        let (place, branch) = (format!(".lanes/{card}"), format!("lane/{card}"));
        git(&shop, &["worktree", "add", "-q", "-b", &branch, &place, &format!("origin/{branch}")]);
    }
    for project in ["shop", "yard"] {
        git(&dir.join(project), &["remote", "remove", "origin"]);
    }
    let factory = rusqlite::Connection::open(data.join("journal.db")).unwrap();
    for project in ["shop", "yard"] {
        let path = dir.join(project).to_string_lossy().to_string();
        factory.execute("UPDATE projects SET path = ?1 WHERE id = ?2", [path.as_str(), project]).unwrap();
    }
    drop(factory);
    let mut before = Before::default();
    for file in ["journal.db", "journals/shop.db", "journals/yard.db"] {
        read(&data.join(file), &mut before);
    }
    before
}

/// A node started on the factory the program from before left, its
/// agents on stand-ins that finish at once, signed in as its owner; and
/// what was live in it before it started.
pub(crate) async fn taken_up(label: &str) -> (Rig, Before, std::path::PathBuf) {
    taken_up_with(label, true).await
}

/// The same, with the package whose blueprint a process of the shop runs taken away, or not (`package`).
pub(crate) async fn taken_up_with(label: &str, package: bool) -> (Rig, Before, std::path::PathBuf) {
    let finishes = |says: &[&str]| crate::standin::argv(says);
    let (mut before, mut data) = (Before::default(), std::path::PathBuf::new());
    let mut rig = Rig::with(label, |config, dir| {
        before = laid(&config.data_dir, dir, package);
        data = config.data_dir.clone();
        let work =
            finishes(&["append", "work-%:dir%.txt", "round", "say", "I wrote it.", "say", "DECISION: done"]);
        let review = finishes(&["say", "It does what the card asks.", "say", "DECISION: approve"]);
        config.adapters.push(("worker".into(), work));
        config.adapters.push(("reviewer".into(), review));
        config.adapters.push(("helper".into(), finishes(&["say", "Noted."])));
    })
    .await;
    let asked = json!({ "email": "ada@example.invalid", "password": "correct horse battery" });
    let (status, signed) = rig.post("/api/auth/login", asked).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{signed}");
    rig.token = signed["token"].as_str().unwrap().to_string();
    (rig, before, data)
}

/// Every live instance at the top, as listed.
async fn tops(rig: &Rig) -> Vec<Value> {
    let all = rig.read("/api/processes?live=true&roots=true&limit=0").await;
    all["instances"].as_array().unwrap().clone()
}

/// The events said on `topics` since `after`, by what they were said of.
async fn since(rig: &Rig, topics: &str, after: u64) -> Vec<kernel::Event> {
    let query = journal::EventQuery { topics: topics.to_string(), limit: 100_000, ..Default::default() };
    rig.said(query).await.into_iter().filter(|event| event.seq > after).collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_factory_from_before_the_conductors_is_looked_after_whole_as_it_starts_with_nothing_stopped_begun_again_or_said()
 {
    let (mut rig, before, data) = taken_up("api-conducted").await;
    let (factory, shop, yard) =
        (conducted(&rig, "@").await, conducted(&rig, "shop").await, conducted(&rig, "yard").await);
    let id = |said: &Value| said["process"]["id"].as_str().unwrap().to_string();
    let conductor_of = |project: &Value| match project.as_str() {
        None => id(&factory),
        Some("shop") => id(&shop),
        Some("yard") => id(&yard),
        Some(other) => panic!("a project the factory had not: {other}"),
    };

    // Each live process at the top is looked after by its place's conductor, and each conductor by the factory's.
    for one in tops(&rig).await {
        let looked_after_by = one["supervisor"].as_str().map(str::to_string);
        let meant = match one["key"] == "conductor" {
            true if one["project"].is_null() => None,
            true => Some(id(&factory)),
            false => Some(conductor_of(&one["project"])),
        };
        assert_eq!(looked_after_by, meant, "{one}");
    }

    // Nothing of what was live is stopped, begun again or applied again by the conductors; what was carried
    // over as the program started, it was carried by the upgrade, which the conductors have no part in.
    let all = since(&rig, "instance.started,instance.updated,instance.stopped,instance.finished", 0).await;
    let carried: Vec<String> = all
        .iter()
        .filter(|event| event.topic == "instance.updated" && event.data["upgraded"] == true)
        .filter_map(|event| event.source.instance.clone())
        .collect();
    let tops_before: Vec<&String> =
        before.live.iter().filter(|(_, (_, parent, ..))| parent.is_none()).map(|(id, _)| id).collect();
    for event in &all {
        let Some(of) = event.source.instance.as_ref().filter(|of| tops_before.contains(of)) else { continue };
        let upgraded = event.topic == "instance.updated" && event.data["upgraded"] == true;
        assert!(upgraded, "{} of {of}, which was live at the top before: {:?}", event.topic, event.data);
    }
    let arranged = before.arranged();
    assert!(arranged.len() > 10, "the two fleets' roles, agents, pools and stages: {arranged:?}");
    // And kept what it was: its name, what it is under, as whom, with what, and its text, but what the upgrade carried.
    for file in ["journal.db", "journals/shop.db", "journals/yard.db"] {
        let mut now = Before::default();
        read(&data.join(file), &mut now);
        for (id, row) in &now.live {
            let Some(was) = before.live.get(id).filter(|_| !carried.contains(id)) else { continue };
            // What it keeps as it goes is its own work's, which goes on below the top; at the top, nothing changed it.
            let (mut row, mut was) = (row.clone(), was.clone());
            if was.1.is_some() {
                (row.4, was.4) = (String::new(), String::new());
            }
            // A council carries the tables of its own it kept into its project's tables of councils as the daemon
            // starts, in a run of its own (card 962): what it keeps says so; nothing else of it changed.
            let key: &str = &row.0;
            if key.starts_with("council-") {
                assert!(
                    row.4.contains("review-councils"),
                    "{id} keeps its project's tables of councils: {}",
                    row.4
                );
                (row.4, was.4) = (String::new(), String::new());
            }
            // A fleet whose working stage is from before 26 is arranged again as the daemon starts, by what set it up
            // and not by a conductor (`setup::followed`, card 1783): as whoever applied it, with all it was given.
            if arranged.contains(id) {
                let by = |row: &Kept| serde_json::from_str::<kernel::Principal>(&row.2).unwrap();
                assert_eq!(by(&row), by(&was), "{id} in {file}");
                let given = |row: &Kept| serde_json::from_str::<Value>(&row.3).unwrap();
                assert!(still_says(&given(&was), &given(&row)), "{id} in {file}: {} was {}", row.3, was.3);
                (row.2, was.2) = (String::new(), String::new());
                (row.3, was.3) = (String::new(), String::new());
            }
            assert_eq!(row, was, "{id} in {file}");
        }
        // And each handler is where it was, or further on.
        for (place, seq) in &now.places {
            if let Some(was) = before.places.get(place) {
                assert!(seq >= was, "{place:?} went back from {was} to {seq}");
            }
        }
    }

    // Arranged again, none of what a fleet stands on was stopped on the way.
    for event in all.iter().filter(|event| matches!(&*event.topic, "instance.stopped" | "instance.finished"))
    {
        let of = event.source.instance.as_deref().unwrap_or_default();
        assert!(!arranged.contains(of), "{} of {of}: {:?}", event.topic, event.data);
    }

    // What had failed before was not looked after and is not taken up.
    let failed = rig.read("/api/processes?project=shop&blueprint=broken&limit=0").await;
    let broken = &failed["instances"][0];
    assert_eq!(
        (broken["status"].as_str(), &broken["supervisor"]),
        (Some("failed"), &Value::Null),
        "{broken}"
    );

    // The yard's conductor keeps what it looks after in the yard's own journal.
    let yards = rusqlite::Connection::open(data.join("journals/yard.db")).unwrap();
    let kept: i64 = yards
        .query_row("SELECT count(*) FROM instances WHERE supervisor = ?1", [id(&yard)], |row| row.get(0))
        .unwrap();
    assert!(kept >= 3, "the yard's board, fleet and docs: {kept}");
    drop(yards);

    // The turns in hand go on: each card in hand is done.
    tokio::join!(
        crate::lanes::moved(&rig, "shop-2", "done", 0),
        crate::lanes::moved(&rig, "shop-3", "done", 0),
    );
    let cards = crate::observed::cards(&rig, "shop").await;
    for card in ["shop-2", "shop-3"] {
        assert_eq!(cards[card]["in"], "done", "{cards}");
    }
    assert_eq!(cards["shop-4"]["in"], "backlog", "{cards}");

    // Nothing was said by a conductor of its own, in a channel, an inbox or on a bell: what the fleet says in its
    // project's channel is said as that project's conductor, which says which blueprint it was (`said_by`). But that a
    // table was made by an earlier version and given what its blueprint now declares (`setup::grown`), which every
    // field a fleet's table has gained since the program from before is said by once (`commands`, card 483).
    let said = since(&rig, "channel.message,inbox.*,notice.*", 0).await;
    let grown = |event: &&kernel::Event| {
        event.data["body"].as_str().is_some_and(|body| body.contains("was made by an earlier version"))
    };
    let its_own = |event: &&kernel::Event| {
        event.source.actor.as_deref().is_some_and(|by| by.starts_with("conductor:"))
            && event.data["said_by"]["blueprint"].as_str().is_none_or(|by| by.starts_with("std/conductor"))
            && !grown(event)
    };
    let theirs: Vec<_> = said.iter().filter(its_own).collect();
    assert!(theirs.is_empty(), "{theirs:?}");

    // Each fleet was arranged again once, and its stage finds the cards an agent let go left.
    let again = |events: &[kernel::Event]| {
        let of =
            |event: &&kernel::Event| event.source.instance.as_ref().is_some_and(|of| arranged.contains(of));
        let key = |event: &kernel::Event| before.live[event.source.instance.as_ref().unwrap()].0.clone();
        events.iter().filter(of).map(key).filter(|key| key == "arrangement").count()
    };
    assert_eq!(again(&since(&rig, "instance.updated", 0).await), 2, "the shop's and the yard's, once each");
    for project in ["shop", "yard"] {
        let all = rig.read(&format!("/api/processes?project={project}&live=true&limit=0")).await;
        let stage = all["instances"]
            .as_array()
            .unwrap()
            .iter()
            .find(|one| one["key"].as_str().is_some_and(|key| key.starts_with("working-")));
        assert_eq!(stage.unwrap()["blueprint"], "std/working@27", "{project}");
    }

    // Started again, nothing more is taken up.
    let adopted = rig.count_of("process.adopted").await;
    assert!(adopted > 0, "what was live was taken up as it started");
    let mark = rig.mark();
    rig.restart().await;
    for conductor in [&factory, &shop, &yard] {
        let id = id(conductor);
        rig.event("run.finished", |event| {
            event.seq > mark
                && event.data["flow"] == "on.started"
                && event.source.instance.as_deref() == Some(id.as_str())
        })
        .await;
    }
    assert_eq!(rig.count_of("process.adopted").await, adopted);
    assert_eq!(again(&since(&rig, "instance.updated", 0).await), 2, "no fleet is arranged at every start");
}
