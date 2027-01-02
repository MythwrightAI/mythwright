//! A factory upgraded from a program that ran texts: what it had alive is
//! carried over to the behaviour of each name as the daemon starts, in
//! place and once, from what its rows hold, and goes on to what the texts
//! would have come to.
//!
//! What is upgraded is a factory the program installed before behaviours
//! (`67fab12b`) made and left, as it left it (`fixtures/upgraded`, written
//! by the upgrade play of `docs/working/behaviours.md`, *As built: the
//! language removed*): a project made with `project create`, which wrote
//! its own fleet text, two workers and two reviewers on stand-ins, and five cards, one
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
    let cloned = crate::lanes::asking(dir)
        .args(["clone", "-q"])
        .arg(fixture("shop.bundle"))
        .arg(&shop)
        .status()
        .unwrap();
    assert!(cloned.success(), "the project's repository is made from what it held");
    crate::lanes::committer(&shop);
    // And each card's place where its work was, on its branch, as the
    // program from before left it; nothing of where it came from.
    let git = |args: &[&str]| {
        let done = crate::lanes::asking(&shop).args(args).status().unwrap();
        assert!(done.success(), "git {args:?}");
    };
    // The bundle carries no committer identity for the merges still in hand.
    git(&["config", "user.name", "Ada"]);
    git(&["config", "user.email", "ada@example.invalid"]);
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
    let all = rig.read("/api/processes?project=shop&limit=0").await;
    let mut counted = BTreeMap::new();
    for one in all["instances"].as_array().unwrap() {
        // An instance of a behaviour is called by its name and version.
        let runs = match one["blueprint"].as_str().unwrap_or_default().contains('@') {
            true => "blueprint",
            false => "text",
        };
        let key =
            format!("{} {} {runs}", one["blueprint"].as_str().unwrap(), one["status"].as_str().unwrap());
        *counted.entry(key).or_default() += 1;
    }
    counted
}

/// A node started on the factory the program from before left, its
/// agents on stand-ins that finish at once, signed in as its owner.
async fn upgraded() -> Rig {
    from_before(|_| {}).await
}

