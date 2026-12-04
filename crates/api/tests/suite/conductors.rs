//! The conductors: one for the factory, applied as the daemon starts, and
//! one for each project, applied by the factory's, each looking after what
//! is applied at the top of its place from the write that makes it, and
//! taking up what was made before it was there. And what is kept for them
//! alone: their key, their blueprint and their actions.

use reqwest::StatusCode;
use serde_json::{Value, json};

use crate::Rig;
use crate::apart::COUNTER;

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
async fn what_is_applied_at_the_top_once_a_conductor_is_there_is_looked_after_from_the_write_that_makes_it() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["board"] })).await;
    let shop = conducted(&rig, "shop").await;
    let mark = rig.mark();
    let applied = rig.send("/api/apply", json!({ "source": COUNTER, "project": "shop", "wait": true })).await;
    let id = applied["instance"].as_str().unwrap();
    let one = rig.read(&format!("/api/instances/{id}")).await;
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
    let some = shop["looks_after"][0]["id"].as_str().unwrap().to_string();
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
    let one = rig.read(&format!("/api/instances/{some}")).await;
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
    let mut apply = conductor::Apply::new(writes, kernel::Principal::conductor(Some("shop")));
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
    let board = shop["looks_after"][0]["id"].as_str().unwrap().to_string();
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
