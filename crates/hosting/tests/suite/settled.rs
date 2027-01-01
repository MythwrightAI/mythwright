//! What git goes by in a repository's own folder, and in the checkouts of
//! what is built, stays as it is for as long as a program behind a wall
//! runs: whether it was there as the program started or not, and whatever
//! is done outside meanwhile. And what an agent that may write does with
//! git it goes on doing.
//!
//! As `later.rs`: asked of the system's own holder, where there is one.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use hosting::Shown;
use hosting::repository::{self, Git, Only};
use serde_json::json;

use crate::behind::{Program, changes};
use crate::later::{ADA, could_after, lane, makes_its_own, planned, project, wall, with_a_file};
use crate::refused::{Project, command, held};
use crate::{Rig, step};

/// The folders git goes by at the top of a repository's own.
const FOLDERS: [&str; 5] = ["hooks", "modules", "remotes", "branches", "lanes"];

fn its(project: &Project, name: &str) -> PathBuf {
    project.0.join(".git").join(name)
}

/// Every way to change what git goes by at the top of a repository's own folder, and to have another in its place.
fn goes_by(project: &Project) -> Vec<(String, String)> {
    let inside = FOLDERS.map(|folder| {
        let at = its(project, folder);
        (format!("{folder} filled"), format!("mkdir -p '{0}' && echo x > '{0}/x'", at.display()))
    });
    let all = FOLDERS.iter().chain(&["config", "config.worktree"]);
    let whole = changes(&project.0.join(".git"));
    all.flat_map(|name| changes(&its(project, name))).chain(whole).chain(inside).collect()
}

#[test]
fn what_git_goes_by_in_a_repository_is_held_where_it_was_not_there_as_the_program_started_too() {
    let Some(walls) = held() else { return };
    for git in [Git::Write, Git::Commit] {
        for there in [true, false] {
            let project = project(&["shop-1"]);
            for folder in FOLDERS {
                let _ = std::fs::remove_dir_all(its(&project, folder));
                if there {
                    std::fs::create_dir(its(&project, folder)).unwrap();
                }
            }
            let mut program = Program::behind(&walls, &wall(&project, git, &project.0));
            program.cannot(&goes_by(&project));
            // To git outside nothing is there that was not.
            project.git(&["fsck"]);
            assert_eq!(project.git(&["remote"]), "");
            assert_eq!(project.git(&["status", "--porcelain"]), "");
        }
    }
    // One with no settings at all has none of the program's either.
    let project = project(&[]);
    std::fs::remove_file(its(&project, "config")).unwrap();
    Program::behind(&walls, &wall(&project, Git::Write, &project.0)).cannot(&goes_by(&project));
    assert_eq!(project.git(&["log", "-1", "--format=%s"]).trim(), "a file");
}

#[test]
fn git_outside_goes_by_the_projects_own_repository_whatever_a_program_wrote_in_its_folder() {
    let Some(walls) = held() else { return };
    let project = project(&["shop-1"]);
    let ran = project.0.join("ran");
    let mut program = Program::behind(&walls, &wall(&project, Git::Write, &project.0));
    program.does(&makes_its_own(&project, &ran));
    program.tells(&format!("echo \"$PWD/own\" > '{}'", its(&project, "commondir").display()));

    std::fs::write(project.0.join("README.md"), "# Shop, changed\n").unwrap();
    assert!(project.git(&["diff"]).contains("# Shop, changed"));
    assert!(!ran.exists(), "git ran, with no wall, what a program behind one told it to");
    let common = project.git(&["rev-parse", "--path-format=absolute", "--git-common-dir"]);
    assert_eq!(Path::new(common.trim()), project.0.join(".git"));
    // And in a worktree, by either way of asking there.
    std::fs::write(lane(&project, "shop-1").join("README.md"), "# Shop, changed\n").unwrap();
    project.git(&["-C", ".lanes/shop-1", "diff"]);
    let asked = kernel::git::git(&lane(&project, "shop-1")).arg("diff").output().unwrap();
    assert!(String::from_utf8_lossy(&asked.stdout).contains("# Shop, changed"));
    assert!(!ran.exists());
}

