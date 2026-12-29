//! The conductors: one for the factory, applied as the daemon starts, and
//! one for each project, applied by the factory's, each looking after what
//! is applied at the top of its place from the write that makes it, and
//! taking up what was made before it was there. And what is kept for them
//! alone: their key, their blueprint and their actions.

use std::collections::{BTreeMap, BTreeSet};

use reqwest::StatusCode;
use serde_json::{Value, json};

use crate::Rig;
use crate::apart::COUNTER;

/// What is listed as running, but each place's conductor (`std/conductor`)
/// and what it keeps its runs with (`std/runs-kept`): every factory has
/// them, and them for each project, beside what is applied in it, and a
/// test of what else runs holds that and not them.
pub(crate) fn but_conductors(listed: &serde_json::Value) -> serde_json::Value {
    let all = listed.as_array().cloned().unwrap_or_default();
    serde_json::Value::Array(all.into_iter().filter(|one| !conductors(one)).collect())
}

/// Whether a process listed, or an `instance.started` said, is a place's
/// conductor or what keeps its runs.
pub(crate) fn conductors(one: &serde_json::Value) -> bool {
    let named = |name: &str| one["blueprint"].as_str().is_some_and(|one| one.starts_with(name));
    one["key"] == "conductor" || one["key"] == "runs-kept" || named("std/conductor") || named("std/runs-kept")
}

/// The keys every place's conductor and what keeps its runs are applied under, as SQL lists them.
pub(crate) const CONDUCTORS_KEYS: &str = "('conductor', 'runs-kept')";

/// What `GET /api/conductors/<place>` says once `place` has its conductor
/// and nothing of it is left that nothing live looks after.
pub(crate) async fn conducted(rig: &Rig, place: &str) -> Value {
    let mut follow =
        rig.follow_after(rig.mark(), "process.adopted,instance.started,instance.active,run.finished");
    let last = std::sync::Mutex::new(Value::Null);
    let waited = tokio::time::timeout(crate::PATIENCE, async {
        loop {
            let (status, said) = rig.get(&format!("/api/conductors/{place}")).await;
            let unlooked = said["unlooked"].as_array().map(Vec::len).unwrap_or(1);
            if status == StatusCode::OK && said["process"]["id"].is_string() && unlooked == 0 {
                return said;
            }
            *last.lock().unwrap() = said;
            follow.next().await.unwrap();
        }
    })
    .await;
    match waited {
        Ok(said) => said,
        Err(_) => {
            let last = last.lock().unwrap().clone();
            panic!(
                "timed out waiting for {place}'s conductor to look after everything of it: it said {}\nthe conductors: {}\nwhat happened last:\n{}",
                last,
                rig.read("/api/conductors").await,
                rig.lately().await
            )
        }
    }
}

/// Once `place`'s conductor has looked again at what it owes as it began
/// to listen (`std/conductor` 4), and the process it keeps its runs with
/// has run as it was applied (`std/conductor` 5): for a test that counts
/// what was run or said, which either would otherwise fall among.
pub(crate) async fn listened(rig: &Rig, place: &str) {
    let conductor = conducted(rig, place).await["process"]["id"].clone();
    rig.event("run.finished", |event| {
        event.data["flow"] == "on.listening" && event.source.instance.as_deref() == conductor.as_str()
    })
    .await;
    let said = rig.read(&format!("/api/conductors/{place}")).await;
    let kept = said["looks_after"].as_array().into_iter().flatten().find(|one| one["key"] == "runs-kept");
    if let Some(kept) = kept.and_then(|one| one["id"].as_str()).map(str::to_string) {
        rig.event("run.finished", |event| {
            event.data["flow"] == "main" && event.source.instance.as_deref() == Some(kept.as_str())
        })
        .await;
    }
}

fn blueprints(said: &Value) -> Vec<String> {
    let mut all: Vec<String> = said["looks_after"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["blueprint"].as_str().unwrap().to_string())
        .collect();
    all.sort();
    all.dedup();
    all
}

