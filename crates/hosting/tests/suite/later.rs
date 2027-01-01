//! What git goes by in a worktree that is made while a program runs: as
//! far behind its wall as that of one that was there when it started. The
//! daemon asks git in that worktree next, with no wall, and git runs what
//! the settings it is led to name.
//!
//! What is asked here is what the system's own holder does, so these need
//! one, and say so where there is none. Unix's alone, as `walls.rs` is.
#![cfg(unix)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use hosting::Shown;
use hosting::repository::{self, Git, Only, Unheld};
use runner::Apply;
use serde_json::json;

use crate::behind::{Program, changes};
use crate::plan::{plan, step as decided};
use crate::refused::{Project, command, held};
use crate::{Rig, line, step};

pub(crate) const ADA: [&str; 4] = ["-c", "user.name=Ada", "-c", "user.email=ada@example.invalid"];

/// What git goes by in the worktree of `lane`: what says where its
/// repository is, its settings, and the folders those are in.
fn goes_by(project: &Project, lane: &str) -> Vec<(String, String)> {
    let part = project.part(lane);
    let files = ["commondir", "gitdir", "config.worktree"].map(|file| part.join(file));
    let folders = [part.clone(), project.0.join(".git/worktrees"), project.part(".kept/locked")];
    files.iter().chain(&folders).flat_map(|path| changes(path)).collect()
}

/// A project with one file committed, and a worktree for each of `lanes` on a branch of its own.
pub(crate) fn project(lanes: &[&str]) -> Project {
    let project = Project::with(&[]);
    with_a_file(&project);
    lanes.iter().for_each(|lane| add(&project, lane));
    project
}

pub(crate) fn with_a_file(project: &Project) {
    std::fs::write(project.0.join("README.md"), "# Shop\n").unwrap();
    project.git(&["add", "README.md"]);
    project.git(&[&ADA[..], &["commit", "--quiet", "-m", "a file"]].concat());
}

pub(crate) fn lane(project: &Project, lane: &str) -> PathBuf {
    project.0.join(".lanes").join(lane)
}

fn add(project: &Project, lane: &str) {
    let (branch, at) = (format!("lane/{lane}"), format!(".lanes/{lane}"));
    project.git(&["worktree", "add", "--quiet", "-B", &branch, &at]);
}

fn remove(project: &Project, lane: &str) {
    project.git(&["worktree", "remove", "--force", &format!(".lanes/{lane}")]);
}

/// Commits in `lane` from outside the wall, as the daemon does.
fn commit(project: &Project, at: &str) {
    std::fs::write(lane(project, at).join("work.md"), "work\n").unwrap();
    let at = lane(project, at).display().to_string();
    project.git(&["-C", &at, "add", "-A"]);
    project.git(&[&["-C", &at], &ADA[..], &["commit", "--quiet", "-m", "outside"]].concat());
}

/// The wall of an agent that may do `git`, working in `work` of the project.
pub(crate) fn wall(project: &Project, git: Git, work: &Path) -> Shown {
    planned(project, git, work).0
}

/// The same, with what of it is only read against that, and why.
pub(crate) fn planned(project: &Project, git: Git, work: &Path) -> (Shown, Option<Unheld>) {
    let own = work != project.0;
    let mut shown = Shown::starting_in(work);
    let whole = if own {
        shown.read(&project.0);
        shown.change(work);
        None
    } else {
        repository::show_whole(&mut shown, &project.0)
    };
    let git = if whole.is_some() { git.min(Git::Read) } else { git };
    let of_it = repository::show(&mut shown, git, &project.0, own.then_some(work));
    (shown, whole.or(of_it))
}

/// A repository of the program's own, at `own` in the folder it works in,
/// whose settings have git run something: here, make the file `ran`.
pub(crate) fn makes_its_own(project: &Project, ran: &Path) -> String {
    format!(
        "mkdir own && for its in HEAD config objects refs; do cp -r '{git}'/$its own/; done && \
         printf '[diff]\\n\\texternal = \"touch {ran}; true\"\\n' >> own/config",
        git = project.0.join(".git").display(),
        ran = ran.display()
    )
}

/// Git is asked outside what was changed in the lane `at`, as the daemon
/// asks it: it does not make the file `ran`, and goes by the project's own
/// repository.
fn asked_outside(project: &Project, at: &str, ran: &Path) {
    std::fs::write(lane(project, at).join("README.md"), "# Shop, changed\n").unwrap();
    let at = lane(project, at).display().to_string();
    project.git(&["-C", &at, "diff"]);
    assert!(!ran.exists(), "git ran, with no wall, what a program behind one told it to");
    let common = project.git(&["-C", &at, "rev-parse", "--path-format=absolute", "--git-common-dir"]);
    assert_eq!(Path::new(common.trim()), project.0.join(".git"));
}