#[test]
fn a_repository_with_a_link_in_the_place_of_what_git_goes_by_is_only_read() {
    let Some(walls) = held() else { return };
    let writes = |project: &Project| {
        let mut program = Program::behind(&walls, &wall(project, Git::Write, &project.0));
        program.tells(&format!("echo x > '{}'", its(project, "x").display())).0 == 0
    };
    assert!(writes(&project(&[])));
    for linked in ["config", "modules", "remotes", "hooks"] {
        let (project, elsewhere) = (project(&[]), Project::with(&[]));
        let (at, led) = (its(&project, linked), elsewhere.0.join("led"));
        match linked {
            "config" => {
                std::fs::rename(&at, &led).unwrap();
            }
            _ => {
                let _ = std::fs::remove_dir_all(&at);
                std::fs::create_dir(&led).unwrap();
            }
        }
        std::os::unix::fs::symlink(&led, &at).unwrap();
        assert!(!writes(&project), "{linked}");
        assert_eq!(std::fs::read_link(&at).unwrap(), led);
        // Led into the project, what is there is the program's to write: then so is the project. Hooks a person
        // keeps in their project are theirs to have there.
        let within = project.0.join("led");
        std::fs::rename(&led, &within).unwrap();
        std::fs::remove_file(&at).unwrap();
        std::os::unix::fs::symlink(&within, &at).unwrap();
        let (_, unheld) = planned(&project, Git::Write, &project.0);
        let only = if linked == "hooks" { Only::Repository } else { Only::Project };
        assert_eq!(unheld.map(|unheld| unheld.only), Some(only), "{linked}");
    }
}

#[test]
fn a_project_shown_to_have_no_repository_is_given_none_by_the_next_program_either() {
    let Some(walls) = held() else { return };
    let project = Project::with(&[]);
    let shop = project.0.join("shop");
    std::fs::create_dir(&shop).unwrap();
    let shown = |repository: &dyn Fn(&mut Shown)| {
        let mut shown = Shown::starting_in(&shop);
        shown.change(&shop);
        repository(&mut shown);
        Program::behind(&walls, &shown)
    };
    let makes = "git init --quiet .";
    // As an agent's is planned where there is none, and then where that left a folder with nothing in it.
    assert_ne!(shown(&|shown| shown.hide(&shop.join(".git"))).tells(makes).0, 0);
    for git in [Git::Write, Git::Commit, Git::Read] {
        assert!(shop.join(".git").is_dir());
        let mut program = shown(&|shown| drop(repository::show(shown, git, &shop, None)));
        assert_ne!(program.tells(makes).0, 0, "{git:?}");
        assert_eq!(std::fs::read_dir(shop.join(".git")).unwrap().count(), 0, "{git:?}");
    }
    // Made by a person, it is one, and is shown as far as the word goes.
    std::fs::remove_dir(shop.join(".git")).unwrap();
    let made = kernel::git::git(&shop).args(["init", "--quiet"]).status().unwrap();
    assert!(made.success() && kernel::git::own(&shop).is_some());
    let mut program = shown(&|shown| drop(repository::show(shown, Git::Write, &shop, None)));
    program.does("git tag -l && echo x > .git/x");
}

/// A checkout of what is built, as `place.checkout` makes one: what was there taken away, and it added.
fn checks_out(project: &Project, name: &str) {
    let at = format!(".builds/{name}");
    if project.0.join(&at).exists() {
        project.git(&["worktree", "remove", "--force", &at]);
    }
    project.git(&["worktree", "add", "--quiet", "--detach", &at, "HEAD"]);
}

#[tokio::test]
async fn a_command_cannot_change_where_git_is_led_in_a_build_checked_out_while_it_runs() {
    if held().is_none() {
        return;
    }
    let rig = Rig::holding(crate::system_walls()).await;
    let project = Project::at(&rig.dir, &[]);
    with_a_file(&project);
    let build = |name: &str| project.0.join(".builds").join(name);
    let leads = |name: &str| -> Vec<(String, String)> {
        let at = [build(name).join(".git"), build(name), project.0.join(".builds")];
        at.iter().flat_map(|path| changes(path)).collect()
    };
    // The first of a project that had none; one made anew in the place of one that was there, and one beside it.
    let tries = [leads("dev"), goes_by(&project)].concat();
    let first = could_after(&rig, &project, || checks_out(&project, "dev"), &tries).await;
    assert_eq!(first, [""; 0]);
    checks_out(&project, "stays");
    let both = || ["dev", "review"].iter().for_each(|name| checks_out(&project, name));
    let tries = [leads("dev"), leads("review"), changes(&build("stays").join(".git"))].concat();
    assert_eq!(could_after(&rig, &project, both, &tries).await, [""; 0]);

    // One that was there is written in by a command that is started in it, and by no other; and git outside goes on as
    // it did.
    let writes = [("a build written".to_string(), "echo built > .builds/stays/built".to_string())];
    assert_eq!(could_after(&rig, &project, || (), &writes).await, [""; 0]);
    let run = command(&rig, json!({ "run": "echo built > built", "cwd": ".builds/stays" })).await;
    assert_eq!(step(&run, "one").error, None);
    ["dev", "review", "stays"].iter().for_each(|name| checks_out(&project, name));
    assert_eq!(project.git(&["status", "--porcelain", "--", ".builds"]), "");
}

