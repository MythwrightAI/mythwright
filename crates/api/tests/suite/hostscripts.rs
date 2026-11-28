//! The behaviours that ship written as JavaScript (`behaviours/std/`):
//! each loads, its cases hold, and the bare name of the text it stands in
//! for finds it, while the text stays reachable by its own version until
//! texts go.

use serde_json::{Value, json};

use crate::Rig;

/// What the factory says of the instance `id`.
async fn instance(rig: &Rig, id: &str) -> Value {
    let instances = rig.read("/api/instances?limit=500").await;
    instances["instances"].as_array().unwrap().iter().find(|one| one["id"] == id).cloned().unwrap()
}

#[test]
fn every_behaviour_that_ships_as_javascript_loads_and_holds_its_cases() {
    use behaviour::Loads;
    let loads = modules::Loader::new();
    for (name, text) in behaviours::SCRIPTS {
        let loaded = loads.load(behaviour::Kind::Script, text).unwrap_or_else(|why| panic!("{name}: {why}"));
        let meta = loaded.meta();
        assert_eq!(meta.name, *name);
        assert!(
            meta.version.parse::<u64>().is_ok(),
            "{name} says a version that is a number: {}",
            meta.version
        );
        assert!(!meta.cases.is_empty(), "{name} carries its cases");
    }
}

#[test]
fn a_version_a_script_shipped_at_before_is_found_still_and_answered_by_what_ships_now() {
    use behaviour::Behaviours;
    let scripts = modules::Scripts::new(behaviours::SCRIPTS, std::sync::Arc::new(modules::Loader::new()))
        .was(behaviours::WAS);
    for (name, version) in behaviours::WAS {
        let now = scripts.find(name, None).unwrap();
        let was = scripts.find(name, Some(version)).unwrap_or_else(|why| panic!("{name}@{version}: {why}"));
        assert_eq!(was.meta().named(), format!("{name}@{version}"));
        assert_ne!(now.meta().version, *version, "{name}");
        for case in &now.meta().cases {
            assert_eq!(was.next(&case.view).unwrap(), case.answer, "{name}@{version}: {}", case.name);
        }
    }
    // A version it never shipped at is not one: the text's is found by it.
    assert!(scripts.find("std/pipeline", Some("4")).is_err());
}

#[tokio::test]
async fn the_bare_name_of_a_text_a_script_stands_in_for_finds_the_script() {
    let rig = Rig::new().await;
    let applied = rig
        .send(
            "/api/apply",
            json!({ "blueprint": "std/profile", "params": { "vars": { "a": 1 } }, "wait": true }),
        )
        .await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    assert_eq!(applied["finished"]["outputs"]["set"], json!(["a"]), "{applied}");
    let one = instance(&rig, applied["instance"].as_str().unwrap()).await;
    assert_eq!(one["blueprint"], "std/profile@2", "{one}");
    assert_eq!(one["key"], "std/profile", "an instance of it is keyed as the text's was: {one}");

    // The text is the version before, by its number.
    let applied = rig
        .send(
            "/api/apply",
            json!({ "blueprint": "std/profile@1", "params": { "vars": { "b": 2 } }, "wait": true }),
        )
        .await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let one = instance(&rig, applied["instance"].as_str().unwrap()).await;
    assert_eq!(one["blueprint"], "std/profile", "{one}");
}

/// What one instance and everything below it came to: how many runs and
/// steps, how many events said by it, and what it said beside the
/// runner's own words (`instance.*`, `run.*`, `step.*`), in order.
#[derive(Debug)]
pub(crate) struct Tally {
    pub runs: usize,
    pub steps: usize,
    pub events: usize,
    pub said: Vec<(String, Value)>,
}

/// The instance `root`, and what is below it, tallied.
pub(crate) async fn tally(rig: &Rig, root: &str, fields: &[&str]) -> Tally {
    let instances = rig.read("/api/instances?limit=5000").await;
    let instances = instances["instances"].as_array().unwrap();
    let mut tree = vec![root.to_string()];
    loop {
        let more: Vec<String> = instances
            .iter()
            .filter(|one| one["parent"].as_str().is_some_and(|parent| tree.iter().any(|id| id == parent)))
            .filter_map(|one| one["id"].as_str().map(str::to_string))
            .filter(|id| !tree.contains(id))
            .collect();
        if more.is_empty() {
            break;
        }
        tree.extend(more);
    }
    let (mut runs, mut steps) = (0, 0);
    for instance in &tree {
        let listed = rig.read(&format!("/api/runs?instance={instance}")).await;
        for run in listed["runs"].as_array().unwrap() {
            runs += 1;
            let whole = rig.read(&format!("/api/runs/{}", run["id"].as_str().unwrap())).await;
            steps += whole["steps"].as_array().map_or(0, Vec::len);
        }
    }
    let everything = journal::EventQuery { limit: 1_000_000, ..Default::default() };
    let ours: Vec<kernel::Event> = rig
        .said(everything)
        .await
        .into_iter()
        .filter(|event| event.source.instance.as_deref().is_some_and(|one| tree.iter().any(|id| id == one)))
        .collect();
    let runner = ["instance.", "run.", "step.", "behaviour."];
    let said = ours
        .iter()
        .filter(|event| !runner.iter().any(|word| event.topic.starts_with(word)))
        .map(|event| {
            let kept: serde_json::Map<String, Value> = fields
                .iter()
                .filter_map(|field| event.data.get(*field).map(|value| (field.to_string(), value.clone())))
                .collect();
            (event.topic.clone(), Value::Object(kept))
        })
        .collect();
    Tally { runs, steps, events: ours.len(), said }
}

