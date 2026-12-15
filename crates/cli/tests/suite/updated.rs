//! `package update`: the real program asked to take the package that
//! came with it in place of the copy that is installed.
//!
//! The program is a copy in a folder of its own, with a package beside it
//! as an install leaves one, and what is beside it is written again as an
//! upgrade writes it. The package names a program that is nowhere:
//! nothing is run. One another installed package needs is not taken at a
//! version that one does not take.

use std::path::Path;

use crate::places::{PROGRAM, Started, copied};

fn manifest(wall: &str) -> String {
    format!(
        "extension: sample\ntitle: Sample\ndescription: Not a real agent.\nagent:\n  program: no-such-program-here\n  \
         input: ${{ turn.prompt }}\n  output:\n    - reply: ${{ event.text }}\n  wall:\n    {wall}\n"
    )
}

fn beside(app: &Path, source: &str) {
    std::fs::create_dir_all(app.join("extensions/sample")).unwrap();
    std::fs::write(app.join("extensions/sample/extension.yaml"), source).unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_package_that_came_with_the_program_is_taken_in_place_of_the_installed_copy_when_asked() {
    let cli = brand::CLI;
    let (made, app) = copied("updated");
    let earlier = manifest("keeps: [\".sample\"]");
    beside(&app, &earlier);
    let copy = Started::from(&app.join(PROGRAM)).await;
    copy.register().await;
    copy.run(&["package", "add", "sample"]).await;
    let listed = copy.run(&["package", "list"]).await;
    assert!(!listed.contains("not the one"), "{listed}");
    let none = copy.run(&["package", "update", "--all"]).await;
    assert_eq!(none.trim(), "every installed package is already the one that came with this installation");
    // Asked for as JSON, all of them are one list, here with nothing in it.
    assert_eq!(copy.run(&["package", "update", "--all", "--json"]).await.trim(), "[]");

    // The program is replaced by one whose package says more.
    beside(&app, &manifest("keeps: [\".sample\"]\n    signin: [\".sample/auth\"]"));
    let listed = copy.run(&["package", "list"]).await;
    assert!(listed.contains("not the one that came with this"), "{listed}");
    assert!(listed.contains(&format!("`{cli} package update <name>` (or `--all`)")), "{listed}");
    assert!(listed.contains("  sample: the one that came says `agent.wall.signin` besides"), "{listed}");
    // Kept with where it came from, the copy is told from one somebody changed.
    let version = brand::VERSION;
    assert!(
        listed.contains(&format!("; the copy is as it came with the program at {version}, unchanged")),
        "{listed}"
    );
    assert!(listed.contains(&format!("came with the program at {version}")), "{listed}");
    let status = copy.run(&["status"]).await;
    assert!(status.contains("not the ones that came with this installation: sample"), "{status}");

    // A name nothing that came has is refused, and nothing is replaced.
    let refused = copy.ran(&["package", "update", "nonesuch"]).await;
    assert_ne!(refused.code, 0);
    assert!(
        refused.err.contains("no package called `nonesuch` came with this installation"),
        "{}",
        refused.err
    );
    let unnamed = copy.ran(&["package", "update"]).await;
    assert!(unnamed.code != 0 && unnamed.err.contains("`--all`"), "{}", unnamed.err);

    // Asked, it says what it replaced and where the two differed.
    let taken = copy.run(&["package", "update", "sample"]).await;
    assert!(taken.contains("`sample` is now the one that came with this installation"), "{taken}");
    assert!(
        taken.contains("It replaced the copy that was installed, whatever was changed in that"),
        "{taken}"
    );
    assert!(taken.contains("`extension.was.yaml`"), "{taken}");
    assert!(
        taken.contains("Against that copy, the one that came says `agent.wall.signin` besides."),
        "{taken}"
    );
    assert!(!copy.run(&["package", "list"]).await.contains("not the one"));

    // Asked again, and for all of them, there is nothing to take.
    let again = copy.run(&["package", "update", "sample"]).await;
    assert_eq!(again.trim(), "`sample` is already the one that came with this installation");

    // And every one that differs is taken at a word: here a copy its
    // owner changed and installed from a file of their own, which says so.
    let changed = manifest("keeps: [\".sample\"]\n    signin: [\".sample/auth\", \".sample/more\"]");
    let file = made.0.join("changed.yaml");
    std::fs::write(&file, changed).unwrap();
    copy.run(&["package", "add", file.to_str().unwrap()]).await;
    let listed = copy.run(&["package", "list"]).await;
    let elsewhere =
        format!("; the copy was installed from the file {}, not from the program", file.display());
    assert!(listed.contains(&elsewhere), "{listed}");
    let all = copy.run(&["package", "update", "--all"]).await;
    assert!(all.contains("`sample` is now the one that came with this installation"), "{all}");
    assert!(all.contains("the one that came says something else of `agent.wall.signin`."), "{all}");
}

/// A package that brings an action and nothing else, at `version`.
fn tracker(version: &str) -> String {
    format!(
        "extension: tracker\ntitle: Tracker\nprogram: no-such-tracker-here\n{version}actions:\n  knock:\n    \
         description: Knock.\n    args: [\"knock\"]\n"
    )
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_package_another_needs_is_not_replaced_by_a_version_that_one_does_not_take() {
    let (made, app) = copied("needed");
    let came = app.join("extensions/tracker/extension.yaml");
    std::fs::create_dir_all(came.parent().unwrap()).unwrap();
    std::fs::write(&came, tracker("version: 1.1.0\n")).unwrap();
    let copy = Started::from(&app.join(PROGRAM)).await;
    copy.register().await;
    copy.run(&["package", "add", "tracker"]).await;
    let reach = made.0.join("reach.yaml");
    std::fs::write(
        &reach,
        "extension: reach\ntitle: Reach\nprogram: no-such-reach-here\nrequires:\n  packages:\n    tracker: \
         \">= 1.0, < 2\"\nactions:\n  knock:\n    description: Knock.\n    args: [\"knock\"]\n",
    )
    .unwrap();
    copy.run(&["package", "add", reach.to_str().unwrap()]).await;
    let breaks = "`tracker` 2.0.0 would not meet what `reach` needs of it, `tracker` at >= 1.0, < 2, which \
                  `reach` says in its `requires`: install a version of `tracker` that does, or update or remove \
                  `reach` first. Nothing was installed.";

    // The program is replaced by one whose package is a version `reach` does not take: asked, nothing is taken.
    std::fs::write(&came, tracker("version: 2.0.0\n")).unwrap();
    let refused = copy.ran(&["package", "update", "tracker"]).await;
    assert_ne!(refused.code, 0, "{}", refused.out);
    assert!(refused.err.contains(breaks), "{}", refused.err);

    // Nor is it installed over the one there from a file of its own.
    let file = made.0.join("tracker.yaml");
    std::fs::write(&file, tracker("version: 2.0.0\n")).unwrap();
    let refused = copy.ran(&["package", "add", file.to_str().unwrap()]).await;
    assert_ne!(refused.code, 0, "{}", refused.out);
    assert!(refused.err.contains(breaks), "{}", refused.err);
    let listed = copy.run(&["package", "list", "--json"]).await;
    let listed: serde_json::Value = serde_json::from_str(&listed).unwrap();
    let packages = listed["packages"].as_array().unwrap();
    let installed = packages.iter().find(|one| one["name"] == "tracker").unwrap();
    assert_eq!(installed["version"], "1.1.0", "{listed}");

    // One that meets it is taken.
    std::fs::write(&file, tracker("version: 1.2.0\n")).unwrap();
    assert!(
        copy.run(&["package", "add", file.to_str().unwrap()])
            .await
            .starts_with("`tracker` 1.2.0 is installed")
    );
}
