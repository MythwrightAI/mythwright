//! `package update --all` and `package add` with several packages: the real
//! program asked to install them as one step (card 1353). Two that each
//! need the other's new version are taken together; a set with a need
//! still unmet is refused whole, every need said, and nothing changes.
//!
//! The program is a copy in a folder of its own, with the packages beside
//! it as an install leaves them, written again as an upgrade writes them.
//! The packages name programs that are nowhere: nothing is run.

use std::path::Path;

use serde_json::Value;

use crate::places::{PROGRAM, Started, copied};

/// A package that brings an action and nothing else, at `version`, needing what `requires` says.
fn manifest(name: &str, version: &str, requires: &str) -> String {
    format!(
        "extension: {name}\ntitle: {name}\nprogram: no-such-{name}-here\nversion: {version}\nactions:\n  knock:\n    \
         description: Knock.\n    args: [\"knock\"]\n{requires}"
    )
}

fn needs(helper: &str) -> String {
    format!("requires:\n  packages:\n    helper: \"{helper}\"\n")
}

/// Writes `helper` and `tracker` at `version` in `dir`, each in a folder of its own, `tracker` needing `helper`
/// at `wanted`.
fn written(dir: &Path, version: &str, wanted: &str) {
    for (name, requires) in [("helper", String::new()), ("tracker", needs(wanted))] {
        std::fs::create_dir_all(dir.join(name)).unwrap();
        std::fs::write(dir.join(name).join("extension.yaml"), manifest(name, version, &requires)).unwrap();
    }
}

/// Each installed package's version, by its name, as `package list --json` says it.
async fn versions(copy: &Started) -> Vec<(String, Value)> {
    let listed: Value = serde_json::from_str(&copy.run(&["package", "list", "--json"]).await).unwrap();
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
    vec![("helper".into(), Value::from(version)), ("tracker".into(), Value::from(version))]
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn packages_that_each_need_the_others_new_version_are_updated_together_or_not_at_all() {
    let (made, app) = copied("onestep");
    let beside = app.join("extensions");
    written(&beside, "1.0.0", "< 2");
    let copy = Started::from(&app.join(PROGRAM)).await;
    copy.register().await;

    // `tracker` alone is refused, `helper` not being installed; named together, in either order, they are taken.
    let alone = copy.ran(&["package", "add", "tracker"]).await;
    assert_ne!(alone.code, 0, "{}", alone.out);
    let added = copy.run(&["package", "add", "tracker", "helper"]).await;
    assert!(added.contains("`tracker` 1.0.0 is installed"), "{added}");
    assert!(added.contains("installed together, as one step: tracker, helper"), "{added}");
    assert_eq!(versions(&copy).await, both_at("1.0.0"));

    // The program is replaced by one whose `tracker` needs `helper` 2: neither can go first.
    written(&beside, "2.0.0", ">= 2");
    for name in ["helper", "tracker"] {
        let refused = copy.ran(&["package", "update", name]).await;
        assert_ne!(refused.code, 0, "{}", refused.out);
        assert!(refused.err.contains("Nothing was installed."), "{}", refused.err);
    }
    assert_eq!(versions(&copy).await, both_at("1.0.0"));

    // Asked for all of them, they are taken together.
    let all = copy.run(&["package", "update", "--all"]).await;
    assert!(all.contains("`helper` is now the one that came with this installation"), "{all}");
    assert!(all.contains("`tracker` is now the one that came with this installation"), "{all}");
    assert!(all.contains("taken together, as one step: helper, tracker"), "{all}");
    assert_eq!(versions(&copy).await, both_at("2.0.0"));
    let none = copy.run(&["package", "update", "--all"]).await;
    assert_eq!(none.trim(), "every installed package is already the one that came with this installation");

    // `reach`, left as it is, takes `helper` below 3, and the next `tracker` needs `helper` 4: refused whole.
    let reach = made.0.join("reach.yaml");
    std::fs::write(&reach, manifest("reach", "1.0.0", &needs("< 3"))).unwrap();
    copy.run(&["package", "add", reach.to_str().unwrap()]).await;
    written(&beside, "3.0.0", ">= 4");
    let refused = copy.ran(&["package", "update", "--all"]).await;
    assert_ne!(refused.code, 0, "{}", refused.out);
    for need in [
        "`tracker` needs `helper` at >= 4, and the `helper` installed with it is 3.0.0",
        "`helper` 3.0.0 would not meet what `reach` needs of it, `helper` at < 3",
        "Nothing was installed.",
    ] {
        assert!(refused.err.contains(need), "{need}: {}", refused.err);
    }
    // Several folders of somebody's own are refused the same way.
    let own = made.0.join("own");
    written(&own, "3.0.0", ">= 4");
    let folders = [own.join("helper"), own.join("tracker")];
    let refused =
        copy.ran(&["package", "add", folders[0].to_str().unwrap(), folders[1].to_str().unwrap()]).await;
    assert_ne!(refused.code, 0, "{}", refused.out);
    assert!(refused.err.contains("`reach` needs of it"), "{}", refused.err);
    let mut expected = both_at("2.0.0");
    expected.insert(1, ("reach".into(), Value::from("1.0.0")));
    assert_eq!(versions(&copy).await, expected);

    // Given what meets every need, the folders go in together.
    written(&own, "2.5.0", ">= 2");
    let added =
        copy.run(&["package", "add", folders[0].to_str().unwrap(), folders[1].to_str().unwrap()]).await;
    assert!(added.contains("installed together, as one step: helper, tracker"), "{added}");
    let mut expected = both_at("2.5.0");
    expected.insert(1, ("reach".into(), Value::from("1.0.0")));
    assert_eq!(versions(&copy).await, expected);
}
