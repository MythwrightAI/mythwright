//! A program is given to change the one worktree it works in, and reads the
//! others: a card's tests write in no other card's lane, and a start costs
//! the same however many worktrees a project has.
//!
//! What is asked here is what the system's own holder does, so these need
//! one, and say so where there is none. Unix's alone, as `walls.rs` is.
#![cfg(unix)]

use std::path::{Path, PathBuf};

use hosting::Walls;
use hosting::repository::{Git, Only};
use serde_json::json;

use crate::behind::{Program, changes};
use crate::later::{ADA, lane, planned, project, wall, with_a_file};
use crate::refused::{Project, THEIRS, command, held};
use crate::{Rig, step};

fn adds(project: &Project, at: &str) {
    match at.strip_prefix(".lanes/") {
        Some(item) => project.git(&["worktree", "add", "--quiet", "-B", &format!("lane/{item}"), at]),
        None => project.git(&["worktree", "add", "--quiet", "--detach", at, "HEAD"]),
    };
}

/// Runs `script` as a step that works in `cwd`: what it printed.
async fn works(rig: &Rig, cwd: &str, script: &str) -> String {
    let run = command(rig, json!({ "run": script, "cwd": cwd })).await;
    assert_eq!(step(&run, "one").error, None, "in {cwd}: {script}");
    step(&run, "one").output["stdout"].as_str().unwrap().to_string()
}

/// Which of `tries` a step that works in `cwd` can do.
async fn could(rig: &Rig, cwd: &str, tries: &[(String, String)]) -> Vec<String> {
    let each = tries.iter().enumerate();
    // Each in a shell of its own: one it cannot do ends nothing else.
    let script = each.map(|(n, (_, script))| format!("( {script} ) >/dev/null 2>&1 && echo could {n}\n"));
    let said = works(rig, cwd, &format!("{}true", script.collect::<String>())).await;
    let which = said.lines().filter_map(|line| line.strip_prefix("could ")?.parse::<usize>().ok());
    which.map(|n| tries[n].0.clone()).collect()
}

/// Every way to change the worktree `at` of the project, its part, and what git goes by in them.
fn of(project: &Project, at: &str) -> Vec<(String, String)> {
    let (worktree, part) = (project.0.join(at), project.part(at.rsplit_once('/').unwrap().1));
    let ada = ADA.join(" ");
    let mut all = vec![
        (format!("{at}: a new file"), format!("echo x > '{}'", worktree.join("new").display())),
        (format!("{at}: a new file in its part"), format!("echo x > '{}'", part.join("new").display())),
        (
            format!("{at}: a commit"),
            format!("git -C '{}' {ada} commit --quiet --allow-empty -m other", worktree.display()),
        ),
    ];
    for name in ["README.md", ".git"] {
        all.extend(changes(&worktree.join(name)));
    }
    for name in ["HEAD", "commondir", "gitdir", "config.worktree", "index"] {
        all.extend(changes(&part.join(name)));
    }
    all
}

/// What is in the worktree `at` and in its part, each file with what it says.
fn is(project: &Project, at: &str) -> Vec<(PathBuf, Vec<u8>)> {
    let mut all = Vec::new();
    let mut folders = vec![project.0.join(at), project.part(at.rsplit_once('/').unwrap().1)];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap().map(Result::unwrap) {
            match entry.path() {
                at if at.is_dir() => folders.push(at),
                at => all.push((at.clone(), std::fs::read(at).unwrap())),
            }
        }
    }
    all.sort();
    all
}

#[tokio::test]
async fn what_is_laid_for_a_program_does_not_grow_with_the_projects_worktrees() {
    let Some(walls) = held() else { return };
    // The holder, which writes down how many words the first is told: with them are the other two's.
    let beside = Project::with(&[]);
    let (holder, counts) = (beside.0.join("holder"), beside.0.join("counts"));
    let script = format!(
        "#!/bin/sh\ncase \" $* \" in *' /.wall '*) [ -d '{at}' ] && echo $# >> '{at}/counts' ;; esac\nexec \
         /usr/bin/bwrap \"$@\"\n",
        at = beside.0.display()
    );
    crate::walls::program(&holder, &script);
    let rig = Rig::holding(Walls::Held(holder)).await;
    let project = Project::at(&rig.dir, &[]);
    with_a_file(&project);
    std::fs::create_dir(project.0.join("src")).unwrap();
    std::fs::write(project.0.join("src/in"), "x\n").unwrap();
    project.git(&["add", "src"]);
    project.git(&[&ADA[..], &["commit", "--quiet", "-m", "a folder"]].concat());

    // Left out of it: what a table keeps private, which is hidden in each lane, and settings of a worktree's own
    // (`config.worktree`), which are covered in each part that has them. There is neither here: an empty file of
    // that name, which the wall of whoever worked in one leaves, is none.
    let mut counted = Vec::new();
    let mut there = 0;
    for many in [2, 20] {
        for nth in there..many / 2 {
            adds(&project, &format!(".lanes/shop-{nth}"));
            adds(&project, &format!(".builds/dev-{nth}"));
            for name in [format!("shop-{nth}"), format!("dev-{nth}")] {
                std::fs::write(project.part(&name).join("config.worktree"), "").unwrap();
            }
        }
        there = many / 2;
        let mut told = Vec::new();
        for cwd in [".lanes/shop-0", ".lanes/shop-0/src", ".builds/dev-0", ".builds/dev-0/src", ".", "src"] {
            let _ = std::fs::remove_file(&counts);
            works(&rig, cwd, "true").await;
            let said = std::fs::read_to_string(&counts).unwrap();
            told.push((format!("a command in {cwd}"), said.trim().parse::<usize>().unwrap()));
        }
        for git in [Git::Write, Git::Commit, Git::Read, Git::Off] {
            for work in [project.0.clone(), lane(&project, "shop-0"), project.0.join(".builds/dev-0")] {
                let args = walls.held(&wall(&project, git, &work)).unwrap();
                told.push((format!("an agent on {} in {}", git.word(), work.display()), args.len()));
            }
        }
        counted.push(told);
    }
    // Each that is not the same, and none.
    let grown: Vec<_> = counted[0].iter().zip(&counted[1]).filter(|(few, many)| few != many).collect();
    assert!(grown.is_empty(), "with 2 and with 20 worktrees: {grown:#?}");
}

