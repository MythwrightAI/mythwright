//! The README's status: the version it says is the workspace's.
//!
//! Its status names a version, a commit and a day. The commit and the day
//! are whoever checks it again's to write; the version is the half a test
//! can hold, so that a release cannot leave the page a version behind
//! without anybody hearing (card 1646).

use std::path::Path;

use xtask::package;

/// The top of the repository this is a test of.
fn top() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

#[test]
fn the_readme_says_the_version_the_workspace_has() {
    let manifest = std::fs::read_to_string(top().join("Cargo.toml")).unwrap();
    let version = package::version(&manifest).expect("the root manifest says the workspace's version");
    let readme = std::fs::read_to_string(top().join("README.md")).unwrap();
    // Under Status, in words.
    let said = format!("Version {version}, a preview");
    assert!(readme.contains(&said), "README.md no longer says `{said}`: its status names another version");
    // And in its route of commands, in what `status` is said to answer.
    let answered = readme
        .lines()
        .find(|line| line.contains(" status ") && line.contains('#'))
        .expect("the README's route asks `status`, and says what it answers");
    assert!(
        answered.contains(&version),
        "what the README says `status` answers is not {version}: {answered}"
    );
}