#[tokio::test]
async fn a_process_taken_up_between_reads_is_listed_once_under_its_conductor() {
    use std::task::{Context, Waker};

    let rig = Rig::new().await;
    listened(&rig, "@").await;
    let factory = conducted(&rig, "@").await;
    let conductor = factory["process"]["id"].as_str().unwrap();
    let applied = rig.send("/api/apply", json!({ "source": COUNTER, "wait": true })).await;
    let id = applied["instance"].as_str().unwrap();
    let app = &rig.node().app;
    let db = app.journal.db();
    // Leave the counter as if it had started before its conductor.
    let counter = id.to_string();
    let changed = db
        .call(move |connection| {
            connection.execute("UPDATE instances SET supervisor = NULL WHERE id = ?1", [counter])
        })
        .await
        .unwrap();
    assert_eq!(changed, 1);
    assert!(app.engine.to_adopt(None).await.unwrap().iter().any(|one| one.id == id));

    // With only the factory journal, the first three reads find the conductor,
    // the live supervisors and the unlooked processes. In the old order they
    // found the conductor, its charges and the live supervisors instead.
    let answer = conducting::routes::conductor(&app.engine, &app.journal, "@");
    let mut answer = std::pin::pin!(tokio::task::unconstrained(answer));
    for _ in 0..3 {
        // Queue exactly one read per poll, even on a fast database thread.
        let (release, held) = std::sync::mpsc::channel();
        let hold = db.call_apart(move |_| {
            let _ = held.recv();
            Ok(())
        });
        assert!(answer.as_mut().poll(&mut Context::from_waker(Waker::noop())).is_pending());
        release.send(()).unwrap();
        hold.await.unwrap();
        db.call_apart(|_| Ok(())).await.unwrap();
    }
    assert!(app.engine.supervise(id, conductor, vec![]).await.unwrap());
    let said = answer.await.unwrap();
    let count = |list: &str| said[list].as_array().unwrap().iter().filter(|one| one["id"] == id).count();
    assert_eq!((count("looks_after"), count("unlooked")), (1, 0), "{said}");
}

#[tokio::test]
async fn a_new_project_is_given_its_conductor_which_looks_after_what_it_was_set_up_with() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["board"] })).await;
    let shop = conducted(&rig, "shop").await;
    assert_eq!(shop["actor"], "conductor:shop", "{shop}");
    let looked_after = blueprints(&shop);
    assert!(looked_after.iter().any(|one| one.starts_with("std/board@")), "{shop}");
    // Its conductor is the factory's to look after, and the factory's is nobody's.
    let factory = conducted(&rig, "@").await;
    assert_eq!(factory["actor"], "conductor:@");
    assert_eq!(shop["process"]["supervisor"], factory["process"]["id"], "{shop}");
    assert!(factory["process"]["supervisor"].is_null());
    let theirs: Vec<&Value> =
        factory["looks_after"].as_array().unwrap().iter().map(|one| &one["id"]).collect();
    assert!(theirs.contains(&&shop["process"]["id"]), "{factory}");
    // Listed the factory's first.
    let all = rig.read("/api/conductors").await;
    let places: Vec<&str> =
        all["conductors"].as_array().unwrap().iter().map(|one| one["project"].as_str().unwrap()).collect();
    assert_eq!(places, ["@", "shop"]);
    // Nothing was said in any channel for it.
    let query = journal::EventQuery { topics: "channel.message".into(), limit: 1000, ..Default::default() };
    let said: Vec<_> = rig
        .said(query)
        .await
        .into_iter()
        .filter(|event| event.source.actor.as_deref().is_some_and(|actor| actor.starts_with("conductor")))
        .collect();
    assert!(said.is_empty(), "{said:?}");
}

