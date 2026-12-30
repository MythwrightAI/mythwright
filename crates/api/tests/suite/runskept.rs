//! Each project's conductor keeps its runs (`std/runs-kept`, card 1041):
//! each night, at the time of day its `runs` settings say, in their zone,
//! the runs that ended before the days the project keeps them whole are
//! packed into its archive, and nothing else; `runs.pack` is that
//! process's alone; the first pack of a factory is told once in its
//! owner's inbox; and a project's own span, said in its settings file, is
//! the one it is packed by.

use std::sync::Arc;
use std::time::Duration;

use kernel::ManualClock;
use reqwest::Method;
use serde_json::{Value, json};

use crate::Rig;

const HOUR: Duration = Duration::from_secs(3600);
/// 2026-01-01T00:00:00Z, where a `ManualClock` starts.
const START: i64 = 1_767_225_600_000;
const HOUR_MS: i64 = 3_600_000;

/// A step that prints, in `project`.
fn work(project: &str) -> Value {
    let source = format!(
        "blueprint: work\npermissions: [shell]\nsteps:\n  say:\n    do: shell\n    with: {{ cmd: {} }}\n",
        crate::standin::cmd(&["say", "it was done"])
    );
    json!({ "source": source, "project": project, "wait": true })
}

/// A factory of its own on a clock the test moves, from the start of 2026, with its owner signed in.
async fn clocked(label: &str) -> (Rig, ManualClock) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::owned(Rig::with(label, move |config, _| config.clock = Some(Arc::new(moved))).await).await;
    (rig, clock)
}

/// The run `work` began in `project`, once it ended well.
async fn worked(rig: &Rig, project: &str) -> String {
    let applied = rig.send("/api/apply", work(project)).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let instance = applied["instance"].as_str().unwrap();
    rig.read(&format!("/api/runs?instance={instance}")).await["runs"][0]["id"].as_str().unwrap().to_string()
}

/// The process that keeps `project`'s runs, once its conductor has started it.
pub(crate) async fn keeper(rig: &Rig, project: &str) -> Value {
    let mut follow = rig.follow_after(0, "instance.started,instance.active,run.finished");
    let found = tokio::time::timeout(crate::PATIENCE, async {
        loop {
            let (_, said) = rig.get(&format!("/api/conductors/{project}")).await;
            let kept = said["looks_after"].as_array().into_iter().flatten().find(|one| {
                one["blueprint"].as_str().is_some_and(|name| name.starts_with("std/runs-kept"))
                    && one["key"] == "runs-kept"
            });
            if let Some(kept) = kept {
                return kept.clone();
            }
            follow.next().await.unwrap();
        }
    });
    match found.await {
        Ok(found) => found,
        Err(_) => {
            let said = rig.read(&format!("/api/conductors/{project}")).await;
            let id = said["process"]["id"].as_str().unwrap_or_default().to_string();
            let runs = rig.read(&format!("/api/runs?instance={id}")).await;
            let mut steps = Vec::new();
            for run in runs["runs"].as_array().into_iter().flatten() {
                steps.push(
                    rig.read(&format!("/api/runs/{}", run["id"].as_str().unwrap())).await["steps"].clone(),
                );
            }
            panic!("{project}'s conductor started nothing that keeps its runs: {said}\n{steps:?}")
        }
    }
}

/// Waits until the process that keeps `project`'s runs listens for its night at `at`: what its handler keeps of
/// when it last fired names that time, and it sleeps from there.
pub(crate) async fn listening(rig: &Rig, clock: &ManualClock, project: &str, at: &str) {
    let id = keeper(rig, project).await["id"].as_str().unwrap().to_string();
    let memory = format!("{id}/night");
    let factory = rig.node().app.journal.clone();
    let journals = [factory.clone(), factory.of(Some(project))];
    let waited = tokio::time::timeout(crate::PATIENCE, async {
        loop {
            let started = clock.sleep_count();
            for journal in &journals {
                if journal
                    .kv_get(runs::beside::AT, &memory)
                    .await
                    .unwrap()
                    .is_some_and(|kept| kept["at"] == at)
                {
                    return;
                }
            }
            clock.sleeps_started(started + 1).await;
        }
    });
    waited.await.unwrap_or_else(|_| panic!("{project}'s runs are not kept at {at}"));
}