#[test]
fn a_program_that_may_write_cannot_lead_git_elsewhere_in_a_worktree_made_while_it_runs() {
    let Some(walls) = held() else { return };
    let project = project(&["shop-1"]);
    let ran = project.0.join("ran");
    let mut program = Program::behind(&walls, &wall(&project, Git::Write, &lane(&project, "shop-1")));
    add(&project, "shop-2");

    // Settings of its own, and the new worktree told that they are its repository's.
    program.does(&makes_its_own(&project, &ran));
    let part = project.part("shop-2");
    program.tells(&format!("echo \"$PWD/own\" > '{}'", part.join("commondir").display()));
    asked_outside(&project, "shop-2", &ran);

    program.cannot(&goes_by(&project, "shop-2"));
    program.cannot(&goes_by(&project, "shop-1"));
}

#[test]
fn it_goes_on_committing_and_git_outside_goes_on_adding_and_taking_worktrees_away() {
    let Some(walls) = held() else { return };
    let project = project(&["shop-1", "shop-2", "shop-3"]);
    let mut program = Program::behind(&walls, &wall(&project, Git::Write, &project.0));
    let commits = |at: &Path| {
        format!(
            "git -C '{}' {} commit --quiet --allow-empty -m inside && git -C '{}' branch -f made",
            at.display(),
            ADA.join(" "),
            at.display()
        )
    };
    let last = |at: &Path| {
        let at = at.display().to_string();
        project.git(&["-C", &at, "log", "-1", "--format=%s"]).trim().to_string()
    };
    // Each where it works: one in the project commits there and in no lane, and one in a lane does so there.
    let first = lane(&project, "shop-1");
    program.cannot(&[("a commit in a lane".into(), commits(&first))]);
    assert_eq!(last(&first), "a file");
    let mut in_the_lane = Program::behind(&walls, &wall(&project, Git::Write, &first));
    for (program, at) in [(&mut program, &project.0), (&mut in_the_lane, &first)] {
        program.does(&commits(at));
        assert_eq!(last(at), "inside");
    }
    drop(in_the_lane);

    // One made as it runs is used from outside, and taken away again, as is one that was there.
    add(&project, "shop-4");
    commit(&project, "shop-4");
    assert_eq!(last(&lane(&project, "shop-4")), "outside");
    commit(&project, "shop-2");
    remove(&project, "shop-4");
    remove(&project, "shop-2");
    assert!(!project.part("shop-4").exists() && !project.part("shop-2").exists());
    // One is put in another's place, as the way that is kept of several is.
    project.git(&["worktree", "move", ".lanes/shop-3", ".lanes/shop-2"]);
    commit(&project, "shop-2");
    program.cannot(&goes_by(&project, "shop-3"));

    // One made again under a name that was there is no more its to change than any other.
    remove(&project, "shop-2");
    add(&project, "shop-3");
    program.cannot(&goes_by(&project, "shop-3"));
    // Nor is the first made after all have gone, which git keeps in a folder it takes away with the last.
    remove(&project, "shop-3");
    remove(&project, "shop-1");
    add(&project, "shop-5");
    program.cannot(&goes_by(&project, "shop-5"));
    program.does(&commits(&project.0));
}

#[test]
fn a_worktree_made_where_there_was_none_is_held_too_and_git_passes_over_what_holds_it() {
    let Some(walls) = held() else { return };
    for git in [Git::Write, Git::Commit] {
        let project = project(&[]);
        let mut program = Program::behind(&walls, &wall(&project, git, &project.0));
        add(&project, "shop-1");
        program.cannot(&goes_by(&project, "shop-1"));
        program.cannot(&changes(&lane(&project, "shop-1").join(".git")));
        program.cannot(&changes(&lane(&project, "shop-1")));
        program.cannot(&changes(&project.0.join(".lanes")));

        // What keeps the folder there is no worktree to git, is not cleared up by it, and is nothing to commit.
        assert_eq!(project.git(&["worktree", "list"]).lines().count(), 2);
        assert_eq!(project.git(&["worktree", "prune", "--verbose"]), "");
        remove(&project, "shop-1");
        project.git(&["worktree", "prune"]);
        project.git(&["gc", "--quiet", "--prune=now"]);
        project.git(&["fsck"]);
        assert_eq!(project.git(&["worktree", "list"]).lines().count(), 1);
        assert_eq!(project.git(&["status", "--porcelain"]), "");
        assert!(project.part(".kept/locked").is_file());
    }
}

