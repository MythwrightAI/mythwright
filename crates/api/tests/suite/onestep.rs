//! Packages installed together as one step (card 1353): two that each need
//! the other's new version, which neither door could take one at a time,
//! taken together; a set with a need still unmet refused whole, every need
//! said, nothing changed; and a step cut off anywhere part-way leaving the
//! old copies or every new one as the daemon starts again, never a mix.

use axum::http::StatusCode;
use serde_json::{Value, json};

use crate::rig::Rig;

/// A package that brings an action and nothing else, at `version`, needing what `requires` says.
fn manifest(name: &str, version: &str, requires: &str) -> String {
    format!(
        "extension: {name}\ntitle: {name}\nprogram: {name}-program\nversion: {version}\nactions:\n  knock:\n    \
         description: Knock.\n    args: [\"knock\"]\n{requires}"
    )
}

fn needs(helper: &str) -> String {
    format!("requires:\n  packages:\n    helper: \"{helper}\"\n")
}

/// Writes what came with the program: `helper` and `tracker` at `version`, `tracker` needing `helper` at `wanted`.
fn came(offered: &std::path::Path, version: &str, wanted: &str) {
    for (name, requires) in [("helper", String::new()), ("tracker", needs(wanted))] {
        std::fs::create_dir_all(offered.join(name)).unwrap();
        std::fs::write(offered.join(name).join("extension.yaml"), manifest(name, version, &requires))
            .unwrap();
    }
}

/// A factory whose program came with `helper` and `tracker` 1.0.0 (`tracker` needing `helper` below 2), both
/// installed together.
async fn installed(label: &str) -> Rig {
    let rig = Rig::with(label, |config, dir| {
        let offered = dir.join("offered");
        came(&offered, "1.0.0", "< 2");
        config.packages_dir = Some(offered);
    })
    .await;
    let rig = Rig::owned(rig).await;
    // `tracker` alone is refused, `helper` not being installed; asked first in a step with it, it is not.
    let alone = rig.post("/api/packages", json!({ "name": "tracker" })).await;
    assert_eq!(alone.0, StatusCode::CONFLICT, "{}", alone.1);
    let both = json!({ "packages": [{ "name": "tracker" }, { "name": "helper" }] });
    let added = rig.send("/api/packages", both).await;
    let names: Vec<&Value> = added["packages"].as_array().unwrap().iter().map(|one| &one["name"]).collect();
    assert_eq!(names, [&json!("tracker"), &json!("helper")], "{added}");
    rig
}