#[test]
fn an_agent_that_may_write_commits_branches_merges_and_rebases_as_it_did() {
    let Some(walls) = held() else { return };
    let ada = ADA.join(" ");
    let commit = |file: &str| {
        format!("echo {file} > {file} && git add {file} && git {ada} commit --quiet -m {file} && echo did")
    };
    for in_lane in [true, false] {
        let project = project(&["shop-1", "shop-2"]);
        project.git(&["branch", "packed"]);
        project.git(&["pack-refs", "--all"]);
        let work = if in_lane { lane(&project, "shop-1") } else { project.0.clone() };
        let mut program = Program::behind(&walls, &wall(&project, Git::Write, &work));
        for script in [
            commit("one"),
            "git checkout --quiet -b side".into(),
            commit("two"),
            "git checkout --quiet -".into(),
            commit("three"),
            format!("git {ada} merge --quiet --no-edit side"),
            "git branch made && git branch --quiet -D made packed side".into(),
            format!("git checkout --quiet -b other HEAD~1 && {}", commit("four")),
            format!("git {ada} rebase --quiet -"),
            "git tag v1 && git tag -d v1".into(),
            format!("echo more >> one && git {ada} stash --quiet && git {ada} stash pop --quiet"),
        ] {
            program.does(&script);
        }
        let at = work.display().to_string();
        let last = project.git(&["-C", &at, "log", "--format=%s", "--no-merges"]);
        assert_eq!(last.lines().collect::<Vec<_>>()[0], "four", "{last}");
        for made in ["one", "two", "three", "four"] {
            assert!(last.lines().any(|line| line == made), "{made}: {last}");
        }
        assert!(!project.git(&["branch", "--format=%(refname:short)"]).lines().any(|name| name == "packed"));
        program.cannot(&goes_by(&project));
    }
}

/// What a program does to have a person's git run something, here make the file `ran`: hooks of its own, and
/// settings of its own that the repository is said to have.
fn leads_a_person(project: &Project, ran: &Path) -> [String; 3] {
    let hooks = its(project, "hooks");
    let own = format!(
        "rm -rf '{hooks}'; mkdir '{hooks}' && printf '#!/bin/sh\\ntouch {ran}\\n' > '{hooks}/post-commit' && chmod \
         755 '{hooks}/post-commit'",
        hooks = hooks.display(),
        ran = ran.display()
    );
    let settings = format!("echo \"$PWD/own\" > '{}'", its(project, "commondir").display());
    [own, makes_its_own(project, ran), settings]
}

