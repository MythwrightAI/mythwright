//! `package check`, `add` and `list` with a package's version and where it
//! came from (card 298): an archive packed by the system's `tar` is checked
//! and installed only with its SHA-256, a folder is checked by its files'
//! where one is given, and the listing says each one's version and source.
#![cfg(unix)]

use std::process::Command;

fn manifest(name: &str, more: &str) -> String {
    format!(
        "extension: {name}\ntitle: {name}\nprogram: {name}-program\nactions:\n  knock:\n    description: Knock.\n    \
         args: [\"knock\"]\n{more}"
    )
}

/// The hash `package check` says of what it read.
fn hash_said(checked: &str) -> String {
    let after = checked.split("Its SHA-256 is ").nth(1).unwrap_or_else(|| panic!("{checked}"));
    after[..64].to_string()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_package_is_installed_from_its_archive_only_with_its_sha256_and_the_listing_says_its_version_and_source()
 {
    let rig = crate::Rig::signed_in().await;
    let folder = rig.dir.join("reach");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("extension.yaml"), manifest("reach", "version: 1.2.0\n")).unwrap();
    let archive = rig.dir.join("reach.tgz");
    let packed =
        Command::new("tar").arg("-czf").arg(&archive).arg("-C").arg(&rig.dir).arg("reach").status().unwrap();
    assert!(packed.success());
    let path = archive.to_str().unwrap();

    // Checked here, it says its version and the archive's hash, as `sha256sum` would.
    let checked = rig.run(&["package", "check", path]).await.ok();
    assert!(checked.starts_with("`reach` checks: it brings the actions knock."), "{checked}");
    assert!(checked.contains("Its version is 1.2.0. Its SHA-256 is "), "{checked}");
    assert!(checked.contains(", the archive's, as `sha256sum` says it."), "{checked}");
    let sha = hash_said(&checked);

    // Without its hash, or with another, nothing is installed.
    let bare = rig.run(&["package", "add", path]).await;
    assert_eq!(bare.code, 1, "{}", bare.out);
    assert!(bare.err.contains("an archive is installed with its SHA-256"), "{}", bare.err);
    let other = "0".repeat(64);
    let wrong = rig.run(&["package", "add", path, "--sha256", other.as_str()]).await;
    assert_eq!(wrong.code, 1, "{}", wrong.out);
    assert!(wrong.err.contains(&format!("the archive's SHA-256 is {sha}, not the {other}")), "{}", wrong.err);
    assert!(rig.run(&["package", "list"]).await.ok().starts_with("no packages are installed"));

    let added = rig.run(&["package", "add", path, "--sha256", sha.as_str()]).await.ok();
    assert!(added.starts_with("`reach` 1.2.0 is installed\n"), "{added}");
    assert!(
        added.contains(&format!("its SHA-256 is the one given ({sha}), 1.2.0, from the archive {path}")),
        "{added}"
    );

    // A folder given its files' hash is checked by it; the listing says where each came from.
    let other_folder = rig.dir.join("tracker");
    std::fs::create_dir_all(&other_folder).unwrap();
    std::fs::write(other_folder.join("extension.yaml"), manifest("tracker", "")).unwrap();
    let tracker = other_folder.to_str().unwrap();
    let files_sha = hash_said(&rig.run(&["package", "check", tracker]).await.ok());
    let refused = rig.run(&["package", "add", tracker, "--sha256", "f".repeat(64).as_str()]).await;
    assert!(refused.err.contains(&format!("the package's SHA-256 is {files_sha}")), "{}", refused.err);
    rig.run(&["package", "add", tracker, "--sha256", files_sha.as_str()]).await.ok();

    let listed = rig.run(&["package", "list"]).await.ok();
    let line = |name: &str| {
        listed.lines().find(|line| line.starts_with(name)).unwrap_or_else(|| panic!("{listed}")).to_string()
    };
    assert!(line("reach").ends_with(&format!("1.2.0, from the archive {path}")), "{listed}");
    assert!(line("tracker").ends_with(&format!("from the folder {tracker}")), "{listed}");

    // As JSON, the same, whole.
    let json: serde_json::Value =
        serde_json::from_str(&rig.run(&["package", "list", "--json"]).await.ok()).unwrap();
    let reach = json["packages"].as_array().unwrap().iter().find(|one| one["name"] == "reach").unwrap();
    assert_eq!(
        (&reach["origin"]["sha256"], &reach["origin"]["hashed"]),
        (&serde_json::json!(sha), &serde_json::json!("archive"))
    );
}