#[test]
fn a_link_among_the_worktrees_shows_nothing_of_where_it_leads() {
    let Some(walls) = held() else { return };
    let project = project(&["shop-1"]);
    let elsewhere = Project::with(&[]);
    std::fs::write(elsewhere.0.join("commondir"), "x").unwrap();
    std::fs::write(elsewhere.0.join("gitdir"), "x").unwrap();
    std::os::unix::fs::symlink(&elsewhere.0, project.part("led")).unwrap();
    let mut program = Program::behind(&walls, &wall(&project, Git::Write, &project.0));
    program.cannot(&[("read".into(), format!("cat '{}'", elsewhere.0.join("commondir").display()))]);

    // Nor is a link followed where the folders are made that a wall holds, which is done with no wall: a list of
    // worktrees that is one is not held, and the repository is only read then.
    let other = self::project(&[]);
    std::os::unix::fs::symlink(&elsewhere.0, other.0.join(".git/worktrees")).unwrap();
    std::fs::create_dir(other.0.join(".lanes")).unwrap();
    std::os::unix::fs::symlink(elsewhere.0.join("made"), other.0.join(".lanes/.gitignore")).unwrap();
    let mut program = Program::behind(&walls, &wall(&other, Git::Write, &other.0));
    program.cannot(&[("write".into(), format!("echo x > '{}'", other.0.join(".git/x").display()))]);
    assert!(!elsewhere.0.join(".kept").exists() && !elsewhere.0.join("made").exists());
}

/// Runs a command of the project that waits until a card has been given a
/// lane, and then does `tries`: what of them it could do.
async fn could(rig: &Rig, project: &Project, new: &str, tries: &[(String, String)]) -> Vec<String> {
    could_after(rig, project, || add(project, new), tries).await
}

/// The same, with whatever is done outside `meanwhile`.
pub(crate) async fn could_after(
    rig: &Rig,
    project: &Project,
    meanwhile: impl FnOnce(),
    tries: &[(String, String)],
) -> Vec<String> {
    let go = project.0.join("go");
    assert!(Command::new("mkfifo").arg(&go).status().unwrap().success());
    let tried = tries.iter().enumerate().map(|(n, (_, script))| {
        // Each in a shell of its own: one it cannot do ends nothing else.
        format!("( {script} ) 2>/dev/null && echo could {n}\n")
    });
    std::fs::write(project.0.join("tries.sh"), tried.collect::<String>()).unwrap();
    let run = "echo it is up; read -r told < go; sh tries.sh; true";
    let mut lines = rig.lines();
    let plan = plan("sh", &[], vec![decided("one", "shell", json!({ "run": run }))], json!({}));
    let asked = rig.request(plan, json!({}));
    let applied = rig.engine.apply(Apply { project: Some("shop".into()), ..asked }).await.unwrap();
    line(&mut lines, "it is up").await;
    meanwhile();
    // Opened to read too, so that this waits for nobody; and held until the command has read it.
    let mut told = std::fs::OpenOptions::new().read(true).write(true).open(&go).unwrap();
    writeln!(told, "go").unwrap();
    let run = rig.finished(&applied).await;
    std::fs::remove_file(go).unwrap();
    assert_eq!(step(&run, "one").error, None);
    let said = step(&run, "one").output["stdout"].as_str().unwrap().to_string();
    let which = said.lines().filter_map(|line| line.strip_prefix("could ")?.parse::<usize>().ok());
    which.map(|n| tries[n].0.clone()).collect()
}

