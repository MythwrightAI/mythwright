//! A factory upgraded from a program that ran texts: what it had alive is
//! carried over to the behaviour of each name as the daemon starts, in
//! place and once, from what its rows hold, and goes on to what the texts
//! would have come to.
//!
//! What is upgraded is a factory the program installed before behaviours
//! (`67fab12b`) made and left, as it left it (`fixtures/upgraded`, written
//! by the upgrade play of `docs/working/behaviours.md`, *As built: card
//! 526*): a project made with `project create`, which wrote its own fleet
//! text, two workers and two reviewers on stand-ins, and five cards, one
//! merged, two with a worker's turn in hand, one with its review's seats
//! looking and one waiting its turn, stopped with `down`. Its databases are
//! the program's own, as it wrote them; only where the project's folder is
//! is said again, since the folder is made here from what it held.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};

use crate::Rig;
use crate::fleets;

/// Where the fixture is.
fn fixture(file: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/upgraded").join(file)
}

/// The factory the program from before left, laid out in `data`, its
/// project's folder made in `dir` from the repository it held.
fn laid(data: &Path, dir: &Path) {
    std::fs::create_dir_all(data.join("journals")).unwrap();
    std::fs::copy(fixture("factory.db"), data.join("journal.db")).unwrap();
    std::fs::copy(fixture("shop.db"), data.join("journals/shop.db")).unwrap();
    // The files of the turns that were in hand, which the program from
    // before cut as it stopped: each is found by its name, and asked again.
    std::fs::create_dir_all(data.join("run")).unwrap();
    for file in std::fs::read_dir(fixture("run")).unwrap() {
        let file = file.unwrap().path();
        std::fs::copy(&file, data.join("run").join(file.file_name().unwrap())).unwrap();
    }
    let own = projects::own::kept_at(data, "shop");
    std::fs::create_dir_all(&own).unwrap();
    std::fs::copy(fixture("fleet.bp"), own.join("fleet.bp")).unwrap();
    let shop = dir.join("shop");
    let cloned = std::process::Command::new("git")
        .args(["clone", "-q"])
        .arg(fixture("shop.bundle"))
        .arg(&shop)
        .status()
        .unwrap();
    assert!(cloned.success(), "the project's repository is made from what it held");
    // And each card's place where its work was, on its branch, as the
    // program from before left it; nothing of where it came from.
    let git = |args: &[&str]| {
        let done = std::process::Command::new("git").arg("-C").arg(&shop).args(args).status().unwrap();
        assert!(done.success(), "git {args:?}");
    };
    for card in ["shop-2", "shop-3", "shop-4"] {
        let (place, branch) = (format!(".lanes/{card}"), format!("lane/{card}"));
        git(&["worktree", "add", "-q", "-b", &branch, &place, &format!("origin/{branch}")]);
    }
    git(&["remote", "remove", "origin"]);
    let factory = rusqlite::Connection::open(data.join("journal.db")).unwrap();
    factory.execute("UPDATE projects SET path = ?1 WHERE id = 'shop'", [shop.to_string_lossy()]).unwrap();
}