/// Each installed package's version, by its name.
async fn versions(rig: &Rig) -> Vec<(String, Value)> {
    let listed = rig.read("/api/packages").await;
    let mut found: Vec<(String, Value)> = listed["packages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (one["name"].as_str().unwrap().to_string(), one["version"].clone()))
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

fn both_at(version: &str) -> Vec<(String, Value)> {
    vec![("helper".into(), json!(version)), ("tracker".into(), json!(version))]
}

/// What the copy of `name` on the disk says it is, and that nothing of a step is left beside the copies.
fn on_disk(rig: &Rig, name: &str) -> String {
    let extensions = rig.config.data_dir.join("extensions");
    assert!(!extensions.join(".staged").exists(), "a step left its staging folder");
    std::fs::read_to_string(extensions.join(name).join("extension.yaml")).unwrap()
}

fn refused(said: &(StatusCode, Value), status: StatusCode) -> String {
    assert_eq!(said.0, status, "{}", said.1);
    said.1["error"]["message"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn two_packages_that_each_need_the_others_new_version_are_updated_together() {
    let rig = installed("api-together").await;
    // The program is replaced by one whose `tracker` needs `helper` 2 or later.
    came(&rig.dir.join("offered"), "2.0.0", ">= 2");

    // Neither can go first.
    let helper = refused(&rig.post("/api/packages/helper/update", json!({})).await, StatusCode::CONFLICT);
    assert!(helper.starts_with("`helper` 2.0.0 would not meet what `tracker` needs of it"), "{helper}");
    let tracker = refused(&rig.post("/api/packages/tracker/update", json!({})).await, StatusCode::CONFLICT);
    assert!(
        tracker.starts_with("`tracker` needs `helper` at >= 2, and `helper` 1.0.0 is installed"),
        "{tracker}"
    );
    assert_eq!(versions(&rig).await, both_at("1.0.0"));

    // Together they are taken, as if each were already in place.
    let taken = rig.send("/api/packages/update", json!({})).await;
    assert_eq!(taken["together"], json!(["helper", "tracker"]), "{taken}");
    for one in taken["packages"].as_array().unwrap() {
        assert_eq!((&one["updated"], &one["version"]), (&json!(true), &json!("2.0.0")), "{taken}");
    }
    assert_eq!(versions(&rig).await, both_at("2.0.0"));
    for name in ["helper", "tracker"] {
        let event = rig
            .event("package.added", |event| event.data["package"] == name && event.data["version"] == "2.0.0")
            .await;
        assert_eq!(event.data["together"], json!(["helper", "tracker"]), "{}", event.data);
        assert!(on_disk(&rig, name).contains("version: 2.0.0"));
        // The copy each replaced is kept in its folder, as one replaced alone keeps it.
        let was = rig.config.data_dir.join("extensions").join(name).join("extension.was.yaml");
        assert!(std::fs::read_to_string(was).unwrap().contains("version: 1.0.0"));
    }

    // Asked again, there is nothing to take, and nothing is said to be taken together.
    let again = rig.send("/api/packages/update", json!({ "names": ["helper", "tracker"] })).await;
    assert_eq!(again["together"], json!([]), "{again}");
    assert!(again["packages"].as_array().unwrap().iter().all(|one| one["updated"] == false), "{again}");
}

#[tokio::test]
async fn a_set_with_a_need_still_unmet_is_refused_whole_with_every_need_said_and_nothing_changed() {
    let rig = installed("api-together-unmet").await;
    // `reach`, left as it is, takes `helper` below 3; the new `tracker` needs `helper` 4.
    rig.send("/api/packages", json!({ "source": manifest("reach", "1.0.0", &needs("< 3")) })).await;
    came(&rig.dir.join("offered"), "3.0.0", ">= 4");
    let before = (on_disk(&rig, "helper"), on_disk(&rig, "tracker"));

    let said = refused(&rig.post("/api/packages/update", json!({})).await, StatusCode::CONFLICT);
    assert_eq!(
        said,
        "`tracker` needs `helper` at >= 4, and the `helper` installed with it is 3.0.0: install versions of the \
         two that meet each other; `helper` 3.0.0 would not meet what `reach` needs of it, `helper` at < 3, \
         which `reach` says in its `requires`: install a version of `helper` that does, or update or remove \
         `reach` first. Nothing was installed."
    );
    let mut expected = both_at("1.0.0");
    expected.insert(1, ("reach".into(), json!("1.0.0")));
    assert_eq!(versions(&rig).await, expected);
    assert_eq!((on_disk(&rig, "helper"), on_disk(&rig, "tracker")), before);

    // Given as sources, a set is refused the same way, and one named twice is refused before anything is read.
    let sources = json!({ "packages": [
        { "source": manifest("helper", "3.0.0", "") },
        { "source": manifest("tracker", "3.0.0", &needs(">= 4")) },
    ] });
    let said = refused(&rig.post("/api/packages", sources).await, StatusCode::CONFLICT);
    assert!(
        said.contains("the `helper` installed with it is 3.0.0") && said.contains("`reach` needs"),
        "{said}"
    );
    let twice = json!({ "packages": [{ "name": "helper" }, { "name": "helper" }] });
    let said = refused(&rig.post("/api/packages", twice).await, StatusCode::BAD_REQUEST);
    assert!(said.contains("`helper` is given twice in one step"), "{said}");
    assert_eq!(versions(&rig).await, expected);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_step_cut_off_anywhere_part_way_leaves_the_old_copies_or_every_new_one_and_never_a_mix() {
    use agents::staged::Stop;
    for (stop, finished) in
        [(Stop::Staged, false), (Stop::Decided, true), (Stop::Aside, true), (Stop::Placed, true)]
    {
        let mut rig = installed("api-together-cut").await;
        came(&rig.dir.join("offered"), "2.0.0", ">= 2");
        let by = kernel::Principal::system();
        let cut = rig.node().app.agents.take_all_that_came(&[], &by, Some(stop)).await;
        let why = cut.map(|_| String::new()).unwrap_or_else(|why| why.message);
        assert!(why.contains("stopped at"), "{stop:?}: the step was not stopped where it was to be: {why}");

        rig.restart().await;

        let now = if finished { "2.0.0" } else { "1.0.0" };
        assert_eq!(versions(&rig).await, both_at(now), "{stop:?}");
        for name in ["helper", "tracker"] {
            assert!(on_disk(&rig, name).contains(&format!("version: {now}")), "{stop:?}: {name}");
        }
        if finished {
            for name in ["helper", "tracker"] {
                let event = rig
                    .event("package.added", |event| {
                        event.data["package"] == name && event.data["finished"] == true
                    })
                    .await;
                assert_eq!(event.data["version"], "2.0.0", "{stop:?}: {}", event.data);
                assert_eq!(event.data["together"], json!(["helper", "tracker"]), "{stop:?}");
            }
        } else {
            // Undone, the step can be asked again, and is taken whole.
            let taken = rig.send("/api/packages/update", json!({})).await;
            assert_eq!(taken["together"], json!(["helper", "tracker"]), "{taken}");
            assert_eq!(versions(&rig).await, both_at("2.0.0"));
        }
    }
}