#[tokio::test]
async fn a_conductor_is_looked_up_where_its_place_keeps_it_and_finds_only_its_own() {
    let rig = Rig::new().await;
    for name in ["Shop", "Yard"] {
        rig.send("/api/projects", json!({ "name": name, "set_up": false })).await;
    }
    let mut ids = BTreeMap::new();
    for place in ["@", "shop", "yard"] {
        ids.insert(place, conducted(&rig, place).await["process"]["id"].as_str().unwrap().to_string());
    }
    // Each looked up in its own place (card 1415): a project's in its own journal and the factory's in its own, read
    // by what is of nobody's; never by reading every project's.
    let engine = &rig.node().app.engine;
    for (place, project) in [("@", None), ("shop", Some("shop")), ("yard", Some("yard"))] {
        let found: Vec<String> = conducting::answer::live_of(engine, project)
            .await
            .unwrap()
            .into_iter()
            .map(|one| one.id)
            .collect();
        assert_eq!(found, [ids[place].clone()], "{place}");
    }
    let nobodys = runner::ProcessFilter { live_only: true, nobodys: true, limit: 1000, ..Default::default() };
    let nobodys = engine.processes(nobodys).await.unwrap();
    assert!(nobodys.iter().any(|one| one.id == ids["@"]), "{nobodys:?}");
    assert!(nobodys.iter().all(|one| one.project.is_none()), "{nobodys:?}");
    let every = runner::ProcessFilter { live_only: true, limit: 1000, ..Default::default() };
    let every = engine.processes(every).await.unwrap();
    let theirs: BTreeSet<&str> =
        every.iter().filter(|one| one.project.is_none()).map(|one| one.id.as_str()).collect();
    assert_eq!(nobodys.iter().map(|one| one.id.as_str()).collect::<BTreeSet<_>>(), theirs);
}

#[tokio::test]
async fn what_is_applied_at_the_top_once_a_conductor_is_there_is_looked_after_from_the_write_that_makes_it() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["board"] })).await;
    let shop = conducted(&rig, "shop").await;
    let mark = rig.mark();
    let applied = rig.send("/api/apply", json!({ "source": COUNTER, "project": "shop", "wait": true })).await;
    let id = applied["instance"].as_str().unwrap();
    let one = rig.read(&format!("/api/processes/{id}")).await;
    assert_eq!(one["instance"]["supervisor"], shop["process"]["id"], "{one}");
    // Nothing took it up: it was looked after as it was made.
    let query = journal::EventQuery { topics: "process.adopted".into(), limit: 1000, ..Default::default() };
    let adopted: Vec<_> = rig.said(query).await.into_iter().filter(|event| event.seq > mark).collect();
    assert!(adopted.iter().all(|event| event.data["process"] != json!(id)), "{adopted:?}");
}

#[tokio::test]
async fn a_project_called_factory_has_a_conductor_of_its_own_and_the_factorys_is_still_at_its_own_place() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Factory", "set_up": ["board"] })).await;
    let theirs = conducted(&rig, "factory").await;
    assert_eq!(theirs["actor"], "conductor:factory");
    let factorys = conducted(&rig, "@").await;
    assert_eq!(factorys["actor"], "conductor:@");
    assert_ne!(theirs["process"]["id"], factorys["process"]["id"]);
}

#[tokio::test]
async fn a_second_start_takes_up_nothing_more() {
    let mut rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["board"] })).await;
    let before = conducted(&rig, "shop").await;
    let factory = conducted(&rig, "@").await;
    let adopted = rig.count_of("process.adopted").await;
    let mark = rig.mark();
    rig.restart().await;
    // The factory's is applied again and found; each project's is the one it was.
    let again = conducted(&rig, "shop").await;
    assert_eq!(again["process"]["id"], before["process"]["id"]);
    assert_eq!(conducted(&rig, "@").await["process"]["id"], factory["process"]["id"]);
    // Once each has swept as the daemon came up, nothing more was taken up.
    for one in [&factory, &before] {
        let id = one["process"]["id"].as_str().unwrap().to_string();
        rig.event("run.finished", |event| {
            event.seq > mark
                && event.data["flow"] == "on.started"
                && event.source.instance.as_deref() == Some(id.as_str())
        })
        .await;
    }
    assert_eq!(rig.count_of("process.adopted").await, adopted);
}

/// Applies `source` for shop as the rig's owner and waits: why its run failed.
async fn refused_run(rig: &Rig, source: &str) -> String {
    let asked = json!({ "source": source, "project": "shop", "wait": true });
    let answer = rig.send("/api/apply", asked).await;
    let finished = &answer["finished"];
    assert_eq!(finished["status"], "failed", "{answer}");
    finished["steps"][0]["error"].as_str().or(finished["error"].as_str()).unwrap_or_default().to_string()
}