/// Each instance of the project, by what it runs and how it stands.
async fn census(rig: &Rig) -> BTreeMap<String, usize> {
    let all = rig.read("/api/instances?project=shop&limit=0").await;
    let mut counted = BTreeMap::new();
    for one in all["instances"].as_array().unwrap() {
        // An instance of a behaviour is called by its name and version.
        let runs = match one["blueprint"].as_str().unwrap_or_default().contains('@') {
            true => "behaviour",
            false => "text",
        };
        let key =
            format!("{} {} {runs}", one["blueprint"].as_str().unwrap(), one["status"].as_str().unwrap());
        *counted.entry(key).or_default() += 1;
    }
    counted
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_factory_the_program_from_before_left_with_work_in_hand_carries_what_it_had_alive_to_behaviours_and_every_card_is_merged()
 {
    let finishes = |says: &[&str]| crate::standin::argv(says);
    let mut rig = Rig::with("api-upgraded", |config, dir| {
        laid(&config.data_dir, dir);
        // The agents of the fleet were on these two stand-ins, which now
        // finish what they are asked at once.
        let work =
            finishes(&["append", "work-%:dir%.txt", "round", "say", "I wrote it.", "say", "DECISION: done"]);
        let review = finishes(&["say", "It does what the card asks.", "say", "DECISION: approve"]);
        config.adapters.push(("worker".into(), work));
        config.adapters.push(("reviewer".into(), review));
    })
    .await;
    let (status, signed) = rig
        .post(
            "/api/auth/login",
            json!({ "email": "ada@example.invalid", "password": "correct horse battery" }),
        )
        .await;
    assert_eq!(status, reqwest::StatusCode::OK, "{signed}");
    rig.token = signed["token"].as_str().unwrap().to_string();
    // What this start carried, which the program from before never said,
    // and what it says from then, and not what the program from before said.
    let all_carried = rig.event("instance.updated", |event| event.data["upgraded"] == true).await;
    let started = all_carried.seq - 1;
    let since = |topic: &str| {
        let query = journal::EventQuery { topics: topic.to_string(), limit: 100_000, ..Default::default() };
        let rig = &rig;
        async move { rig.said(query).await.into_iter().filter(|event| event.seq > started).collect::<Vec<_>>() }
    };

    // What the start carried, once each, and what it ended.
    let carried: Vec<Value> = since("instance.updated")
        .await
        .into_iter()
        .filter(|event| event.data["upgraded"] == true)
        .map(|event| event.data)
        .collect();
    let mut by_name: BTreeMap<String, usize> = BTreeMap::new();
    for one in &carried {
        *by_name.entry(one["blueprint"].as_str().unwrap().to_string()).or_default() += 1;
    }
    let expected: BTreeMap<String, usize> = [
        ("std/agent@3", 5),
        ("std/arrangement@22", 1),
        ("std/board@16", 1),
        ("std/cards@8", 1),
        ("std/chain@3", 1),
        ("std/docs@2", 1),
        ("std/fleet@34", 1),
        ("std/lane-round@16", 2),
        ("std/pool@9", 2),
        ("std/review@12", 1),
        ("std/reviewing@19", 1),
        ("std/role@7", 3),
        ("std/told@6", 1),
        ("std/turn@9", 2),
        ("std/work@12", 2),
        ("std/working@18", 1),
    ]
    .into_iter()
    .map(|(name, count)| (name.to_string(), count))
    .collect();
    assert_eq!(by_name, expected, "{carried:#?}");
    let retired = rig
        .event("instance.stopped", move |event| event.seq > started && event.data["why"] == "retired")
        .await;
    assert_eq!(retired.data["blueprint"], "fleet", "the project's own fleet text hands up and ends");

    // Every card goes on to be merged.
    let mut moves = rig.follow("board.item.moved");
    let board = crate::soon("every card done", async {
        loop {
            let board = crate::observed::cards(&rig, "shop").await;
            if board.as_object().unwrap().values().all(|card| card["in"] == "done") {
                return board;
            }
            moves.next().await.unwrap();
        }
    })
    .await;
    assert_eq!(board.as_object().unwrap().len(), 5, "{board}");

    // Nothing failed, and nothing alive runs a text.
    for topic in ["run.failed", "instance.failed"] {
        let failed = since(topic).await;
        assert!(failed.is_empty(), "{failed:#?}");
    }
    let alive: Vec<String> = census(&rig)
        .await
        .into_iter()
        .filter(|(key, _)| key.contains(" active ") || key.contains(" starting "))
        .filter(|(key, _)| key.ends_with(" text"))
        .map(|(key, _)| key)
        .collect();
    assert!(alive.is_empty(), "alive and running a text: {alive:?}");
}

#[tokio::test]
async fn a_projects_own_text_under_a_behaviours_name_is_not_run_and_is_said_once_as_the_daemon_starts() {
    let (mut rig, _) = fleets::rig().await;
    fleets::shop(&rig, json!({})).await;
    // The arrangement as a text of the project's own, saved by the owner.
    let text = "blueprint: std/arrangement\nsteps:\n  planted: { do: emit, with: { topic: shop.planted } }\n";
    let save = json!({ "path": format!("@blueprints/{}", brand::blueprint_file("std/arrangement")), "content": text });
    let (status, answer) =
        rig.call(reqwest::Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(save)).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{answer}");
    fleets::change(&rig, "agents", "worker", json!({ "told": "Work the card." })).await;
    assert_eq!(rig.count_of("shop.planted").await, 0, "the project's own text ran");

    // Once the daemon is back, it is said to be no longer run, once, where
    // the project reports.
    rig.restart().await;
    let said = rig.event("project.text_retired", |_| true).await;
    assert_eq!(said.data["blueprint"], "std/arrangement", "{said:?}");
    let body = said.data["says"].as_str().unwrap().to_string();
    assert!(body.contains("is no longer run") && body.contains("The file is left where it is"), "{body}");
    crate::soon("the sentence in the project's channel", async {
        let mut said = rig.follow("channel.message");
        while !crate::lanes::said(&rig).await.contains(&body) {
            said.next().await.unwrap();
        }
    })
    .await;
    rig.restart().await;
    fleets::change(&rig, "agents", "worker", json!({ "told": "Work the card well." })).await;
    assert_eq!(rig.count_of("project.text_retired").await, 1);
    assert_eq!(rig.count_of("shop.planted").await, 0);
}