#[tokio::test]
async fn a_command_cannot_change_what_git_goes_by_in_a_lane_a_card_is_given_while_it_runs() {
    if held().is_none() {
        return;
    }
    let rig = Rig::holding(crate::system_walls()).await;
    let project = Project::at(&rig.dir, &[]);
    with_a_file(&project);
    let all = |new: &str| -> Vec<(String, String)> {
        let folders = [lane(&project, new).join(".git"), lane(&project, new), project.0.join(".lanes")];
        goes_by(&project, new).into_iter().chain(folders.iter().flat_map(|path| changes(path))).collect()
    };
    // The first lane of a project that had none, and one beside another.
    assert_eq!(could(&rig, &project, "shop-1", &all("shop-1")).await, [""; 0]);
    let ran = project.0.join("ran");
    let leads = format!(
        "{} && echo \"gitdir: $PWD/own\" > '{}'",
        makes_its_own(&project, &ran),
        lane(&project, "shop-2").join(".git").display()
    );
    let tries = [vec![("led".to_string(), leads)], all("shop-2")].concat();
    assert_eq!(could(&rig, &project, "shop-2", &tries).await, [""; 0]);
    asked_outside(&project, "shop-2", &ran);

    // It writes and commits in the project, where it works, and not in a lane that is there, which it only reads.
    let does = |what: &str, script: String| (what.to_string(), script);
    let ada = ADA.join(" ");
    let commits = format!("git {ada} commit --quiet --allow-empty -m inside");
    let tries = [
        does("the project written", "echo built > built".into()),
        does("a lane written", "echo built > .lanes/shop-1/built".into()),
        does("the project committed", commits.clone()),
        does("a lane committed", format!("cd .lanes/shop-1 && {commits}")),
    ];
    let expected = ["the project written", "the project committed"];
    assert_eq!(could(&rig, &project, "shop-3", &tries).await, expected);
    // The way to do that is a command that is started in the lane.
    let run = format!("echo built > built && git add built && {commits}");
    let run = command(&rig, json!({ "run": run, "cwd": ".lanes/shop-1" })).await;
    assert_eq!(step(&run, "one").error, None);
    let [first, third] = ["shop-1", "shop-3"].map(|at| lane(&project, at).display().to_string());
    assert_eq!(project.git(&["-C", &first, "log", "-1", "--format=%s"]).trim(), "inside");
    // And each lane is git's to take away from outside.
    commit(&project, "shop-3");
    assert_eq!(project.git(&["-C", &third, "log", "-1", "--format=%s"]).trim(), "outside");
    ["shop-1", "shop-2", "shop-3"].iter().for_each(|at| remove(&project, at));
    assert_eq!(project.git(&["worktree", "list"]).lines().count(), 1);
}

/// Has `what` be at `path` before a program is started, where a folder is to be.
fn puts(what: &str, path: &Path, elsewhere: &Path) {
    match what {
        "a link" => std::os::unix::fs::symlink(elsewhere, path).unwrap(),
        "a link to nothing" => std::os::unix::fs::symlink(elsewhere.join("nothing"), path).unwrap(),
        _ => std::fs::write(path, "in the way\n").unwrap(),
    }
}

/// Every way to change what is at `at`, and to have a folder or a link of the program's own there.
fn put_there(at: &Path) -> Vec<(String, String)> {
    let at_is = at.display();
    let made = format!("rm -f '{at_is}'; mkdir '{at_is}' && test ! -L '{at_is}'");
    let led = format!("mkdir -p /tmp/own && ln -sfn /tmp/own '{at_is}'");
    let mut ways = changes(at);
    // Written, a link is as it was: what it leads to is another matter.
    ways.retain(|(how, _)| !(at.is_symlink() && how.ends_with(" written")));
    [ways, vec![("a folder of its own".into(), made), ("a link of its own".into(), led)]].concat()
}

#[test]
fn a_folder_that_worktrees_are_made_in_is_not_in_the_way_as_somebody_makes_it() {
    let project = Project::with(&[]);
    let at = project.0.join(".lanes");
    let looked = std::sync::atomic::AtomicBool::new(false);
    let done = || looked.load(std::sync::atomic::Ordering::Relaxed);
    let refused = std::thread::scope(|all| {
        // It comes and goes, so that it is made between one look and the next again and again.
        all.spawn(|| {
            while !done() {
                std::fs::create_dir(&at).unwrap();
                std::fs::remove_dir(&at).unwrap();
            }
        });
        let refused = (0..100_000).find_map(|_| repository::is_apart(&project.0, ".lanes").err());
        looked.store(true, std::sync::atomic::Ordering::Relaxed);
        refused
    });
    assert_eq!(refused, None);
}