#[tokio::test]
async fn a_command_writes_and_commits_in_the_worktree_it_works_in_and_changes_nothing_in_any_other() {
    if held().is_none() {
        return;
    }
    let rig = Rig::holding(crate::system_walls()).await;
    let project = Project::at(&rig.dir, &[]);
    with_a_file(&project);
    let all = [".lanes/shop-1", ".lanes/shop-2", ".builds/dev", ".builds/review"];
    all.iter().for_each(|at| adds(&project, at));
    let commits = format!(
        "echo built > built && git add built && git {} commit --quiet -m inside && pwd",
        ADA.join(" ")
    );
    // In it, and in a folder of it; the project itself is a command's to change wherever it works.
    for (cwd, its) in [
        (".lanes/shop-1", Some(".lanes/shop-1")),
        (".lanes/shop-1/src", Some(".lanes/shop-1")),
        (".builds/dev", Some(".builds/dev")),
        (".builds/dev/src", Some(".builds/dev")),
        (".", None),
        ("src", None),
    ] {
        std::fs::create_dir_all(project.0.join(cwd)).unwrap();
        let others: Vec<&str> = all.into_iter().filter(|at| Some(*at) != its).collect();
        let before: Vec<_> = others.iter().map(|at| is(&project, at)).collect();
        works(&rig, cwd, &commits).await;
        let at = project.0.join(its.unwrap_or(".")).display().to_string();
        assert_eq!(project.git(&["-C", &at, "log", "-1", "--format=%s"]).trim(), "inside", "{cwd}");
        assert_eq!(project.git(&["-C", &at, "status", "--porcelain", "--", "built"]), "", "{cwd}");

        let tries: Vec<_> = others.iter().flat_map(|at| of(&project, at)).collect();
        assert_eq!(could(&rig, cwd, &tries).await, [""; 0], "in {cwd}");
        for (at, before) in others.iter().zip(before) {
            assert!(is(&project, at) == before, "in {cwd}: something of {at} was changed");
        }
        // What git goes by in its own stays as it is too.
        if let Some(its) = its {
            let part = project.part(its.rsplit_once('/').unwrap().1);
            let held = [project.0.join(its).join(".git"), part.join("commondir"), part.join("gitdir")];
            let tries: Vec<_> = held.iter().flat_map(|at| changes(at)).collect();
            assert_eq!(could(&rig, cwd, &tries).await, [""; 0], "in {cwd}");
        }
        works(&rig, cwd, &format!("echo {cwd} > '{}'", project.0.join("written").display())).await;
    }
}

#[test]
fn an_agent_that_may_write_changes_its_own_lane_and_part_and_nothing_of_another() {
    let Some(walls) = held() else { return };
    let project = project(&["shop-1", "shop-2"]);
    adds(&project, ".builds/dev");
    // A worktree that somebody keeps in the project by another name is its own to whoever works there.
    adds(&project, "kept/apart");
    let ada = ADA.join(" ");
    for (at, others) in [
        (".", vec![".lanes/shop-1", ".lanes/shop-2", ".builds/dev"]),
        (".lanes/shop-1", vec![".lanes/shop-2", ".builds/dev"]),
        ("kept/apart", vec![".lanes/shop-1", ".lanes/shop-2", ".builds/dev"]),
    ] {
        let work = if at == "." { project.0.clone() } else { project.0.join(at) };
        let before: Vec<_> = others.iter().map(|at| is(&project, at)).collect();
        let mut program = Program::behind(&walls, &wall(&project, Git::Write, &work));
        program.does(&format!("echo x > made && git add made && git {ada} commit --quiet -m inside"));
        program.does("git branch side && git tag v1 && git tag -d v1 && git branch -D side");
        others.iter().for_each(|at| program.cannot(&of(&project, at)));
        for (other, before) in others.iter().zip(before) {
            assert!(is(&project, other) == before, "in {at}: something of {other} was changed");
        }
        let at = work.display().to_string();
        assert_eq!(project.git(&["-C", &at, "log", "-1", "--format=%s"]).trim(), "inside", "{at}");
    }
}