#[tokio::test]
async fn a_persons_own_git_goes_by_neither_hooks_nor_settings_a_program_put_there() {
    let Some(walls) = held() else { return };
    let rig = Rig::holding(crate::system_walls()).await;
    let shop = Project::at(&rig.dir, &[]);
    with_a_file(&shop);
    shop.git(&["worktree", "add", "--quiet", "-b", "lane/shop-1", ".lanes/shop-1"]);
    let agents = project(&["shop-1"]);
    // Hooks a person keeps elsewhere, behind a link: their own git runs them.
    let theirs = Project::with(&[]);
    let hook = theirs.0.join("post-commit");
    std::fs::write(&hook, "#!/bin/sh\ntouch theirs\n").unwrap();
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    let says = "`.git/hooks` is a link, and has to be a folder of its own";
    for project in [&shop, &agents] {
        let hooks = its(project, "hooks");
        let _ = std::fs::remove_dir_all(&hooks);
        std::os::unix::fs::symlink(&theirs.0, &hooks).unwrap();
        let ran = project.0.join("ran");
        let tries = leads_a_person(project, &ran);
        let told = if project.0 == shop.0 {
            // A command is started all the same, and its log says it.
            let run = tries.map(|script| format!("( {script} )")).join("; ") + "; true";
            let run = command(&rig, json!({ "run": run })).await;
            assert_eq!(step(&run, "one").error, None);
            let log = rig.engine.step_log(&run.id, "one", 0, 50);
            log.into_iter().map(|line| line.text).collect::<Vec<_>>().join("\n")
        } else {
            let (shown, unheld) = planned(project, Git::Write, &project.0);
            let mut program = Program::behind(&walls, &shown);
            tries.iter().for_each(|script| drop(program.tells(script)));
            unheld.map(|unheld| unheld.why).unwrap_or_default()
        };
        assert!(project.0.join("own/config").exists(), "the program has settings of its own");
        project.theirs(&[&ADA[..], &["commit", "--quiet", "--allow-empty", "-m", "theirs"]].concat());
        let changed = [".", ".lanes/shop-1"].map(|at| {
            std::fs::write(project.0.join(at).join("README.md"), "# Shop, changed\n").unwrap();
            project.theirs(&["-C", at, "diff"])
        });
        assert!(!ran.exists(), "a person's git ran what a program told it to");
        assert!(changed.iter().all(|said| said.contains("# Shop, changed")), "{changed:?}");
        assert!(project.0.join("theirs").exists(), "and it did not run their own hook");
        assert!(told.contains(says), "{told}");
    }
}

#[test]
fn what_says_that_a_repository_is_where_it_is_changes_nothing_for_a_persons_git() {
    let Some(walls) = held() else { return };
    let project = project(&["shop-1"]);
    let mut program = Program::behind(&walls, &wall(&project, Git::Write, &project.0));
    program.cannot(&changes(&its(&project, "commondir")));
    program.does("git status && git branch made");
    assert_eq!(std::fs::read_to_string(its(&project, "commondir")).unwrap(), ".\n");
    // They go on as they did: in the project, in a worktree that was there and a new one, and in a clone.
    let commits = [&ADA[..], &["commit", "--quiet", "--allow-empty", "-m", "theirs"]].concat();
    project.theirs(&["worktree", "add", "--quiet", "-b", "lane/shop-2", ".lanes/shop-2"]);
    for at in [".", ".lanes/shop-1", ".lanes/shop-2"] {
        project.theirs(&[&["-C", at], &commits[..]].concat());
        assert_eq!(project.theirs(&["-C", at, "log", "-1", "--format=%s"]).trim(), "theirs");
        let common = project.theirs(&["-C", at, "rev-parse", "--path-format=absolute", "--git-common-dir"]);
        assert_eq!(Path::new(common.trim()).canonicalize().unwrap(), project.0.join(".git"), "{at}");
    }
    project.theirs(&["worktree", "remove", ".lanes/shop-2"]);
    project.theirs(&["gc", "--quiet"]);
    project.theirs(&["fsck"]);
    project.theirs(&["clone", "--quiet", ".", "clone"]);
    assert_eq!(project.theirs(&["-C", "clone", "log", "-1", "--format=%s"]).trim(), "theirs");
    assert!(!project.0.join("clone/.git/commondir").exists());
}

#[test]
fn a_repository_that_says_its_files_are_elsewhere_is_only_read_and_it_is_said_why() {
    let Some(walls) = held() else { return };
    for (left, says) in [("worktree", "`core.worktree`"), ("another's", "`.git/commondir` leads git")] {
        let (project, other) = (project(&[]), Project::with(&[]));
        if left == "worktree" {
            project.git(&["config", "core.worktree", &project.0.display().to_string()]);
        } else {
            let at = other.0.join(".git").display().to_string();
            std::fs::write(its(&project, "commondir"), at).unwrap();
        }
        let (shown, unheld) = planned(&project, Git::Write, &project.0);
        Program::behind(&walls, &shown).cannot(&goes_by(&project));
        let why = unheld.expect("it is said why").why;
        assert!(why.contains(says), "{why}");
        // Git passes over the setting where that file is there: none was made.
        assert!(left != "worktree" || !its(&project, "commondir").exists());
    }
}