#[tokio::test]
async fn a_link_or_a_file_where_worktrees_are_made_is_no_programs_to_replace_and_whoever_is_stopped_is_told_why()
 {
    let Some(walls) = held() else { return };
    let rig = Rig::holding(crate::system_walls()).await;
    let shop = Project::at(&rig.dir, &[]);
    with_a_file(&shop);
    for name in [".lanes", ".builds"] {
        for what in ["a link", "a link to nothing", "a file"] {
            let elsewhere = Project::with(&[]);
            std::fs::write(elsewhere.0.join("secret"), "theirs\n").unwrap();
            let before = std::fs::read_dir(&elsewhere.0).unwrap().count();
            let is = if what == "a file" { "a file" } else { "a link" };
            let says =
                format!("`{name}` in the project is {is}, and has to be a folder of the project's own");

            let project = project(&[]);
            let at = project.0.join(name);
            puts(what, &at, &elsewhere.0);
            let (shown, unheld) = planned(&project, Git::Write, &project.0);
            let mut program = Program::behind(&walls, &shown);
            program.cannot(&put_there(&at));
            program.cannot(&[
                ("the project written".into(), "echo x > written".into()),
                ("behind it".into(), format!("cat '{}/secret'", at.display())),
            ]);
            let unheld = unheld.unwrap_or_else(|| panic!("{name}, {what}: nobody is told"));
            assert_eq!(unheld.only, Only::Project);
            assert!(unheld.why.starts_with(&says), "{}", unheld.why);

            // A command is not started, and its step says why.
            let at = shop.0.join(name);
            let _ = std::fs::remove_dir_all(&at);
            puts(what, &at, &elsewhere.0);
            let run = command(&rig, json!({ "run": "echo began > began" })).await;
            let why = step(&run, "one").error.clone().unwrap_or_default();
            assert!(why.contains("is not started") && why.contains(&says), "{name}, {what}: {why}");
            assert!(!shop.0.join("began").exists());
            std::fs::remove_file(&at).unwrap();

            // Nothing was made behind it, and what was there is left.
            assert_eq!(std::fs::read_dir(&elsewhere.0).unwrap().count(), before, "{name}, {what}");
        }
    }
    // With none in the way both are made, and the command is started.
    let run = command(&rig, json!({ "run": "echo began > began" })).await;
    assert_eq!(step(&run, "one").error, None);
    assert!([".lanes", ".builds"].iter().all(|name| shop.0.join(name).is_dir()));
}

/// Moves the file `at` to `led`, in the project, and puts a link to it in its place, as a program once could.
fn behind_a_link(at: &Path, led: &Path) {
    std::fs::rename(at, led).unwrap();
    std::os::unix::fs::symlink(led, at).unwrap();
}

#[tokio::test]
async fn a_link_in_the_place_of_a_file_git_goes_by_in_a_worktree_is_not_taken_for_the_file() {
    let Some(walls) = held() else { return };
    let rig = Rig::holding(crate::system_walls()).await;
    let shop = Project::at(&rig.dir, &[]);
    with_a_file(&shop);
    add(&shop, "shop-1");
    let files = |project: &Project| {
        let part = project.part("shop-1");
        let kept = project.part(".kept/locked");
        [lane(project, "shop-1").join(".git"), part.join("commondir"), part.join("gitdir"), kept]
    };
    for nth in 0..4 {
        let project = project(&["shop-1"]);
        planned(&project, Git::Write, &project.0);
        let (at, led) = (files(&project)[nth].clone(), project.0.join("led"));
        let name = at.strip_prefix(&project.0).unwrap().display().to_string();
        behind_a_link(&at, &led);
        for work in [project.0.clone(), lane(&project, "shop-1")] {
            let (shown, unheld) = planned(&project, Git::Write, &work);
            let mut program = Program::behind(&walls, &shown);
            program.cannot(&put_there(&at));
            // Nor what it leads to, which is as good: git outside goes by that. What keeps the list there says nothing.
            if nth < 3 {
                program.cannot(&goes_by(&project, "shop-1"));
                program.cannot(&changes(&led));
            }
            let why = unheld.unwrap_or_else(|| panic!("{name}: nobody is told")).why;
            assert!(
                why.starts_with(&format!("`{name}` is a link, and has to be a file of its own")),
                "{why}"
            );
        }
        assert_eq!(std::fs::read_link(&at).unwrap(), led);

        let (at, led) = (files(&shop)[nth].clone(), shop.0.join("led"));
        behind_a_link(&at, &led);
        let run = command(&rig, json!({ "run": "echo began > began" })).await;
        let why = step(&run, "one").error.clone().unwrap_or_default();
        assert!(why.contains(&format!("is not started: `{name}` is a link")), "{name}: {why}");
        assert!(!shop.0.join("began").exists());
        // Put right, it is started, and writes where it works: in the project, or in the lane.
        std::fs::rename(&led, &at).unwrap();
        for cwd in [".", ".lanes/shop-1"] {
            let run = command(&rig, json!({ "run": "echo built > built", "cwd": cwd })).await;
            assert_eq!(step(&run, "one").error, None, "{name}, in {cwd}");
        }
    }
}
