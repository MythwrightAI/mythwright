//! A project whose folder is no repository, or has the empty `.git` a wall
//! leaves in one: it is said to have none wherever it is asked, its cards
//! are worked as without one, none of its commands gives it one, and a
//! person who makes it one is heard, with no daemon started again (card
//! 1896).
//!
//! The rig's own folder is made a repository with nothing committed: git
//! asked in a project of it that is none finds that one, and never the
//! checkout the tests are run from.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};

use crate::Rig;
use crate::lanes::{committer, git};

/// A shop with nothing in its folder but a file and an empty `.git`.
async fn shop(rig: &Rig) -> PathBuf {
    git(&rig.dir, &["init", "--quiet", "."]);
    let project = rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let dir = PathBuf::from(project["path"].as_str().unwrap());
    let _ = std::fs::remove_dir_all(dir.join(".git"));
    std::fs::create_dir(dir.join(".git")).unwrap();
    std::fs::write(dir.join("LIST.md"), "one\n").unwrap();
    dir
}

/// A person makes `dir` a repository, once, and commits what is there.
fn made(dir: &Path) {
    git(dir, &["init", "--quiet", "-b", "main", "."]);
    committer(dir);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "--quiet", "-m", "first"]);
}

/// Whether the shop is said to be a repository: in the list of projects, by itself and on its Git page.
async fn is_one(rig: &Rig) -> [Value; 3] {
    let listed = rig.read("/api/projects").await;
    let all = listed["projects"].as_array().unwrap();
    let shop = all.iter().find(|project| project["id"] == "shop").unwrap();
    [
        shop["repository"].clone(),
        rig.read("/api/projects/shop").await["repository"].clone(),
        rig.read("/api/projects/shop/git").await["repository"].clone(),
    ]
}

/// `line` run by the shell as a step of the shop, by its owner: how it ended, and what the factory said in its log.
#[cfg(unix)]
async fn ran(rig: &Rig, line: &str) -> (String, String) {
    let source = format!(
        "blueprint: tries\npermissions: [shell]\nsteps:\n  look: {{ do: shell, with: {{ cmd: [sh, -c, {}] }} }}\n",
        json!(line)
    );
    let applied = rig.send("/api/apply", json!({ "source": source, "project": "shop", "wait": true })).await;
    let instance = applied["instance"].as_str().unwrap_or_else(|| panic!("{applied}"));
    let runs = rig.read(&format!("/api/runs?instance={instance}&limit=10")).await;
    let run = runs["runs"][0]["id"].as_str().unwrap_or_else(|| panic!("{runs}"));
    let log = rig.read(&format!("/api/runs/{run}/steps/look/log")).await;
    let said: Vec<&str> = log["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|line| line["stream"] == "s")
        .filter_map(|line| line["text"].as_str())
        .collect();
    (applied["finished"]["status"].as_str().unwrap_or_default().to_string(), said.join("\n"))
}

#[tokio::test]
async fn an_empty_git_folder_is_said_to_be_no_repository_and_one_a_person_makes_there_is_heard() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let from = rig.mark();
    let mut heard = rig.follow_after(from, "project.git.changed");
    assert_eq!(is_one(&rig).await, [json!(false), json!(false), json!(false)]);
    let none = rig.read("/api/projects/shop/git").await;
    assert!(none["said"].as_str().unwrap().contains("no git repository"), "{none}");
    let branches = rig.read("/api/projects/shop/branches").await;
    assert_eq!((&branches["repository"], &branches["branches"]), (&json!(false), &json!([])), "{branches}");

    git(&dir, &["init", "--quiet", "-b", "main", "."]);
    let told = tokio::time::timeout(Duration::from_secs(30), heard.next()).await;
    assert_eq!(told.expect("the repository made there is heard").unwrap().data["project"], "shop");
    assert_eq!(is_one(&rig).await, [json!(true), json!(true), json!(true)]);

    // And followed from then on, as one that was there from the start is.
    let mut heard = rig.follow_after(rig.mark(), "project.git.changed");
    made(&dir);
    let told = tokio::time::timeout(Duration::from_secs(30), heard.next()).await;
    assert_eq!(told.expect("a commit is heard").unwrap().data["project"], "shop");
    let page = rig.read("/api/projects/shop/git").await;
    assert_eq!((&page["head"]["branch"], &page["commits"][0]["subject"]), (&json!("main"), &json!("first")));
}

#[tokio::test]
async fn a_card_is_worked_in_a_project_with_an_empty_git_folder_and_the_next_has_a_lane_once_a_person_made_one()
 {
    let rig = crate::lanes::rig().await;
    let dir = shop(&rig).await;
    rig.board("shop").await;
    crate::lanes::fleet(&rig, json!({})).await;

    crate::lanes::worked(&rig, "Add a cart").await;
    assert_eq!(std::fs::read_to_string(dir.join("CHANGES.md")).unwrap(), "changed\n");
    assert!(!dir.join(".lanes").exists(), "a place was made for it in what is no repository");
    assert!(!kernel::git::is_repository(&dir));

    made(&dir);
    let id = crate::lanes::worked(&rig, "Add a till").await;
    let lane = format!("lane/{id}");
    assert_eq!(git(&dir, &["branch", "--list", "--format=%(refname:short)", &lane]), lane);
    // What it changed is on its lane's branch, and not in the project itself.
    assert_eq!(git(&dir, &["show", &format!("{lane}:CHANGES.md")]), "changed\nchanged");
    assert_eq!(std::fs::read_to_string(dir.join("CHANGES.md")).unwrap(), "changed\n");
}

#[cfg(unix)]
#[tokio::test]
async fn a_command_gives_its_project_no_repository_and_says_who_does_and_commits_in_the_one_a_person_made() {
    if !crate::fenced::holds_walls() {
        return;
    }
    let (rig, _) = crate::fenced::walled("api-without").await;
    let dir = shop(&rig).await;
    // As a project that never had one: the first command's wall leaves the empty folder the second finds.
    std::fs::remove_dir(dir.join(".git")).unwrap();
    for _ in 0..2 {
        let (status, said) = ran(&rig, "git init --quiet .").await;
        assert_eq!(status, "failed", "{said}");
        assert!(said.contains("The project has no repository") && said.contains("`git init`"), "{said}");
        assert_eq!(is_one(&rig).await, [json!(false), json!(false), json!(false)]);
    }
    // One in a folder of its own is its to make, and one that needs none is told of none.
    let (status, said) = ran(&rig, "git init --quiet made && test -f made/.git/HEAD").await;
    assert_eq!(status, "ok", "{said}");
    assert!(!said.contains("has no repository"), "{said}");
    // It has no commit, and git adds no folder that holds such a one.
    std::fs::remove_dir_all(dir.join("made")).unwrap();

    made(&dir);
    assert_eq!(is_one(&rig).await, [json!(true), json!(true), json!(true)]);
    let (status, said) = ran(&rig, "git commit --quiet --allow-empty -m second").await;
    assert_eq!(status, "ok", "{said}");
    assert_eq!(git(&dir, &["log", "-1", "--format=%s"]), "second");
}

#[tokio::test]
async fn a_project_the_factory_makes_a_folder_for_has_its_repository_from_the_start() {
    let rig = Rig::new().await;
    let project = rig.send("/api/projects", json!({ "name": "Shop" })).await;
    assert!(kernel::git::is_repository(Path::new(project["path"].as_str().unwrap())), "{project}");
    assert_eq!(is_one(&rig).await, [json!(true), json!(true), json!(true)]);
}
