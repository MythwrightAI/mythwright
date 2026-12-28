//! `git show <project> <commit>`: one commit of a project's repository as
//! text, and the words of one that is not there.

use crate::Rig;
use crate::asking;

fn git(dir: &std::path::Path, args: &[&str]) -> String {
    let ran = asking(dir).args(args).output().unwrap();
    assert!(ran.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&ran.stderr));
    String::from_utf8_lossy(&ran.stdout).trim().to_string()
}

#[tokio::test]
async fn a_commit_is_shown_with_who_made_it_its_message_and_what_it_changed() {
    let rig = Rig::signed_in().await;
    let dir = rig.dir.join("shop");
    std::fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "--quiet", "-b", "main", "."]);
    git(&dir, &["config", "user.name", "Ada"]);
    git(&dir, &["config", "user.email", "ada@example.com"]);
    std::fs::write(dir.join("README.md"), "# Shop\n").unwrap();
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "--quiet", "-m", "The first"]);
    let first = git(&dir, &["rev-parse", "HEAD"]);
    std::fs::write(dir.join("cart.rs"), "fn cart() {}\n").unwrap();
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "--quiet", "-m", "Add the cart\n\nIt holds what is bought."]);
    let cart = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["remote", "add", "origin", "git@example.org:acme/shop.git"]);
    git(&dir, &["update-ref", "refs/remotes/origin/main", &cart]);
    rig.run(&["project", "create", "Shop", "--bare", "--path", dir.to_str().unwrap()]).await.ok();

    let said = rig.run(&["git", "show", "shop", &cart[..8]]).await.ok();
    for line in [
        format!("commit {cart}"),
        "author: Ada <ada@example.com>".to_string(),
        format!("parents: {first}"),
        "on: main origin/main".to_string(),
        format!("open on example.org: https://example.org/acme/shop/commit/{cart}"),
        "    Add the cart".to_string(),
        "    It holds what is bought.".to_string(),
        "+fn cart() {}".to_string(),
    ] {
        assert!(said.contains(&line), "`{line}` in:\n{said}");
    }
    assert!(said.contains("added") && said.contains("cart.rs") && said.contains("+1 -0"), "{said}");
    let root = rig.run(&["git", "show", "shop", &first]).await.ok();
    assert!(root.contains("parents: none, the first") && root.contains("README.md"), "{root}");

    // Its branch follows none, and is said to be counted against the one of its name on the remote.
    let stands = rig.run(&["project", "git", "shop"]).await.ok();
    assert!(stands.contains("against origin/main: 0 ahead, 0 behind"), "{stands}");
    assert!(!stands.contains("following"), "{stands}");

    let missing = rig.run(&["git", "show", "shop", "deadbeef"]).await;
    assert_ne!(missing.code, 0);
    assert!(missing.err.contains("has no commit `deadbeef`"), "{}", missing.err);
    let wrong = rig.run(&["git", "log", "shop"]).await;
    assert_ne!(wrong.code, 0);
    assert!(wrong.err.contains("help git"), "{}", wrong.err);
}

#[tokio::test]
async fn a_project_with_an_empty_git_folder_is_said_to_have_no_repository_until_a_person_makes_one() {
    let rig = Rig::signed_in().await;
    let dir = rig.dir.join("shop");
    // As a wall leaves it, where it showed a command that there is none.
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    std::fs::write(dir.join("README.md"), "# Shop\n").unwrap();
    rig.run(&["project", "create", "Shop", "--bare", "--path", dir.to_str().unwrap()]).await.ok();
    let none = rig.run(&["project", "git", "shop"]).await.ok();
    assert!(none.contains("is no git repository of its own"), "{none}");
    let branches = rig.run(&["project", "branches", "shop"]).await.ok();
    assert!(branches.contains("is no repository"), "{branches}");

    git(&dir, &["init", "--quiet", "-b", "main", "."]);
    git(&dir, &["config", "user.name", "Ada"]);
    git(&dir, &["config", "user.email", "ada@example.com"]);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "--quiet", "-m", "The first"]);
    let stands = rig.run(&["project", "git", "shop"]).await.ok();
    assert!(stands.contains("main") && stands.contains("The first"), "{stands}");
}