#[tokio::test]
async fn what_only_an_installed_conductor_does_is_refused_a_persons_own_blueprint_and_their_conductors_key_and_blueprint_too()
 {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["board"] })).await;
    let shop = conducted(&rig, "shop").await;
    let some = crate::but_conductors(&shop["looks_after"])[0]["id"].as_str().unwrap().to_string();
    for (action, with) in [
        ("process.owed", "{}".to_string()),
        ("process.adopt", format!("{{ instance: {some} }}")),
        ("conductor.ensure", "{ project: shop }".to_string()),
        ("conductor.stop", "{ project: gone }".to_string()),
        ("process.decided", format!("{{ instance: {some}, decided: nothing }}")),
        ("conductor.say", format!("{{ instance: {some}, body: hello }}")),
        ("conductor.tell", format!("{{ instance: {some}, body: hello }}")),
    ] {
        let mine = format!("blueprint: mine\nsteps:\n  one: {{ do: {action}, with: {with} }}\n");
        let why = refused_run(&rig, &mine).await;
        assert!(why.contains("only the installed conductor"), "{action}: {why}");
    }
    // Nothing of it changed hands.
    let one = rig.read(&format!("/api/processes/{some}")).await;
    assert_eq!(one["instance"]["supervisor"], shop["process"]["id"]);

    // A second conductor under another key, the blueprint applied by a person, and the key taken by another: refused.
    for asked in [
        json!({ "blueprint": "std/conductor", "project": "shop", "key": "second", "params": { "project": "shop" } }),
        json!({ "blueprint": "std/conductor", "project": "shop", "key": "conductor", "params": { "project": "shop" } }),
        json!({ "source": COUNTER, "project": "shop", "key": "conductor" }),
    ] {
        let (status, said) = rig.post("/api/apply", asked.clone()).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{asked}: {said}");
        assert!(said["error"]["message"].as_str().unwrap().contains("conductor"), "{said}");
    }
    assert_eq!(conducted(&rig, "shop").await["process"]["id"], shop["process"]["id"]);
}

#[tokio::test]
async fn a_conductor_may_begin_nothing_that_needs_more_than_it_holds() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["board"] })).await;
    conducted(&rig, "shop").await;
    let engine = &rig.node().app.engine;
    // A blueprint that writes rows, applied as a conductor: refused as it is applied.
    let writes = rig.loaded("blueprint: writes\nsteps:\n  run: { do: requests.run }\n").await;
    let mut apply = runner::Apply::new(writes, kernel::Principal::conductor(Some("shop")));
    apply.project = Some("shop".into());
    // Refused where it is applied, or where its step is begun: nothing of it is done.
    let mark = rig.mark();
    let why = match engine.apply(apply).await {
        Err(refused) => refused.message,
        Ok(applied) => {
            let ended = rig
                .event("run.finished", |event| {
                    event.seq > mark && event.source.instance.as_deref() == Some(applied.instance.as_str())
                })
                .await;
            assert_eq!(ended.data["status"], "failed", "{:?}", ended.data);
            ended.data["error"].as_str().unwrap_or_default().to_string()
        }
    };
    assert!(why.contains("may not use `records:write`"), "{why}");
}

#[tokio::test]
async fn what_nothing_live_looks_after_is_taken_up_as_the_daemon_starts_and_said_once() {
    let (mut rig, data) = crate::apart::rig("conducted-taken").await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["board"] })).await;
    let shop = conducted(&rig, "shop").await;
    let board = crate::but_conductors(&shop["looks_after"])[0]["id"].as_str().unwrap().to_string();
    rig.stop().await;
    // As a program from before left it: looked after by nobody.
    for file in [data.join("journal.db"), data.join("journals").join("shop.db")] {
        if file.exists() {
            let connection = journal::copy::Connection::open(&file).unwrap();
            let _ = connection.execute("UPDATE instances SET supervisor = NULL WHERE id = ?1", [&board]);
        }
    }
    let mark = rig.mark();
    rig.start().await;
    let adopted =
        rig.event("process.adopted", |event| event.seq > mark && event.data["process"] == json!(board)).await;
    assert_eq!(adopted.data["conductor"], shop["process"]["id"], "{:?}", adopted.data);
    let again = conducted(&rig, "shop").await;
    assert!(again["looks_after"].as_array().unwrap().iter().any(|one| one["id"] == json!(board)), "{again}");
    // Started again, it is looked after already: nothing more is said.
    let said = rig.count_of("process.adopted").await;
    let mark = rig.mark();
    rig.restart().await;
    let id = shop["process"]["id"].as_str().unwrap().to_string();
    rig.event("run.finished", |event| {
        event.seq > mark
            && event.data["flow"] == "on.started"
            && event.source.instance.as_deref() == Some(id.as_str())
    })
    .await;
    assert_eq!(rig.count_of("process.adopted").await, said);
}