/// What `project`'s next night after `mark` packed, once the run that packed it is over and went well. The packing is
/// said while that run still has runs to delete and rows to let go, and it has no outputs before its end. Its end is
/// looked for from what it said on, and by its own id: the run of the night before may end after `mark` too.
async fn night(rig: &Rig, project: &str, mark: u64) -> Value {
    let kept = rig.event("runs.kept", |event| event.seq > mark && event.data["project"] == project).await;
    let run = kept.source.run.as_deref().expect("a night's packing says which run it is of");
    let ended = rig
        .event("run.finished", |event| event.seq > kept.seq && event.source.run.as_deref() == Some(run))
        .await;
    assert_eq!(ended.data["status"], "ok", "{}", ended.data);
    kept.data.clone()
}

/// `project`'s runs that ended, each with when and whether it is packed.
async fn ended(rig: &Rig, project: &str) -> Vec<(String, i64, bool)> {
    let listed = rig.read(&format!("/api/runs?project={project}&limit=500")).await;
    let mut ended = Vec::new();
    for run in listed["runs"].as_array().unwrap() {
        let Some(finished) = run["finished"].as_i64() else { continue };
        let id = run["id"].as_str().unwrap().to_string();
        let packed = rig.read(&format!("/api/runs/{id}")).await.get("archived").is_some();
        ended.push((id, finished, packed));
    }
    ended
}

