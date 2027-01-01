//! Where git is led from inside a repository's own folder and from the
//! worktrees of it: to nothing that is not this repository's, and through
//! no link, however deep it is. And a repository that is itself a link, or
//! whose settings cannot be read or are ones git would pass over, is only
//! read, with nothing written there.
//!
//! As `later.rs`: asked of the system's own holder, where there is one.
#![cfg(unix)]

use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};

use hosting::repository::{Git, Only};
use serde_json::json;

use crate::behind::{Program, changes};
use crate::later::{lane, makes_its_own, planned, project, with_a_file};
use crate::refused::{Project, command, held};
use crate::{Rig, step};

fn its(project: &Project, name: &str) -> PathBuf {
    project.0.join(".git").join(name)
}

/// What is only read of `project`, and why, by an agent that may write and works in `work`.
fn unheld(project: &Project, work: &Path) -> Option<(Only, String)> {
    planned(project, Git::Write, work).1.map(|unheld| (unheld.only, unheld.why))
}

#[tokio::test]
async fn a_lane_whose_git_file_leads_into_the_project_leaves_all_of_it_to_be_read_and_starts_no_command() {
    let Some(walls) = held() else { return };
    let rig = Rig::holding(crate::system_walls()).await;
    let shop = Project::at(&rig.dir, &["shop-1"]);
    with_a_file(&shop);
    let agents = project(&["shop-1"]);
    for project in [&shop, &agents] {
        // As a program could leave it, before what is in the lane was held.
        let ran = project.0.join("ran");
        let made = std::process::Command::new("sh")
            .current_dir(&project.0)
            .args(["-c", &makes_its_own(project, &ran)])
            .status();
        assert!(made.unwrap().success());
        let own = project.0.join("own");
        std::fs::write(lane(project, "shop-1").join(".git"), format!("gitdir: {}\n", own.display())).unwrap();
        let says = format!("`.lanes/shop-1/.git` leads git to `{}`", own.display());
        if project.0 == shop.0 {
            let run = command(&rig, json!({ "run": "echo began > began" })).await;
            let why = step(&run, "one").error.clone().unwrap_or_default();
            assert!(why.contains("is not started") && why.contains(&says), "{why}");
            assert!(!project.0.join("began").exists());
            continue;
        }
        for work in [project.0.clone(), lane(project, "shop-1")] {
            let (shown, unheld) = planned(project, Git::Write, &work);
            Program::behind(&walls, &shown).cannot(&changes(&own.join("config")));
            let unheld = unheld.expect("it is said why");
            assert_eq!(unheld.only, Only::Project);
            assert!(unheld.why.starts_with(&says), "{}", unheld.why);
        }
    }
}

#[tokio::test]
async fn a_lane_left_from_where_the_project_was_before_stops_nobody_else_and_commits_nothing_itself() {
    let Some(walls) = held() else { return };
    let rig = Rig::holding(crate::system_walls()).await;
    let shop = Project::at(&rig.dir, &["shop-1", "shop-2"]);
    let other = project(&["shop-1"]);
    let gone = other.0.join("gone/.git/worktrees/shop-1");
    for to in [other.part("shop-1"), gone] {
        std::fs::write(lane(&shop, "shop-1").join(".git"), format!("gitdir: {}\n", to.display())).unwrap();
        let run = command(&rig, json!({ "run": "echo built > built", "cwd": ".lanes/shop-2" })).await;
        assert_eq!(step(&run, "one").error, None);
        assert_eq!(unheld(&shop, &shop.0), None);
        assert_eq!(unheld(&shop, &lane(&shop, "shop-2")), None);
        // Whoever works in it goes on writing there, and is told why it is given nothing of the repository.
        let work = lane(&shop, "shop-1");
        let (shown, unheld) = planned(&shop, Git::Write, &work);
        let mut program = Program::behind(&walls, &shown);
        program.does("echo work > work.md");
        program.cannot(&[("the repository".into(), format!("echo x > '{}'", its(&shop, "x").display()))]);
        let unheld = unheld.expect("it is said why");
        assert_eq!(unheld.only, Only::Repository);
        assert!(unheld.why.contains("`git worktree repair .lanes/shop-1`"), "{}", unheld.why);
    }
}

