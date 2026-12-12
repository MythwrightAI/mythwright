//! The behaviours that ship written as JavaScript (`behaviours/std/`):
//! each loads, its cases hold, and the bare name of the text it stands in
//! for finds it, while the text stays reachable by its own version until
//! texts go.

#[cfg(unix)]
use serde_json::json;

#[cfg(unix)]
use crate::Rig;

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

/// What hosts a service with a feed of its log attached.
#[cfg(unix)]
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
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
    let asked = json!({
        "source": LOGGED, "project": "shop", "params": { "program": crate::STANDIN }, "wait": true,
    });
    let applied = rig.send("/api/apply", asked).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    // The feed is a slot of its own, and what the service says arrives in its file.
    rig.event("service.healthy", |event| event.data["service"] == "said-g1-feed-g1").await;
    let instances = rig.read("/api/processes?limit=100").await;
    let attached =
        instances["instances"].as_array().unwrap().iter().any(|one| one["blueprint"] == "std/log-feed@4");
    assert!(attached, "what is attached is the blueprint: {instances}");
    let log = dir.join("said-g1.feed.log");
    crate::soon("the feed to have the service's line", async {
        while !std::fs::read_to_string(&log).unwrap_or_default().contains("a line of its log") {
            tokio::task::yield_now().await;
        }
    })
    .await;
    // Stopped, what it hosted is stopped with it, the feed too.
    let _ =
        rig.post(&format!("/api/processes/{}/stop", applied["instance"].as_str().unwrap()), json!({})).await;
    rig.event("service.stopped", |event| event.data["service"] == "said-g1-feed-g1").await;
}

/// A feed hears a service start only once it listens, and what it is
/// attached to may have started one before that: here, a feed attached to
/// an instance whose service is up already. It follows that one all the
/// same, as it looks once it listens (`std/log-feed` 4).
#[cfg(unix)]
#[tokio::test]
async fn a_log_feed_attached_after_its_instance_started_a_service_follows_that_service() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
    let bare = LOGGED.replace("uses:\n  logs: std/log-feed\n", "");
    assert_ne!(bare, LOGGED);
    for source in [bare.as_str(), LOGGED] {
        let asked = json!({
            "source": source, "project": "shop", "params": { "program": crate::STANDIN }, "wait": true,
        });
        let applied = rig.send("/api/apply", asked).await;
        assert_eq!(applied["finished"]["status"], "ok", "{applied}");
        // The service is up before anything is attached to follow it.
        rig.event("service.healthy", |event| event.data["service"] == "said-g1").await;
    }
    rig.event("service.healthy", |event| event.data["service"] == "said-g1-feed-g1").await;
    let log = dir.join("said-g1.feed.log");
    crate::soon("the feed to have the service's line", async {
        while !std::fs::read_to_string(&log).unwrap_or_default().contains("a line of its log") {
            tokio::task::yield_now().await;
        }
    })
    .await;
    let started = rig.count_of("service.started").await;
    assert_eq!(started, 2, "the service once and its feed once");
}