async fn from_before(change: impl FnOnce(&Path)) -> Rig {
    let finishes = |says: &[&str]| crate::standin::argv(says);
    let mut rig = Rig::with("api-upgraded", |config, dir| {
        laid(&config.data_dir, dir);
        change(&config.data_dir);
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
    rig
}

/// Every card of the project, once each is done.
async fn all_done(rig: &Rig) -> Value {
    let mut moves = rig.follow("board.item.moved");
    crate::soon("every card done", async {
        loop {
            let board = crate::observed::cards(rig, "shop").await;
            if board.as_object().unwrap().values().all(|card| card["in"] == "done") {
                return board;
            }
            moves.next().await.unwrap();
        }
    })
    .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_factory_the_program_from_before_left_with_work_in_hand_carries_what_it_had_alive_to_behaviours_and_every_card_is_merged()
 {
    let rig = upgraded().await;
    let agents = rig.read("/api/agents").await;
    let old = agents["agents"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|a| a["adapter"] == "worker" || a["adapter"] == "reviewer")
        .collect::<Vec<_>>();
    assert!(!old.is_empty());
    for slot in old {
        assert_eq!(slot["needs_model"], false, "{slot}");
        assert!(slot["model"].as_str().is_some_and(|id| !id.is_empty()));
    }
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
        ("std/arrangement@24", 1),
        ("std/board@29", 1),
        ("std/cards@10", 1),
        ("std/chain@5", 1),
        ("std/docs@3", 1),
        ("std/fleet@40", 1),
        ("std/lane-round@18", 2),
        ("std/pool@11", 2),
        ("std/review@14", 1),
        ("std/reviewing@24", 1),
        ("std/role@7", 3),
        ("std/told@8", 1),
        ("std/turn@11", 2),
        ("std/work@13", 2),
        ("std/working@27", 1),
    ]
    .into_iter()
    .map(|(name, count)| (name.to_string(), count))
    .collect();
    assert_eq!(by_name, expected, "{carried:#?}");
    let retired = rig
        .event("instance.stopped", move |event| event.seq > started && event.data["why"] == "retired")
        .await;
    assert_eq!(retired.data["blueprint"], "fleet", "the project's own fleet text hands up and ends");
    // Its stages and its board, made before what they now declare of how
    // a stage merges and of a card's own review, are given it.
    for (name, since) in SINCE {
        let has = names(&table(&rig, name).await);
        let lacks: Vec<&&str> = since.iter().filter(|one| !has.contains(&one.to_string())).collect();
        assert!(lacks.is_empty(), "{name} lacks {lacks:?}");
        rig.event("collection.grown", move |event| event.seq > started && event.data["name"] == name).await;
    }

    // Every card goes on to be merged.
    let board = all_done(&rig).await;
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

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_project_of_a_factory_from_before_once_its_work_is_merged_is_given_another_id_and_goes_on_under_it()
{
    let mut rig = upgraded().await;
    let board = all_done(&rig).await;
    let before = census(&rig).await;
    // Every card merged, and once what tidies after them is done, nothing at work: what a change of id waits for.
    let mut ended = rig.follow("run.finished");
    crate::soon("the project to be at rest for its id to change", async {
        loop {
            let body = Some(json!({ "id": "orchard" }));
            let (status, asked) =
                rig.call(reqwest::Method::PATCH, "/api/projects/shop", Some(&rig.token), body).await;
            match status {
                reqwest::StatusCode::OK => return,
                reqwest::StatusCode::CONFLICT => {
                    ended.next().await.unwrap();
                }
                _ => panic!("{asked}"),
            }
        }
    })
    .await;
    rig.restart().await;
    let changed = rig.event("project.id.changed", |event| event.data["was"] == "shop").await;
    assert_eq!(changed.data["project"], "orchard");

    // Its cards from before, each as it was, under the new id and the old; what was alive is alive under it.
    assert_eq!(crate::observed::cards(&rig, "orchard").await, board);
    assert_eq!(crate::observed::cards(&rig, "shop").await, board);
    let all = rig.read("/api/processes?project=orchard&limit=0").await;
    let alive = |listed: &Value| {
        listed["instances"].as_array().unwrap().iter().filter(|one| one["status"] == "active").count()
    };
    let was_alive: usize =
        before.iter().filter(|(key, _)| key.contains(" active ")).map(|(_, count)| count).sum();
    assert_eq!(alive(&all), was_alive, "{all}");
    for card in board.as_object().unwrap().keys() {
        let history = rig.read(&format!("/api/records/{card}/history")).await.to_string();
        assert!(history.contains("done"), "{card} keeps its history: {history}");
    }
    let failed = rig
        .said(journal::EventQuery { topics: "run.failed".into(), limit: 1000, ..Default::default() })
        .await;
    let after: Vec<_> = failed.iter().filter(|event| event.seq > changed.seq).collect();
    assert!(after.is_empty(), "{after:#?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_fleet_the_program_from_before_left_reports_in_its_own_channel_until_its_team_names_another() {
    let rig = upgraded().await;
    all_done(&rig).await;
    // Where it reported, it reports: its team says no other channel.
    assert_eq!(rig.read("/api/projects/shop/fleet/channel").await["channel"], Value::Null);
    let team = rig.read("/api/projects/shop/settings/team").await;
    assert!(!team["text"].as_str().unwrap().contains("channel ="), "{team}");
    let remove = || rig.call(reqwest::Method::DELETE, "/api/channels/shop", Some(&rig.token), None);
    assert_eq!(remove().await.0, reqwest::StatusCode::CONFLICT, "its fleet posts there");
    // Named another, it moves there, and its own is free.
    rig.send("/api/channels", json!({ "name": "together" })).await;
    let (status, moved) = rig
        .call(
            reqwest::Method::PUT,
            "/api/projects/shop/fleet/channel",
            Some(&rig.token),
            Some(json!({ "channel": "together" })),
        )
        .await;
    assert_eq!((status, moved["moved"].as_bool()), (reqwest::StatusCode::OK, Some(true)), "{moved}");
    let members = rig.read("/api/channels/together").await["members"].to_string();
    for agent in ["shop-worker-1", "shop-reviewer-1"] {
        assert!(members.contains(&format!("\"{agent}\"")), "{agent} among {members}");
    }
    let (status, gone) = remove().await;
    assert_eq!(status, reqwest::StatusCode::OK, "{gone}");
}

#[tokio::test]
async fn a_projects_own_text_under_a_behaviours_name_is_not_run_and_is_said_once_as_the_daemon_starts() {
    let (mut rig, _) = fleets::rig().await;
    fleets::shop(&rig, json!({})).await;
    // The arrangement as a text of the project's own, saved by the owner.
    let text = "blueprint: std/arrangement\nsteps:\n  planted: { do: emit, with: { topic: shop.planted } }\n";
    let save =
        json!({ "path": format!("@blueprints/{}", brand::text_file("std/arrangement")), "content": text });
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

/// The fields of the stages and of the board declared since a project
/// the first version made was made, which a project of then lacks.
const SINCE: [(&str, &[&str]); 2] = [
    (
        "stages",
        &[
            "merges",
            "into",
            "after",
            "after_fail",
            "routes",
            "reroute",
            "size",
            "wait",
            "gates",
            "on_fail",
            "fixer",
            "next_after",
            "seating",
            "decides",
        ],
    ),
    ("board", &["seats", "needed", "picks", "seating", "decides", "put_back"]),
];

/// `shop`'s `table` as the daemon hands it out.
async fn table(rig: &Rig, name: &str) -> Value {
    let tables = rig.read("/api/collections?project=shop").await;
    let found = tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == name).cloned();
    found.unwrap_or_else(|| panic!("the shop has no {name}: {tables}"))
}

fn names(table: &Value) -> Vec<String> {
    table["fields"].as_array().unwrap().iter().map(|one| one["name"].as_str().unwrap().to_string()).collect()
}

/// Each table of `shop` named in [`SINCE`] as it is read: its fields by
/// name, its views and its rows.
async fn kept(rig: &Rig) -> Value {
    let mut all = serde_json::Map::new();
    for (name, _) in SINCE {
        let table = table(rig, name).await;
        let fields: serde_json::Map<String, Value> = table["fields"]
            .as_array()
            .unwrap()
            .iter()
            .map(|field| (field["name"].as_str().unwrap().to_string(), field.clone()))
            .collect();
        let rows = rig.read(&format!("/api/collections/shop/{name}/records")).await;
        let kept = json!({ "fields": fields, "views": table["views"], "rows": rows["records"] });
        all.insert(name.to_string(), kept);
    }
    Value::Object(all)
}

/// What was said in `shop`'s channel of a table an earlier version made.
async fn noted(rig: &Rig) -> Vec<String> {
    let said = crate::lanes::said(rig).await;
    said.lines().filter(|line| line.contains("was made by an earlier version")).map(str::to_string).collect()
}

#[tokio::test]
async fn a_projects_fleet_and_board_made_by_an_earlier_version_are_given_the_fields_they_now_declare_as_the_daemon_starts_keeping_all_they_had_and_saying_so_once()
 {
    let (mut rig, _) = crate::merging::rig().await;
    let stages = json!([crate::merging::work("review"), crate::merging::stage("review", "done", json!({}))]);
    let dir = crate::merging::chain(&rig, &["draft", "ready", "doing", "review", "done"], stages).await;
    // What a person made of the tables: a column of their own with a
    // value in it, a column of the fleet's called something else, and a
    // card that waits.
    rig.send("/api/collections/shop/stages/fields", json!({ "label": "Notes", "kind": "text" })).await;
    let (status, called) = rig
        .call(
            reqwest::Method::PATCH,
            "/api/collections/shop/stages/fields/rounds",
            Some(&rig.token),
            Some(json!({ "label": "Times round" })),
        )
        .await;
    assert_eq!(status, reqwest::StatusCode::OK, "{called}");
    fleets::change(&rig, "stages", "review", json!({ "notes": "Merged by the team." })).await;
    fleets::add(&rig, "Waits in draft", &[]).await;
    let had = kept(&rig).await;

    // The tables as the first version made them, without what was
    // declared since, written as the daemon is away.
    let file = rig.kept_in("shop");
    rig.stop().await;
    {
        let db = rusqlite::Connection::open(&file).unwrap();
        for (name, since) in SINCE {
            let read = "SELECT fields FROM collections WHERE project = 'shop' AND name = ?1";
            let fields: String = db.query_row(read, [name], |row| row.get(0)).unwrap();
            let mut fields: Vec<Value> = serde_json::from_str(&fields).unwrap();
            fields.retain(|field| !since.contains(&field["name"].as_str().unwrap()));
            let write = "UPDATE collections SET fields = ?1 WHERE project = 'shop' AND name = ?2";
            db.execute(write, [&serde_json::to_string(&fields).unwrap(), name]).unwrap();
        }
    }
    rig.start().await;

    // Each table was given what it lacked, once, in the write that says so.
    for (name, since) in SINCE {
        let grown = rig.event("collection.grown", move |event| event.data["name"] == name).await;
        assert_eq!(grown.data["project"], "shop");
        let mut given: Vec<String> = serde_json::from_value(grown.data["fields"].clone()).unwrap();
        given.sort();
        let mut wanted: Vec<String> = since.iter().map(|one| one.to_string()).collect();
        wanted.sort();
        assert_eq!(given, wanted, "{name}");
    }
    assert_eq!(rig.count_of("collection.grown").await, 2);
    // And it is all as it was: every field as it was declared, the
    // person's column and the label they chose; every view; every row
    // and value. The column of their own still stands after the fleet's.
    assert_eq!(kept(&rig).await, had);
    let stages = names(&table(&rig, "stages").await);
    assert_eq!(stages.last().map(String::as_str), Some("notes"), "{stages:?}");
    // Said once where the project reports, naming what each was given.
    let said = crate::soon("the notes in the project's channel", async {
        let mut messages = rig.follow("channel.message");
        loop {
            let said = noted(&rig).await;
            if said.len() == 2 {
                return said;
            }
            messages.next().await.unwrap();
        }
    })
    .await;
    assert!(said.iter().any(|one| one.contains("`stages`") && one.contains("`merges`")), "{said:?}");
    assert!(said.iter().any(|one| one.contains("`board`") && one.contains("`seats`")), "{said:?}");

    // The new cells are taken: the review stage is made a train of two by
    // its settings file, and its gates are set as `mw record set` sets them.
    let file = rig.send("/api/projects/shop/settings/board/export", json!({})).await;
    let text = file["text"].as_str().unwrap();
    let review = "title = \"review\"\n";
    assert!(text.contains(review), "{text}");
    let text =
        text.replacen(review, &format!("{review}merges = \"std/merge-train\"\nsize = 2\nwait = \"1h\"\n"), 1);
    let applied = rig.send("/api/projects/shop/settings/board/apply", json!({ "text": text })).await;
    assert_eq!(applied["changed"].as_array().map(Vec::len), Some(1), "{applied}");
    fleets::change(&rig, "stages", "review", json!({ "gates": "true" })).await;
    // And a train gathers two cards and lands them.
    let ids = crate::merging::cards(&rig, &["One", "Two"]).await;
    for id in &ids {
        crate::lanes::moved(&rig, id, "done", 0).await;
    }
    let branch = crate::lanes::git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string();
    assert_eq!(crate::merging::holds(&dir, &branch), ids);
    for (card, said) in crate::merging::said_of(&rig).await {
        assert_eq!(said, ["train.landed train-review"], "{card}");
    }

    // A start after lacks nothing, and says nothing.
    rig.restart().await;
    fleets::change(&rig, "stages", "review", json!({ "notes": "Still the team's." })).await;
    assert_eq!(rig.count_of("collection.grown").await, 2);
    assert_eq!(noted(&rig).await.len(), 2);
}

/// Who opens what, as whoever manages the factory reads it.
async fn members(rig: &Rig) -> Value {
    rig.read("/api/members").await
}

/// A workspace's members with their reach, by who.
fn reach(members: &Value, workspace: &str) -> BTreeMap<String, String> {
    let Some(all) = members["workspaces"][workspace].as_object() else { return BTreeMap::new() };
    all.iter().map(|(member, reach)| (member.clone(), reach.as_str().unwrap().to_string())).collect()
}

#[tokio::test]
async fn a_factory_from_before_membership_opens_to_everybody_what_it_did_and_so_does_whatever_is_made_after()
{
    let mut rig = upgraded().await;
    // Every slot there was is `whole` in every workspace there is, once the start has made the one this factory
    // never had; the owner holds every project by role, and so has no row; nothing is closed.
    let slots: Vec<String> = rig.read("/api/agents").await["agents"]
        .as_array()
        .unwrap()
        .iter()
        .map(|slot| format!("agent:{}", slot["name"].as_str().unwrap()))
        .collect();
    assert!(slots.len() >= 4, "{slots:?}");
    let workspaces: Vec<String> = rig.read("/api/workspaces").await["workspaces"]
        .as_array()
        .unwrap()
        .iter()
        .map(|workspace| workspace["id"].as_str().unwrap().to_string())
        .collect();
    let before = members(&rig).await;
    for workspace in &workspaces {
        let whole = reach(&before, workspace);
        for slot in &slots {
            assert_eq!(whole.get(slot).map(String::as_str), Some("whole"), "{slot} in {workspace}: {before}");
        }
        assert!(whole.keys().all(|member| member.starts_with("agent:")), "{before}");
    }
    assert!(before["closed"].as_array().unwrap().is_empty() && before["shut"].as_array().unwrap().is_empty());
    assert_eq!(before["new_workspaces_open"], true);
    assert_eq!(
        rig.count_of("identity.member.put").await,
        0,
        "the step says nothing: it is how it always was"
    );

    // Started again, the step is not taken again and what it wrote is read back.
    rig.restart().await;
    assert_eq!(members(&rig).await, before);

    // And after the step: an account invited, a workspace, a project and a slot each open what they would have.
    let code = rig.send("/api/invites", json!({})).await["code"].as_str().unwrap().to_string();
    let grace =
        json!({ "email": "grace@example.com", "name": "Grace", "password": "correct horse", "invite": code });
    let grace = rig.send("/api/auth/register", grace).await["account"]["id"].as_str().unwrap().to_string();
    let grace = format!("user:{grace}");
    rig.send("/api/workspaces", json!({ "name": "Lab" })).await;
    rig.send("/api/projects", json!({ "name": "Bench", "workspace": "lab", "set_up": false })).await;
    rig.send("/api/agents", json!({ "name": "builder", "project": "bench" })).await;
    let after = members(&rig).await;
    for workspace in workspaces.iter().chain([&"lab".to_string()]) {
        let whole = reach(&after, workspace);
        for member in slots.iter().chain([&grace, &"agent:builder".to_string()]) {
            assert_eq!(
                whole.get(member).map(String::as_str),
                Some("whole"),
                "{member} in {workspace}: {after}"
            );
        }
    }
    let owner = rig.read("/api/me").await["actor"].as_str().unwrap().to_string();
    assert_eq!(
        reach(&after, "lab").get(&owner).map(String::as_str),
        Some("whole"),
        "the maker of a workspace"
    );
    let named: Vec<&str> =
        after["projects"]["bench"].as_array().unwrap().iter().map(|one| one.as_str().unwrap()).collect();
    assert!(named.contains(&owner.as_str()) && named.contains(&"agent:builder"), "{after}");
    let projects = |token: String| {
        let rig = &rig;
        async move {
            let (_, listed) = rig.call(reqwest::Method::GET, "/api/projects", Some(&token), None).await;
            let mut ids: Vec<String> = listed["projects"]
                .as_array()
                .unwrap()
                .iter()
                .map(|project| project["id"].as_str().unwrap().to_string())
                .collect();
            ids.sort();
            ids
        }
    };
    let signed = json!({ "email": "grace@example.com", "password": "correct horse" });
    let (_, signed) = rig.post("/api/auth/login", signed).await;
    let theirs = projects(signed["token"].as_str().unwrap().to_string()).await;
    assert_eq!(
        theirs,
        projects(rig.token.clone()).await,
        "the member invited opens every project, as before"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_agent_of_no_project_from_before_keeps_working_in_its_own_folder_and_its_waiting_turn_works_there()
{
    let finishes = |says: &[&str]| crate::standin::argv(says);
    let rig = Rig::with("api-upgraded-roamer", |config, dir| {
        laid(&config.data_dir, dir);
        // Its folder, as the program from before made it when it was added.
        std::fs::create_dir_all(config.data_dir.join("slots/roamer")).unwrap();
        // An agent of no project as the program from before kept it, with a turn waiting for it.
        let factory = rusqlite::Connection::open(config.data_dir.join("journal.db")).unwrap();
        factory
            .execute(
                "INSERT INTO slots SELECT 'roamer', adapter, model, NULL, instructions, scopes, permission_mode, active,
                     created, updated, signins, '', leaving, rank, wall, reads, changes, git, secrets, outlives, web,
                     since, environment, owes FROM slots WHERE name = 'shop-worker-1'",
                [],
            )
            .unwrap();
        factory
            .execute(
                "INSERT INTO turns (id, slot, kind, thread, prompt, options, status, reply, cost_usd, input_tokens,
                     output_tokens, created, labels, outlives, restarts, again, most, project)
                 VALUES ('turn-roamer', 'roamer', 'task', 'before', 'Asked before the upgrade.', '[]', 'queued', '',
                     0, 0, 0, 1, '{}', 0, 0, 1, 3, '')",
                [],
            )
            .unwrap();
        let work = finishes(&["append", "work-%:dir%.txt", "round", "say", "Done where I am."]);
        config.adapters.push(("worker".into(), work.clone()));
        config.adapters.push(("reviewer".into(), work));
    })
    .await;
    let mut finished = rig.follow("agent.turn.finished");
    crate::soon("its waiting turn to end", async {
        while finished.next().await.unwrap().data["turn"] != "turn-roamer" {}
    })
    .await;
    let (status, signed) = rig
        .post(
            "/api/auth/login",
            json!({ "email": "ada@example.invalid", "password": "correct horse battery" }),
        )
        .await;
    assert_eq!(status, reqwest::StatusCode::OK, "{signed}");
    let agents =
        rig.call(reqwest::Method::GET, "/api/agents", Some(signed["token"].as_str().unwrap()), None).await.1;
    let roamer =
        agents["agents"].as_array().unwrap().iter().find(|one| one["name"] == "roamer").cloned().unwrap();
    assert_eq!((roamer["project"].clone(), roamer["works"].clone()), (Value::Null, json!("own")), "{roamer}");
    assert!(
        rig.config.data_dir.join("slots/roamer/work-roamer.txt").is_file(),
        "it worked in its own folder"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_slot_from_before_hears_every_kind() {
    let finishes = |says: &[&str]| crate::standin::argv(says);
    let mut rig = Rig::with("api-upgraded-hears", |config, dir| {
        laid(&config.data_dir, dir);
        // An external agent as the program from before kept it: a slot of no program, with nothing said of what it
        // hears, since nothing could be.
        let factory = rusqlite::Connection::open(config.data_dir.join("journal.db")).unwrap();
        factory
            .execute(
                "INSERT INTO slots SELECT 'outside', 'external', NULL, project, '', '[\"inbox\",\"channels:read\"]',
                     'read', active, created, updated, '[]', '', 0, 0, 0, '[]', '[]', 'off', '{}', 0, 0, since, '',
                     '' FROM slots WHERE name = 'shop-worker-1'",
                [],
            )
            .unwrap();
        let work = finishes(&["say", "Done where I am."]);
        config.adapters.push(("worker".into(), work.clone()));
        config.adapters.push(("reviewer".into(), work));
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
    let agents = rig.read("/api/agents").await;
    let outside =
        agents["agents"].as_array().unwrap().iter().find(|one| one["name"] == "outside").cloned().unwrap();
    assert_eq!((&outside["adapter"], &outside["hears"]), (&json!("external"), &json!([])), "{outside}");

    // Let in again, it is delivered every kind told it.
    let (status, invited) = rig.post("/api/agent/invite", json!({ "name": "outside" })).await;
    assert_eq!((status, &invited["agent"]["hears"]), (reqwest::StatusCode::OK, &json!([])), "{invited}");
    let handed = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(reqwest::Method::POST, "/api/agent/join", None, Some(handed)).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{joined}");
    let token = joined["token"].as_str().unwrap().to_string();
    let yard = rig.send("/api/channels", json!({ "name": "yard" })).await["id"].as_str().unwrap().to_string();
    let mut told = rig.follow("inbox.told");
    rig.send(&format!("/api/channels/{yard}/messages"), json!({ "body": "@outside the gate" })).await;
    crate::soon("outside to be told", async {
        while told.next().await.unwrap().data["owner"] != "agent:outside" {}
    })
    .await;
    let delivered = |token: String| {
        let rig = &rig;
        async move {
            let found = rig.call(reqwest::Method::GET, "/api/inbox?heard=true", Some(&token), None).await.1;
            let lines = found["lines"].as_array().unwrap().clone();
            lines.iter().map(|line| line["kind"].as_str().unwrap().to_string()).collect::<Vec<_>>()
        }
    };
    assert_eq!(delivered(token.clone()).await, ["named"]);
    // And what it hears is said of it as of one made now.
    let hears = Some(json!({ "hears": ["given"] }));
    let (status, changed) =
        rig.call(reqwest::Method::PATCH, "/api/agents/outside", Some(&rig.token), hears).await;
    assert_eq!((status, &changed["hears"]), (reqwest::StatusCode::OK, &json!(["given"])), "{changed}");
    assert!(delivered(token).await.is_empty());
}

/// Each row of a table of the shop's: its council and its title.
async fn of_councils(rig: &Rig, table: &str) -> Vec<(String, String)> {
    let read = rig.read(&format!("/api/collections/shop/{table}/records")).await;
    let rows = read["records"].as_array().cloned().unwrap_or_default();
    let said = |row: &Value, key: &str| row["data"][key].as_str().unwrap_or_default().to_string();
    rows.iter().map(|row| (said(row, "council"), said(row, "title"))).collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_councils_of_one_project_one_left_on_the_tables_from_before_mid_session_each_keep_their_own_and_neither_reads_the_others()
 {
    // Card 1076, P2: a council left on `std/council` 6 (applied before 7, never applied again) goes on keeping its
    // sessions in Review councils, open as they were, and its session under way as the daemon stops finishes there;
    // a council applied under 7 keeps them in Council sessions and Ballots, kept private.
    let mut at = None;
    let rig = Rig::with("api-upgraded-councils", |config, dir| {
        let file = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let (began, hold) = (file("began-ann"), file("hold-ann"));
        let held = [
            "read",
            "tell",
            &began,
            "began",
            "held",
            &hold,
            "ann",
            "say",
            "Fine.",
            "say",
            "DECISION: approve",
        ];
        config.adapters.push(("ann".into(), crate::standin::argv(&held)));
        config
            .adapters
            .push(("bo".into(), crate::standin::argv(&["read", "say", "Good.", "say", "DECISION: approve"])));
        at = Some(dir.to_path_buf());
    })
    .await;
    let mut rig = Rig::owned(rig).await;
    let at = at.unwrap();
    let hold = at.join("hold-ann");
    crate::hold(&hold);
    let mut began = crate::Listening::at(&at.join("began-ann"));
    let (_, channel) = crate::sat::shop(&rig, &["ann", "bo"]).await;
    for (name, seat) in [("design", "agent:ann"), ("review", "agent:bo")] {
        let params = json!({ "channel": "shop", "name": name, "seats": [seat] });
        let applied = json!({ "blueprint": "std/council", "key": format!("council-shop-{name}"), "params": params, "wait": true });
        rig.send("/api/apply", applied).await;
    }
    // Stopped, `design` is made what the program before left: a council of 6 that keeps no ballots, whose tables are
    // the project's from before (declared as it is next asked, as 6 did of a council that had none).
    rig.stop().await;
    let mut left = 0;
    let data = rig.config.data_dir.clone();
    for db in [data.join("journal.db"), data.join("journals/shop.db")].iter().filter(|db| db.exists()) {
        let connection = rusqlite::Connection::open(db).unwrap();
        let has: i64 = connection
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'instances'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        if has == 1 {
            left += connection
                .execute(
                    "UPDATE instances SET state = json_remove(state, '$.tables', '$.ballots', '$.procedured'),
                         behaviour = replace(behaviour, '@15', '@6'), source = replace(source, '@15', '@6')
                     WHERE key = 'council-shop-design'",
                    [],
                )
                .unwrap();
        }
    }
    assert_eq!(left, 1, "the council `design` is left on 6");
    rig.start().await;

    // Asked, `design` is held mid-session as the daemon stops, and finishes after it; `review` is asked meanwhile.
    let after = rig.mark();
    say_in(&rig, &channel, "@design look at shop-12").await;
    crate::soon("ann to be asked", async { began.next_line().await.unwrap() }).await;
    rig.restart().await;
    say_in(&rig, &channel, "@review look at shop-12").await;
    crate::pass(&hold, 8);
    for name in ["design", "review"] {
        let key = format!("council-{name}-");
        rig.event("instance.finished", move |event| {
            event.seq > after && event.data["key"].as_str().is_some_and(|said| said.starts_with(&key))
        })
        .await;
    }

    // Each kept its own: `design` in the tables from before, `review` in those kept private, neither in the other's.
    let two = |council: &str, title: &str| vec![(council.to_string(), title.to_string())];
    assert_eq!(of_councils(&rig, "review-councils").await, two("design", "@design look at shop-12"));
    assert_eq!(of_councils(&rig, "review-council-seats").await, two("design", "ann"));
    assert_eq!(of_councils(&rig, "council-sessions").await, two("review", "@review look at shop-12"));
    assert_eq!(of_councils(&rig, "council-ballots").await, two("review", "bo"));
    let listed = rig.read("/api/collections?project=shop").await;
    let reads = |table: &str| {
        let found =
            listed["collections"].as_array().unwrap().iter().find(|one| one["name"] == table).cloned();
        found.unwrap_or_default()["reads"].clone()
    };
    assert_eq!(
        (reads("review-councils"), reads("council-ballots")),
        (Value::Null, json!("private:councils"))
    );
    // And `design` is on 6 still, until somebody applies it again.
    let all = rig.read("/api/processes?limit=0").await;
    let design =
        all["instances"].as_array().unwrap().iter().find(|one| one["key"] == "council-shop-design").cloned();
    assert!(
        design.unwrap_or_default()["blueprint"].as_str().is_some_and(|said| said.ends_with("@6")),
        "{all}"
    );
}

async fn say_in(rig: &Rig, channel: &str, body: &str) {
    rig.send(&format!("/api/channels/{channel}/messages"), json!({ "body": body })).await;
}

/// Rewrites what the instance called `key` keeps in the stopped factory's journals: `edit`, an SQL `SET` of the
/// `instances` table. How many it changed.
#[cfg(unix)]
pub(crate) fn left_as(rig: &Rig, key: &str, edit: &str) -> usize {
    let mut left = 0;
    let data = rig.config.data_dir.clone();
    for db in [data.join("journal.db"), data.join("journals/shop.db")].iter().filter(|db| db.exists()) {
        let connection = rusqlite::Connection::open(db).unwrap();
        let has: i64 = connection
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'instances'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        if has == 1 {
            left +=
                connection.execute(&format!("UPDATE instances SET {edit} WHERE key = ?1"), [key]).unwrap();
        }
    }
    left
}

#[cfg(unix)]
#[tokio::test]
async fn a_council_left_on_the_version_before_blind_seats_asks_in_its_room_where_walls_hold_until_it_is_applied_again()
 {
    // Card 1076, P3: walls held, `std/council` 8 left to its usual is blind; one applied under 7 and not since keeps no
    // `blind`, and its sessions ask in its room as 7's did. Taken onto 8, it is blind.
    let rig = Rig::with("api-upgraded-blind", |config, dir| {
        config.walls = Some(api::Walls::Told(crate::kept_agents::holder(dir)));
        let approves = ["read", "say", "Fine.", "say", "DECISION: approve"];
        config.adapters.push(("ann".into(), crate::standin::argv(&approves)));
    })
    .await;
    let mut rig = Rig::owned(rig).await;
    let (_, channel) = crate::sat::shop(&rig, &["ann"]).await;
    crate::sat::council(&rig, json!({ "seats": ["agent:ann"] })).await;
    rig.stop().await;
    let edit = "state = json_remove(state, '$.blind', '$.procedured'), behaviour = replace(behaviour, '@15', '@7'), \
                source = replace(source, '@15', '@7')";
    assert_eq!(left_as(&rig, "council-shop-review", edit), 1, "the council is left on 7");
    rig.start().await;

    let asked = |body: &'static str| {
        let (rig, channel) = (&rig, channel.clone());
        async move {
            let after = rig.mark();
            let said = rig.send(&format!("/api/channels/{channel}/messages"), json!({ "body": body })).await;
            let came = crate::sat::ended(rig, after).await;
            assert_eq!(came["outputs"]["came"], "passed", "{came}");
            crate::sat::thread(rig, &channel, said["id"].as_str().unwrap()).await
        }
    };
    let said = asked("@review look at shop-12").await;
    assert!(said.iter().any(|one| one.ends_with("Each answers in #shop-review-room.")), "{said:?}");
    // Taken onto what ships now and applied again whole, as anything pinned is: taken alone, with nothing changed,
    // its main is not run again, and it stays open.
    let all = rig.read("/api/processes?limit=0").await;
    let found =
        all["instances"].as_array().unwrap().iter().find(|one| one["key"] == "council-shop-review").cloned();
    let (id, was) = found.map(|one| (one["id"].clone(), one["blueprint"].clone())).unwrap_or_default();
    assert_eq!(was, "std/council@7", "{all}");
    rig.send(
        &format!("/api/processes/{}/apply", id.as_str().unwrap()),
        json!({ "take": true, "force": true, "wait": true }),
    )
    .await;
    let said = asked("@review look at shop-12 again").await;
    assert!(said.iter().any(|one| one.ends_with("Each answers in a channel of its own.")), "{said:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_upgrade_restores_both_workers_program_settings_once() {
    let mut rig = from_before(|data| {
        let factory = rusqlite::Connection::open(data.join("journal.db")).unwrap();
        let changed = factory
            .execute(
                "UPDATE slots SET permission_mode = 'read', model = 'overridden'
                 WHERE name IN ('shop-worker-1', 'shop-worker-2')",
                [],
            )
            .unwrap();
        assert_eq!(changed, 2);
    })
    .await;
    all_done(&rig).await;
    for round in 0..2 {
        let events = rig
            .said(journal::EventQuery { topics: "agent.slot.set_again".into(), ..Default::default() })
            .await;
        for name in ["shop-worker-1", "shop-worker-2"] {
            let slot = rig.node().app.agents.slot(name).await.unwrap();
            assert_eq!(slot.permission_mode, "edit");
            // Their row names no model, and an agent keeps the one it has where none is said (card 1527).
            assert_eq!(slot.model.as_deref(), Some("overridden"));
            assert_eq!(
                events.iter().filter(|event| event.data["slot"] == name && event.data["run"] == "ok").count(),
                1,
                "{events:?}"
            );
        }
        if round == 0 {
            rig.restart().await;
        }
    }
}

/// The older daemon kept the row, but neither the role nor its slots
/// received the edit. Replaying only the saved agents would miss it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_upgrade_takes_a_program_edit_which_never_reached_the_role() {
    let mut rig =
        from_before(|data| {
            let shop = rusqlite::Connection::open(data.join("journals/shop.db")).unwrap();
            let changed = shop.execute(
            "UPDATE records SET data = json_set(data, '$.model', 'from-row') WHERE id = 'shop-agents-2'",
            [],
        ).unwrap();
            assert_eq!(changed, 1);
        })
        .await;
    all_done(&rig).await;
    for round in 0..2 {
        if round == 1 {
            rig.restart().await;
        }
        let updates =
            rig.said(journal::EventQuery { topics: "agent.slot.updated".into(), ..Default::default() }).await;
        for name in ["shop-worker-1", "shop-worker-2"] {
            let slot = rig.node().app.agents.slot(name).await.unwrap();
            assert_eq!(slot.model.as_deref(), Some("from-row"));
            let changed = updates.iter().filter(|e| {
                e.data["slot"] == name
                    && e.data["changed"].as_array().is_some_and(|fields| fields.contains(&json!("model")))
            });
            assert_eq!(changed.count(), 1, "{updates:?}");
        }
    }
}

#[tokio::test]
async fn a_working_stage_from_before_takes_up_a_removed_agents_card() {
    crate::let_go::upgrade().await;
}