/// Whether the instance `id` is live, as listed.
async fn live(rig: &Rig, id: &str) -> bool {
    let one = rig.read(&format!("/api/processes/{id}")).await;
    matches!(one["instance"]["status"].as_str(), Some("starting" | "active"))
}

#[tokio::test]
async fn a_project_put_in_the_trash_has_its_conductor_stopped_and_nothing_else_and_given_back_has_one_again_that_takes_it_up()
 {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["board"] })).await;
    let shop = conducted(&rig, "shop").await;
    let (conductor, board) = (
        shop["process"]["id"].as_str().unwrap().to_string(),
        crate::but_conductors(&shop["looks_after"])[0]["id"].as_str().unwrap().to_string(),
    );
    let mark = rig.mark();
    let trashed = rig.call(reqwest::Method::DELETE, "/api/projects/shop", Some(&rig.token), None).await.1;
    let trash = trashed["trash"].as_str().unwrap().to_string();
    // Its conductor is stopped as the project goes, as asked; what it looked after goes on, and nothing is said.
    let stopped = rig
        .event("instance.stopped", |event| {
            event.seq > mark && event.source.instance.as_deref() == Some(conductor.as_str())
        })
        .await;
    assert_eq!(stopped.data["why"], "asked", "{:?}", stopped.data);
    assert!(live(&rig, &board).await, "what it looked after runs on");
    let query =
        journal::EventQuery { topics: "channel.message,inbox.*".into(), limit: 1000, ..Default::default() };
    let said: Vec<_> = rig.said(query).await.into_iter().filter(|event| event.seq > mark).collect();
    assert!(said.is_empty(), "{said:?}");

    // Given back: a conductor again, a new one, which takes up what the one stopped looked after.
    let mark = rig.mark();
    rig.send(&format!("/api/trash/{trash}/restore"), json!({})).await;
    let again = conducted(&rig, "shop").await;
    let now = again["process"]["id"].as_str().unwrap().to_string();
    assert_ne!(now, conductor);
    let adopted = rig
        .event("process.adopted", |event| event.seq > mark && event.data["process"] == board.as_str())
        .await;
    assert_eq!(adopted.data["conductor"], now.as_str());
}

/// A project with environments runs what a person applies with none named
/// under none of them only when it says so; its conductor is the daemon's
/// own, and is applied under none, whenever it is applied.
#[tokio::test]
async fn a_project_with_environments_given_back_from_the_trash_has_its_conductor_again() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let first = conducted(&rig, "shop").await["process"]["id"].as_str().unwrap().to_string();
    rig.send("/api/projects/shop/environments", json!({ "name": "prod" })).await;
    let mark = rig.mark();
    let trashed = rig.call(reqwest::Method::DELETE, "/api/projects/shop", Some(&rig.token), None).await.1;
    let trash = trashed["trash"].as_str().unwrap().to_string();
    rig.event("instance.stopped", |event| {
        event.seq > mark && event.source.instance.as_deref() == Some(first.as_str())
    })
    .await;
    rig.send(&format!("/api/trash/{trash}/restore"), json!({})).await;
    let again = conducted(&rig, "shop").await;
    assert_ne!(again["process"]["id"].as_str().unwrap(), first);
    let one = rig.read(&format!("/api/processes/{}", again["process"]["id"].as_str().unwrap())).await;
    assert_eq!(one["instance"]["environment"], "", "{one}");
}

#[tokio::test]
async fn a_project_deleted_for_good_takes_its_conductor_down_with_everything_that_ran_for_it() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["board"] })).await;
    let shop = conducted(&rig, "shop").await;
    let (conductor, board) = (
        shop["process"]["id"].as_str().unwrap().to_string(),
        crate::but_conductors(&shop["looks_after"])[0]["id"].as_str().unwrap().to_string(),
    );
    let trashed = rig.call(reqwest::Method::DELETE, "/api/projects/shop", Some(&rig.token), None).await.1;
    let trash = trashed["trash"].as_str().unwrap().to_string();
    let (status, gone) =
        rig.call(reqwest::Method::DELETE, &format!("/api/trash/{trash}"), Some(&rig.token), None).await;
    assert!(status.is_success(), "{gone}");
    assert!(!live(&rig, &conductor).await && !live(&rig, &board).await);
    let all = rig.read("/api/conductors").await;
    let places: Vec<&str> =
        all["conductors"].as_array().unwrap().iter().map(|one| one["project"].as_str().unwrap()).collect();
    assert_eq!(places, ["@"], "{all}");
}