#[tokio::test]
async fn from_the_project_a_lane_is_read_with_what_is_not_committed_and_its_scripts_are_started() {
    let Some(walls) = held() else { return };
    let rig = Rig::holding(crate::system_walls()).await;
    let shop = Project::at(&rig.dir, &[]);
    with_a_file(&shop);
    adds(&shop, ".lanes/shop-1");
    let agents = project(&["shop-1"]);
    let reads = "cat .lanes/shop-1/README.md; git -C .lanes/shop-1 status --short; git -C .lanes/shop-1 diff \
                 --stat; sh .lanes/shop-1/check.sh; git worktree list | wc -l";
    for project in [&shop, &agents] {
        let at = lane(project, "shop-1");
        std::fs::write(at.join("README.md"), "# not committed\n").unwrap();
        std::fs::write(at.join("check.sh"), "echo checked\n").unwrap();
        let said = match project.0 == shop.0 {
            true => works(&rig, ".", &format!("({reads}) 2>&1")).await,
            false => Program::behind(&walls, &wall(project, Git::Write, &project.0)).tells(reads).1,
        };
        let lines: Vec<&str> = said.lines().map(str::trim).collect();
        let whole = ["# not committed", "M README.md", "?? check.sh", "checked", "2"];
        whole.iter().for_each(|line| assert!(lines.contains(line), "`{line}` in {said}"));
        assert!(!said.contains("warning") && !said.contains("index.lock"), "{said}");
    }
}

#[tokio::test]
async fn a_worktrees_own_settings_are_read_by_nobody_who_works_elsewhere() {
    let Some(walls) = held() else { return };
    let rig = Rig::holding(crate::system_walls()).await;
    let shop = Project::at(&rig.dir, &[]);
    with_a_file(&shop);
    let agents = project(&[]);
    for project in [&shop, &agents] {
        [".lanes/shop-1", ".lanes/shop-2", ".builds/dev"].iter().for_each(|at| adds(project, at));
        ["shop-1", "shop-2", "dev"].iter().for_each(|name| project.settles(name));
        for at in [".", ".lanes/shop-1", ".builds/dev"] {
            let reads = |name: &str| {
                let file = project.part(name).join("config.worktree").display().to_string();
                let found = format!("grep '{THEIRS}' '{file}'");
                let asked = format!("git config --file '{file}' --get shop.said | grep '{THEIRS}'");
                [(format!("{name}: read"), found), (format!("{name}: asked of git"), asked)]
            };
            let tries: Vec<_> = ["shop-1", "shop-2", "dev"].iter().flat_map(|name| reads(name)).collect();
            if project.0 == shop.0 {
                assert_eq!(could(&rig, at, &tries).await, [""; 0], "a command in {at}");
                continue;
            }
            let work = if at == "." { project.0.clone() } else { project.0.join(at) };
            Program::behind(&walls, &wall(project, Git::Write, &work)).cannot(&tries);
        }
        // They are there as they were.
        for name in ["shop-1", "shop-2", "dev"] {
            let said = std::fs::read_to_string(project.part(name).join("config.worktree")).unwrap();
            assert!(said.contains(THEIRS), "{name}: {said}");
        }
    }
}

#[test]
fn a_worktree_that_goes_as_another_program_starts_is_in_nobodys_way() {
    let Some(walls) = held() else { return };
    let project = project(&["shop-1", "shop-2"]);
    for work in [project.0.clone(), lane(&project, "shop-1")] {
        let shown = wall(&project, Git::Write, &work);
        project.git(&["worktree", "remove", "--force", ".lanes/shop-2"]);
        Program::behind(&walls, &shown).does("git status --short");
        assert!(!project.part("shop-2").exists());
        adds(&project, ".lanes/shop-2");
    }
}

#[test]
fn a_project_named_through_a_link_has_its_own_lane_all_the_same() {
    let Some(walls) = held() else { return };
    let project = project(&["shop-1", "shop-2"]);
    ["shop-1", "shop-2"].iter().for_each(|name| project.settles(name));
    let beside = Project::with(&[]);
    let led = Project(beside.0.join("led"));
    std::os::unix::fs::symlink(&project.0, &led.0).unwrap();
    let work = lane(&project, "shop-1");
    let (shown, unheld) = planned(&led, Git::Write, &work);
    assert_eq!(unheld.map(|unheld| unheld.only), None::<Only>);
    let mut program = Program::behind(&walls, &shown);
    program.does(&format!("git {} commit --quiet --allow-empty -m inside", ADA.join(" ")));
    program.cannot(&of(&project, ".lanes/shop-2"));
    drop(program);
    let at = work.display().to_string();
    assert_eq!(project.git(&["-C", &at, "log", "-1", "--format=%s"]).trim(), "inside");
    // Taken away as a link, before the project is.
    std::fs::remove_file(&led.0).unwrap();
    assert!(Path::new(&project.0).is_dir());
}