/// Applies `project`'s `runs` settings file, written as a person would.
pub(crate) async fn said_in_its_file(rig: &Rig, project: &str, cells: &str) -> Value {
    let text = format!(
        "kind = \"runs\"\nname = \"{project}\"\n\n[[runs-kept]]\ntitle = \"{}\"\n{cells}\n",
        typed::runs_kept::ROW
    );
    let path = format!("/api/projects/{project}/settings/runs/apply");
    rig.send(&path, json!({ "text": text, "over": true })).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_conductors_nightly_run_packs_what_is_past_its_days_in_its_zone_and_nothing_else() {
    let (rig, clock) = clocked("api-runskept-zone").await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/projects", json!({ "name": "Yard", "set_up": false })).await;
    // Shop keeps its runs whole for a day of New York's, and packs at three there; the yard as the factory says.
    let at = "03:00 America/New_York";
    said_in_its_file(&rig, "shop", &format!("whole_days = 1\nat = \"{at}\"")).await;
    listening(&rig, &clock, "shop", at).await;
    keeper(&rig, "yard").await;

    // A run that ended just after midnight UTC, which is the evening before in New York; one six hours on.
    let before = worked(&rig, "shop").await;
    let yards = worked(&rig, "yard").await;
    clock.advance(6 * HOUR);
    let after = worked(&rig, "shop").await;

    // Three in New York on the first: nothing has ended a whole day of its before that.
    let mark = rig.mark();
    clock.advance(3 * HOUR);
    let first = night(&rig, "shop", mark).await;
    assert_eq!((first["runs"].as_u64(), first["days"].as_u64()), (Some(0), Some(1)), "{first}");

    // Three in New York on the second: what ended before its first began is packed, by its days.
    let mark = rig.mark();
    clock.advance(24 * HOUR);
    let second = night(&rig, "shop", mark).await;
    let cut = START + 5 * HOUR_MS;
    assert_eq!(
        second["cut"].as_i64(),
        Some(cut),
        "the first of January began at five UTC in New York: {second}"
    );
    assert!(second["runs"].as_u64().unwrap() >= 1, "{second}");
    let shops = ended(&rig, "shop").await;
    for (id, finished, packed) in &shops {
        assert_eq!(*packed, *finished < cut, "{id} ended at {finished}, the cut {cut}");
    }
    let packed = rig.read(&format!("/api/runs/{before}")).await;
    assert_eq!(packed["archived"]["day"], "2025-12-31", "its day in New York: {packed}");
    assert!(rig.read(&format!("/api/runs/{after}")).await.get("archived").is_none());
    assert!(shops.iter().any(|(id, ..)| *id == after));
    // The yard keeps its runs 90 days, and nothing of it is packed.
    assert!(ended(&rig, "yard").await.iter().all(|(_, _, packed)| !packed));
    assert!(rig.read(&format!("/api/runs/{yards}")).await.get("archived").is_none());

    // Its process is the shop's conductor's, and says what each night packed.
    let shop = crate::conductors::conducted(&rig, "shop").await;
    let kept = keeper(&rig, "shop").await;
    assert_eq!(kept["supervisor"], shop["process"]["id"], "{kept}");
    let runs = rig.read(&format!("/api/runs?instance={}", kept["id"].as_str().unwrap())).await;
    let said: Vec<&Value> = runs["runs"].as_array().unwrap().iter().map(|run| &run["outputs"]).collect();
    assert!(said.iter().any(|said| said["runs"] == second["runs"]), "{runs}");
}

#[tokio::test]
async fn runs_pack_is_refused_to_a_person_an_agent_and_another_blueprint() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    keeper(&rig, "shop").await;
    let packs = "blueprint: packs\nsteps:\n  packed: { do: runs.pack, with: { at: \"03:00 UTC\" } }\n";
    let refused = "only the process that keeps the runs of `shop`";

    // The owner's own blueprint.
    let asked = json!({ "source": packs, "project": "shop", "wait": true });
    let applied = rig.send("/api/apply", asked.clone()).await;
    assert_eq!(applied["finished"]["status"], "failed", "{applied}");
    assert!(applied["finished"]["steps"][0]["error"].as_str().unwrap().contains(refused), "{applied}");

    // An agent's, that may apply.
    rig.send("/api/channels", json!({ "name": "general" })).await;
    rig.send("/api/channels/general/agents", json!({ "name": "runner", "scopes": ["blueprints"] })).await;
    let token = std::fs::read_to_string(rig.dir.join("data/slots/runner/token")).unwrap();
    let (status, applied) = rig.call(Method::POST, "/api/apply", Some(token.trim()), Some(asked)).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{applied}");
    assert_eq!(applied["finished"]["status"], "failed", "{applied}");
    assert!(applied["finished"]["steps"][0]["error"].as_str().unwrap().contains(refused), "{applied}");

    // `std/runs-kept` itself, applied by anybody but the conductor; and another blueprint under its key.
    let itself = json!({ "blueprint": "std/runs-kept", "project": "shop", "key": "mine",
                         "params": { "project": "shop", "at": "03:00 UTC" } });
    let (status, said) = rig.post("/api/apply", itself).await;
    assert!(status.is_client_error(), "{said}");
    assert!(said.to_string().contains("is applied only by each project's conductor"), "{said}");
    let (status, said) =
        rig.post("/api/apply", json!({ "source": packs, "project": "shop", "key": "runs-kept" })).await;
    assert!(status.is_client_error(), "{said}");
    assert!(said.to_string().contains("is kept for what keeps each project's runs"), "{said}");
    assert_eq!(rig.count_of("runs.kept").await, 0);
    assert_eq!(rig.count_of("runs.packed").await, 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_first_pack_of_a_factory_is_told_once_in_its_owners_inbox() {
    let (rig, clock) = clocked("api-runskept-told").await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let said = rig.send("/api/projects/shop/runs-whole", json!({ "days": 1 })).await;
    assert_eq!((said["own"].as_u64(), said["days"].as_u64()), (Some(1), Some(1)), "{said}");
    listening(&rig, &clock, "shop", "03:00 UTC").await;
    worked(&rig, "shop").await;

    let told = |inbox: &Value| -> Vec<Value> {
        let lines = inbox["lines"].as_array().unwrap().iter();
        lines.filter(|line| line["about"] == "runs-kept").cloned().collect()
    };
    let mut packed = 0;
    for nights in 1..=3 {
        let mark = rig.mark();
        clock.advance(24 * HOUR + HOUR * u32::from(nights == 1) * 3);
        packed += night(&rig, "shop", mark).await["runs"].as_u64().unwrap();
        worked(&rig, "shop").await;
    }
    assert!(packed >= 2, "{packed}");
    let lines = told(&rig.read("/api/inbox?all=true").await);
    assert_eq!(lines.len(), 1, "{lines:?}");
    let line = lines[0].to_string();
    for words in ["were packed", "the first this factory has packed", "repack", "--runs-whole always"] {
        assert!(line.contains(words), "`{words}` in {line}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_projects_own_span_in_its_settings_file_is_applied_and_honoured() {
    let (rig, clock) = clocked("api-runskept-span").await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/projects", json!({ "name": "Yard", "set_up": false })).await;
    keeper(&rig, "yard").await;
    let applied = said_in_its_file(&rig, "shop", "whole_days = 2").await;
    assert!(applied.get("error").is_none(), "{applied}");
    let said = rig.read("/api/projects/shop/runs-whole").await;
    assert_eq!(
        (said["own"].as_u64(), said["days"].as_u64(), said["factory"].as_u64()),
        (Some(2), Some(2), Some(90))
    );
    let shown = rig.read("/api/projects/shop/settings/runs").await;
    assert!(shown["text"].as_str().unwrap().contains("whole_days = 2"), "{shown}");
    // What the model refuses, the file is refused for, and nothing of it is written.
    let text = format!(
        "kind = \"runs\"\nname = \"shop\"\n\n[[runs-kept]]\ntitle = \"{}\"\nwhole_days = 0\nat = \"03:00\"\n",
        typed::runs_kept::ROW
    );
    let (status, refused) =
        rig.post("/api/projects/shop/settings/runs/apply", json!({ "text": text, "over": true })).await;
    assert!(status.is_client_error(), "{refused}");
    assert!(refused.to_string().contains("says no zone"), "{refused}");
    assert_eq!(rig.read("/api/projects/shop/runs-whole").await["days"], 2);
    listening(&rig, &clock, "shop", "03:00 UTC").await;

    let old = worked(&rig, "shop").await;
    let yards = worked(&rig, "yard").await;
    let mark = rig.mark();
    clock.advance(30 * HOUR);
    assert_eq!(
        night(&rig, "shop", mark).await["runs"],
        0,
        "nothing has ended two whole days before the second"
    );
    let young = worked(&rig, "shop").await;
    // At three on the fourth, two whole days are kept: what ended on the first is packed, the second's is not.
    let mark = rig.mark();
    clock.advance(45 * HOUR);
    let packed = night(&rig, "shop", mark).await;
    assert_eq!(packed["days"], 2, "{packed}");
    assert_eq!(packed["cut"].as_i64(), Some(START + 24 * HOUR_MS), "{packed}");
    assert!(rig.read(&format!("/api/runs/{old}")).await.get("archived").is_some());
    assert!(rig.read(&format!("/api/runs/{young}")).await.get("archived").is_none());
    // The factory's span, 90 days, holds the yard's.
    assert!(rig.read(&format!("/api/runs/{yards}")).await.get("archived").is_none());
}

/// What the night of the process `keeper` that ended after `mark` deleted: its run's outputs.
async fn deleted(rig: &Rig, keeper: &str, mark: u64) -> Value {
    let own = keeper.to_string();
    let ended = rig
        .event("run.finished", |event| {
            event.seq > mark && event.source.instance.as_deref() == Some(own.as_str())
        })
        .await;
    let run = rig.read(&format!("/api/runs/{}", ended.source.run.as_deref().unwrap())).await;
    run["outputs"]["deleted"].clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_first_night_with_runs_due_tells_the_owner_and_deletes_none_for_fourteen_days() {
    let (rig, clock) = clocked("api-runskept-deleted").await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let applied =
        said_in_its_file(&rig, "shop", "whole_days = 1\ndeleted_days = 2\nat = \"03:00 UTC\"").await;
    assert!(applied.get("error").is_none(), "{applied}");
    listening(&rig, &clock, "shop", "03:00 UTC").await;
    let id = keeper(&rig, "shop").await["id"].as_str().unwrap().to_string();
    let instance = crate::runsdeleted::poking(&rig).await;
    let (one, two) =
        (crate::runsdeleted::poke(&rig, &instance).await, crate::runsdeleted::poke(&rig, &instance).await);
    let told = |inbox: &Value| -> Vec<String> {
        let lines = inbox["lines"].as_array().unwrap().iter();
        lines
            .filter(|line| line["about"] == "runs-kept")
            .map(Value::to_string)
            .filter(|line| line.contains("deleted"))
            .collect()
    };

    // The first, second and third nights: nothing is two days old; on the third its runs are packed.
    for at in 1..=3 {
        let mark = rig.mark();
        clock.advance(if at == 1 { 3 * HOUR } else { 24 * HOUR });
        let night = deleted(&rig, &id, mark).await;
        assert_eq!(night["runs"], 0, "night {at}: {night}");
        assert!(night.get("deleting_from").is_none_or(Value::is_null), "night {at}: {night}");
    }
    assert!(rig.read(&format!("/api/runs/{one}")).await.get("archived").is_some());
    assert!(told(&rig.read("/api/inbox?all=true").await).is_empty());

    // The fourth finds them due: it says from which day, fourteen on, and deletes none.
    let mark = rig.mark();
    clock.advance(24 * HOUR);
    let fourth = deleted(&rig, &id, mark).await;
    let from = START + 3 * 24 * HOUR_MS + 3 * HOUR_MS + 14 * 24 * HOUR_MS;
    assert_eq!(
        (fourth["runs"].as_u64(), fourth["deleting_from"].as_i64()),
        (Some(0), Some(from)),
        "{fourth}"
    );
    let lines = told(&rig.read("/api/inbox?all=true").await);
    assert_eq!(lines.len(), 1, "{lines:?}");
    for words in ["2026-01-18", "more than 2 days ago", "--runs-deleted never", "shop"] {
        assert!(lines[0].contains(words), "`{words}` in {}", lines[0]);
    }
    assert_eq!(rig.read("/api/system/logs").await["deleting_from"].as_i64(), Some(from));
    for _ in 0..13 {
        let mark = rig.mark();
        clock.advance(24 * HOUR);
        assert_eq!(deleted(&rig, &id, mark).await["runs"], 0);
        assert!(rig.read(&format!("/api/runs/{two}")).await.get("archived").is_some());
    }

    // That day they go, into the Trash, the process's latest main run held; it is told once.
    let mark = rig.mark();
    clock.advance(24 * HOUR);
    let gone = deleted(&rig, &id, mark).await;
    assert!(gone["runs"].as_u64().unwrap() >= 2 && gone["held"].as_u64().unwrap() >= 1, "{gone}");
    for run in [&one, &two] {
        let (status, _) = rig.get(&format!("/api/runs/{run}")).await;
        assert_eq!(status, reqwest::StatusCode::NOT_FOUND, "{run}");
    }
    let main = rig.read(&format!("/api/runs?instance={instance}&limit=10")).await;
    assert!(main["runs"].as_array().unwrap().iter().any(|run| run["flow"] == "main"), "{main}");
    let trash = rig.read("/api/trash").await;
    assert!(
        trash["trash"]
            .as_array()
            .unwrap()
            .iter()
            .any(|one| one["kind"] == "runs" && one["project"] == "shop"),
        "{trash}"
    );
    assert_eq!(told(&rig.read("/api/inbox?all=true").await).len(), 2);
}

#[tokio::test]
async fn what_keeps_a_projects_runs_applied_for_a_conductor_stopped_as_it_asked_is_stopped_again() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let kept = keeper(&rig, "shop").await;
    let conductor = rig.read("/api/conductors/shop").await["process"]["id"].as_str().unwrap().to_string();
    // Its conductor at rest, which keeps its runs once more as it listens.
    let listened = conductor.clone();
    rig.event("run.finished", move |event| {
        event.source.instance.as_deref() == Some(listened.as_str()) && event.data["flow"] == "on.listening"
    })
    .await;
    let (engine, conducting) = (&rig.node().app.engine, &rig.node().app.conducting);
    // As its project goes to the Trash: what keeps its runs is stopped, and its conductor, with a run of it that was
    // keeping them under way and done to its end after both.
    engine.stop(kept["id"].as_str().unwrap()).await.unwrap();
    engine.stop(&conductor).await.unwrap();
    let refused = conducting::kept::keep(engine, conducting, Some("shop"), &conductor).await.unwrap_err();
    assert!(refused.message.contains("are kept by nothing"), "{}", refused.message);
    assert!(conducting::kept::of(engine, Some("shop")).await.unwrap().is_none());
}

/// The race ArgoFab's factory check met one run in five (card 1378): what runs at the top of a project was listed
/// and stopped, one by one, and the project then forgotten; but a run of its conductor under way between the list
/// and the stop applied what keeps its runs again, which nothing listed, nothing stopped and nothing looked for once
/// the project went, since its conductor was stopped already. Played here in that order, without the wait.
#[tokio::test]
async fn what_keeps_a_projects_runs_applied_as_its_conductor_is_stopped_by_hand_goes_as_the_project_is_forgotten()
 {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let kept = keeper(&rig, "shop").await;
    let conductor = rig.read("/api/conductors/shop").await["process"]["id"].as_str().unwrap().to_string();
    // Its conductor at rest, which keeps its runs once more as it listens.
    let listened = conductor.clone();
    rig.event("run.finished", move |event| {
        event.source.instance.as_deref() == Some(listened.as_str()) && event.data["flow"] == "on.listening"
    })
    .await;
    let (engine, conducting) = (&rig.node().app.engine, &rig.node().app.conducting);
    // What is listed at the top of the project, as whoever forgets it lists it: its conductor and its keeper.
    let listed = rig.read("/api/processes?project=shop&roots=true&live=true").await["instances"].clone();
    let listed: Vec<String> =
        listed.as_array().unwrap().iter().map(|one| one["id"].as_str().unwrap().to_string()).collect();
    assert!(listed.contains(&conductor) && listed.iter().any(|one| one == kept["id"].as_str().unwrap()));
    // The keeper is stopped first, and its conductor's run, under way, keeps the runs again before it is stopped.
    engine.stop(kept["id"].as_str().unwrap()).await.unwrap();
    let again = conducting::kept::keep(engine, conducting, Some("shop"), &conductor).await.unwrap();
    assert!(again.created);
    for one in &listed {
        rig.send(&format!("/api/processes/{one}/stop"), json!({})).await;
    }
    let (status, forgot) = rig.call(Method::DELETE, "/api/projects/shop", Some(&rig.token), None).await;
    assert!(status.is_success(), "{forgot}");
    // Once the forgetting is answered, nothing runs for it: not after the factory's conductor hears it went.
    let left = rig.read("/api/processes?project=shop&roots=true&live=true").await["instances"].clone();
    assert_eq!(left, json!([]), "nothing runs for a project forgotten");
    assert!(conducting::kept::of(engine, Some("shop")).await.unwrap().is_none());
}

/// Nothing keeps the runs of a project in the Trash, nor conducts it: whatever asks after it went, a run under way
/// or the factory's own conductor, is refused, and nothing it made is left running.
#[tokio::test]
async fn nothing_keeps_the_runs_of_a_project_in_the_trash_or_conducts_it() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    keeper(&rig, "shop").await;
    let (status, forgot) = rig.call(Method::DELETE, "/api/projects/shop", Some(&rig.token), None).await;
    assert!(status.is_success() && forgot["trash"].is_string(), "{forgot}");
    let (engine, conducting) = (&rig.node().app.engine, &rig.node().app.conducting);
    let factorys = rig.read("/api/conductors/@").await["process"]["id"].as_str().unwrap().to_string();
    let refused = conducting::kept::keep(engine, conducting, Some("shop"), &factorys).await.unwrap_err();
    assert!(refused.message.contains("in the Trash or gone"), "{}", refused.message);
    let refused = conducting::actions::ensure(engine, conducting, "shop", &factorys).await.unwrap_err();
    assert!(refused.message.contains("no project `shop`"), "{}", refused.message);
    let left = rig.read("/api/processes?project=shop&roots=true&live=true").await["instances"].clone();
    assert_eq!(left, json!([]), "nothing runs for a project in the Trash");
    assert!(conducting::kept::of(engine, Some("shop")).await.unwrap().is_none());
    assert!(
        conducting::answer::live(engine)
            .await
            .unwrap()
            .iter()
            .all(|one| one.project.as_deref() != Some("shop"))
    );
}