/// Applies `blueprint` with `params` as the owner and waits for it.
pub(crate) async fn applied(rig: &Rig, blueprint: &str, params: Value) -> Value {
    rig.send("/api/apply", json!({ "blueprint": blueprint, "params": params, "wait": true, "force": true }))
        .await
}

#[tokio::test]
async fn a_rolling_update_that_ships_as_javascript_comes_to_what_its_blueprint_came_to() {
    let rig = Rig::new().await;
    let ok = crate::standin::line(&["say", "rolled"]);
    let fails = crate::standin::line(&["err", "the disk is full", "exit", "28"]);
    let mut figures = Vec::new();
    for (way, name) in [("text", "std/rolling@2"), ("behaviour", "std/rolling")] {
        let went = applied(&rig, name, json!({ "devices": ["local"], "run": ok, "check": ok })).await;
        assert_eq!(went["finished"]["status"], "ok", "{way}: {went}");
        assert_eq!(went["finished"]["outputs"]["devices"], 1, "{way}: {went}");
        let whole = tally(&rig, went["instance"].as_str().unwrap(), &[]).await;
        // The first is the canary: where it fails, the run fails saying why,
        // and the second (a device nobody has) is never reached.
        let stopped = applied(&rig, name, json!({ "devices": ["local", "nowhere"], "run": fails })).await;
        assert_eq!(stopped["finished"]["status"], "failed", "{way}: {stopped}");
        let error = stopped["finished"]["error"].as_str().unwrap_or_default().to_string();
        assert!(error.contains("exited with code 28: the disk is full"), "{way}: {error}");
        assert!(!error.contains("nowhere"), "{way}: {error}");
        let failed = tally(&rig, stopped["instance"].as_str().unwrap(), &[]).await;
        figures.push((way, whole, failed));
    }
    let (text, behaviour) = (&figures[0], &figures[1]);
    eprintln!("rolling, text: {:?} / {:?}", text.1, text.2);
    eprintln!("rolling, behaviour: {:?} / {:?}", behaviour.1, behaviour.2);
    assert_eq!(text.1.said, behaviour.1.said);
    assert_eq!(text.2.said, behaviour.2.said);
    assert!(behaviour.1.runs <= text.1.runs && behaviour.1.events <= text.1.events, "{figures:?}");
    assert!(behaviour.1.steps <= text.1.steps, "{figures:?}");
}

/// What hosts a service with a feed of its log attached.
const LOGGED: &str = "\
blueprint: logged
permissions: [fleet, blueprints]
params:
  program: { type: string }
uses:
  logs: std/log-feed
steps:
  host:
    call: std/slot
    as: slot
    with:
      name: said
      expose: false
      service: { cmd: [\"${params.program}\", say, \"a line of its log\", idle], restart: never }
";

/// Unix's alone: the feed follows a file with the system's `tail`.
#[cfg(unix)]
#[tokio::test]
async fn a_log_feed_that_ships_as_javascript_follows_each_service_the_instance_it_is_attached_to_starts() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop" })).await;
    let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
    let asked = json!({
        "source": LOGGED, "project": "shop", "params": { "program": crate::STANDIN }, "wait": true,
    });
    let applied = rig.send("/api/apply", asked).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    // The feed is a slot of its own, and what the service says arrives in its file.
    rig.event("service.healthy", |event| event.data["service"] == "said-g1-feed-g1").await;
    let instances = rig.read("/api/instances?limit=100").await;
    let attached =
        instances["instances"].as_array().unwrap().iter().any(|one| one["blueprint"] == "std/log-feed@3");
    assert!(attached, "what is attached is the behaviour: {instances}");
    let log = dir.join("said-g1.feed.log");
    crate::soon("the feed to have the service's line", async {
        while !std::fs::read_to_string(&log).unwrap_or_default().contains("a line of its log") {
            tokio::task::yield_now().await;
        }
    })
    .await;
    // Stopped, what it hosted is stopped with it, the feed too.
    let _ =
        rig.post(&format!("/api/instances/{}/stop", applied["instance"].as_str().unwrap()), json!({})).await;
    rig.event("service.stopped", |event| event.data["service"] == "said-g1-feed-g1").await;
}