#[tokio::test]
async fn a_project_made_with_the_daemon_stopped_before_it_was_said_is_given_its_conductor_at_the_next_start()
{
    let (mut rig, data) = crate::apart::rig("conductors-unsaid").await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    conducted(&rig, "shop").await;
    rig.stop().await;
    // As a stop between a project's row and what is said of it leaves it: a project nothing was told of.
    let factory = journal::copy::Connection::open(data.join("journal.db")).unwrap();
    let path = data.join("projects").join("yard").to_string_lossy().to_string();
    std::fs::create_dir_all(&path).unwrap();
    factory
        .execute(
            "INSERT INTO projects (id, name, path, brownfield, created) SELECT 'yard', 'Yard', ?1, 0, created FROM projects WHERE id = 'shop'",
            [&path],
        )
        .unwrap();
    drop(factory);
    rig.start().await;
    let yard = conducted(&rig, "yard").await;
    assert_eq!(yard["actor"], "conductor:yard");
}

/// The factory's conductor reads what it owes first in its first run, and
/// listens only once that run is over: a project made between the two
/// (as one made just as a new factory starts is) was heard by nobody, and had
/// no conductor until the next start. It looks again once it listens.
#[tokio::test]
async fn a_project_made_after_the_factorys_conductor_first_read_what_it_owes_is_given_its_conductor() {
    let (reached, go) = (kernel::Cancel::new(), kernel::Cancel::new());
    let held = (reached.clone(), go.clone());
    let rig = Rig::with("api-conductor-held", |config, _| config.conductor_held = Some(held)).await;
    let rig = Rig::owned(rig).await;
    let read = tokio::time::timeout(crate::PATIENCE, reached.cancelled()).await;
    assert!(read.is_ok(), "the factory's conductor never read what it owes");
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["board"] })).await;
    go.cancel();
    let factorys = conducted(&rig, "@").await["process"]["id"].as_str().unwrap().to_string();
    let made = rig.event("project.created", |event| event.data["project"] == "shop").await;
    let active = rig
        .event("instance.active", |event| event.source.instance.as_deref() == Some(factorys.as_str()))
        .await;
    assert!(made.seq < active.seq, "the project was made before its first run was over");
    let shop = conducted(&rig, "shop").await;
    assert_eq!(shop["actor"], "conductor:shop", "{shop}");
    assert_eq!(shop["process"]["supervisor"].as_str(), Some(factorys.as_str()), "{shop}");
}

/// Conductors a program from before left at 3 are carried to the newest as
/// the daemon starts: the factory's is applied again over its own, and its
/// first steps on the new text apply each project's again.
#[tokio::test]
async fn conductors_left_at_version_three_are_carried_to_the_newest_as_the_daemon_starts() {
    let third = behaviours::conducts::THIRD.to_string();
    let rig = Rig::with("api-conductors-third", |config, _| config.conductor_at = Some(third)).await;
    let mut rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["board"] })).await;
    let mut ids = Vec::new();
    for place in ["@", "shop"] {
        let id = conducted(&rig, place).await["process"]["id"].as_str().unwrap().to_string();
        let one = rig.read(&format!("/api/processes/{id}")).await;
        assert_eq!(one["instance"]["version"], behaviours::conducts::THIRD, "{one}");
        ids.push(id);
    }
    rig.config.conductor_at = None;
    let mark = rig.mark();
    rig.restart().await;
    for id in &ids {
        rig.event("instance.active", |event| {
            event.seq > mark && event.source.instance.as_deref() == Some(id)
        })
        .await;
        let now = rig.read(&format!("/api/processes/{id}")).await;
        assert_eq!(now["instance"]["version"], behaviours::conducts::VERSION, "{now}");
    }
    assert_eq!(conducted(&rig, "shop").await["process"]["id"], ids[1].as_str());
}