#[tokio::test]
async fn a_link_one_step_deeper_in_a_repository_is_in_the_way_as_one_at_its_top_is() {
    if held().is_none() {
        return;
    }
    let rig = Rig::holding(crate::system_walls()).await;
    let shop = Project::at(&rig.dir, &["shop-1"]);
    let outside = Project::with(&[]);
    std::fs::create_dir(outside.0.join("led")).unwrap();
    std::fs::create_dir(shop.0.join("led")).unwrap();
    // Where the link is, whether it is let be where it leads out of the project, and what is made around it.
    for (at, may_lead_out) in [
        ("lanes/shop-1", false),
        ("worktrees/led", false),
        ("remotes/origin", true),
        ("remotes/team/origin", true),
        ("branches/origin", true),
        ("info/attributes", true),
        ("modules/one/config", true),
        ("modules/libs/two/config", true),
        ("modules/one/modules/three/config", true),
    ] {
        for within in [true, false] {
            let link = its(&shop, at);
            let above = link.parent().unwrap();
            std::fs::create_dir_all(above).unwrap();
            if at.starts_with("modules") {
                std::fs::write(above.join("HEAD"), "ref: refs/heads/main\n").unwrap();
                std::fs::write(its(&shop, "modules/one/HEAD"), "ref: refs/heads/main\n").unwrap_or_default();
            }
            let led = if within { shop.0.join("led") } else { outside.0.join("led") };
            symlink(&led, &link).unwrap();
            let stops = within || !may_lead_out;
            let run = command(&rig, json!({ "run": "echo began > began" })).await;
            let why = step(&run, "one").error.clone().unwrap_or_default();
            let said = unheld(&shop, &lane(&shop, "shop-1"));
            if stops {
                assert!(why.contains(&format!("is not started: `.git/{at}` is a link")), "{at}: {why}");
                assert_eq!(said.as_ref().map(|said| said.0), Some(Only::Project), "{at}: {said:?}");
            } else {
                assert_eq!((why.as_str(), said), ("", None), "{at}");
            }
            std::fs::remove_file(&link).unwrap();
        }
        let _ = std::fs::remove_dir_all(its(&shop, "modules"));
    }
    // A part of plain files that leads git elsewhere, or that is a repository by itself, is no worktree's.
    let common = shop.part("shop-1").join("commondir");
    std::fs::write(&common, format!("{}\n", outside.0.join(".git").display())).unwrap();
    let led = |said: Option<(Only, String)>| said.is_some_and(|(_, why)| why.contains("another repository"));
    assert!(led(unheld(&shop, &shop.0)));
    std::fs::remove_file(&common).unwrap();
    std::fs::create_dir(shop.part("shop-1").join("objects")).unwrap();
    assert!(led(unheld(&shop, &shop.0)));
}

#[test]
fn nothing_is_written_behind_a_repository_that_is_a_link_whoever_works_there() {
    let Some(walls) = held() else { return };
    for within in [true, false] {
        let (project, outside) = (project(&["shop-1"]), Project::with(&[]));
        let led = if within { project.0.join("led") } else { outside.0.join("led") };
        std::fs::rename(project.0.join(".git"), &led).unwrap();
        symlink(&led, project.0.join(".git")).unwrap();
        let there = || {
            let mut names: Vec<_> =
                std::fs::read_dir(&led).unwrap().map(|entry| entry.unwrap().file_name()).collect();
            names.sort();
            (names, std::fs::read_dir(led.join("worktrees")).unwrap().count())
        };
        let before = there();
        for work in [project.0.clone(), lane(&project, "shop-1")] {
            for git in [Git::Write, Git::Commit, Git::Read] {
                let (shown, unheld) = planned(&project, git, &work);
                assert_eq!(there(), before, "{git:?}: something was made behind it");
                let unheld = unheld.expect("it is said why");
                assert_eq!(unheld.only, Only::Project);
                assert!(
                    unheld.why.starts_with("`.git` is a link, and has to be a folder of its own"),
                    "{unheld:?}"
                );
                Program::behind(&walls, &shown).cannot(&[
                    ("the link".into(), format!("ln -sfn /tmp '{}'", project.0.join(".git").display())),
                    ("behind it".into(), format!("echo x > '{}'", led.join("config").display())),
                ]);
            }
        }
    }
}

#[test]
fn a_repository_whose_settings_cannot_be_read_or_say_that_it_is_bare_is_only_read_and_it_is_said_why() {
    let Some(walls) = held() else { return };
    let config = "[core]\n\trepositoryformatversion = 0\n";
    let bare = "(`core.bare`)";
    for (settings, says) in [
        (format!("{config}\tbare = true\n"), Some(bare)),
        (format!("{config}\tBare = yes # with worktrees beside it\n"), Some(bare)),
        ("[core] bare = 1\n".to_string(), Some(bare)),
        ("[core]\n\tbare\n".to_string(), Some(bare)),
        (format!("{config}\tbare = false ; as nearly every one\n"), None),
        (format!("{config}\tbare =\n[alias]\n\tbare = !true\n"), None),
        ("unreadable".to_string(), Some("(`.git/config`) could not be read")),
    ] {
        let project = project(&["shop-1"]);
        let at = its(&project, "config");
        if settings == "unreadable" {
            std::fs::set_permissions(&at, std::fs::Permissions::from_mode(0o000)).unwrap();
            if std::fs::read(&at).is_ok() {
                println!("skipped: whoever runs this may read everything");
                continue;
            }
        } else {
            std::fs::write(&at, &settings).unwrap();
        }
        let (shown, unheld) = planned(&project, Git::Write, &project.0);
        let mut program = Program::behind(&walls, &shown);
        let writes = program.tells(&format!("echo x > '{}'", its(&project, "x").display())).0 == 0;
        assert_eq!(writes, says.is_none(), "{settings}");
        assert_eq!(its(&project, "commondir").exists(), says.is_none(), "{settings}");
        match says {
            Some(says) => {
                let unheld = unheld.expect("it is said why");
                assert!(unheld.only == Only::Repository && unheld.why.contains(says), "{unheld:?}");
                // A card's worktree is worked and committed in all the same.
                if says == bare {
                    let (_, unheld) = planned(&project, Git::Commit, &lane(&project, "shop-1"));
                    assert_eq!(unheld, None);
                }
            }
            None => assert_eq!(unheld, None),
        }
    }
}
