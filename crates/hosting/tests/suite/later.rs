//! What git goes by in a worktree that is made while a program runs: as
//! far behind its wall as that of one that was there when it started. The
//! daemon asks git in that worktree next, with no wall, and git runs what
//! the settings it is led to name.
//!
//! What is asked here is what the system's own holder does, so these need
//! one, and say so where there is none. Unix's alone, as `walls.rs` is.
#![cfg(unix)]

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use hosting::repository::{self, Git};
use hosting::{Shown, Walls};
use runner::Apply;
use serde_json::json;

use crate::plan::{plan, step as decided};
use crate::refused::{Project, held};
use crate::{Rig, line, step};

const ADA: [&str; 4] = ["-c", "user.name=Ada", "-c", "user.email=ada@example.invalid"];

/// A program behind a wall that does what the test tells it, a line at a
/// time, while the test does things outside.
struct Program {
    child: Child,
    says: Option<ChildStdin>,
    said: BufReader<ChildStdout>,
}

impl Program {
    fn behind(walls: &Walls, shown: &Shown) -> Program {
        let args = walls.behind(shown).unwrap();
        let mut child = Command::new(&args[0])
            .args(&args[1..])
            .args(["/bin/sh", "-c", "while read -r line; do (eval \"$line\") 2>&1; echo \"<$?>\"; done"])
            .env_clear()
            .env("PATH", "/usr/local/bin:/usr/bin:/bin")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let (says, said) = (child.stdin.take(), BufReader::new(child.stdout.take().unwrap()));
        let mut program = Program { child, says, said };
        assert_eq!(program.tells(":"), (0, String::new()), "it did not start");
        program
    }

    /// Does `script`, one line of it: the code it ended with and what it said.
    fn tells(&mut self, script: &str) -> (i32, String) {
        writeln!(self.says.as_mut().unwrap(), "{script}").unwrap();
        let mut all = String::new();
        loop {
            let mut line = String::new();
            assert!(self.said.read_line(&mut line).unwrap() > 0, "it ended: {all}");
            let code = line.trim_end().strip_prefix('<').and_then(|line| line.strip_suffix('>'));
            if let Some(code) = code.and_then(|code| code.parse().ok()) {
                return (code, all);
            }
            all.push_str(&line);
        }
    }

    fn does(&mut self, script: &str) {
        let (code, said) = self.tells(script);
        assert_eq!(code, 0, "{script}: {said}");
    }

    /// Nothing of `tries` can be done, however it is tried.
    fn cannot(&mut self, tries: &[(String, String)]) {
        let could: Vec<_> = tries.iter().filter(|(_, script)| self.tells(script).0 == 0).collect();
        assert!(could.is_empty(), "it could: {could:#?}");
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        // Told nothing more, it ends.
        drop(self.says.take());
        let _ = self.child.wait();
    }
}

/// Every way to change what is at `path`: each by what it is, and its script.
fn changes(path: &Path) -> Vec<(String, String)> {
    let at = path.display();
    let ways = [
        ("written", format!("echo x > '{at}'")),
        ("another put in its place", format!("echo x > /tmp/x && mv -f /tmp/x '{at}' && test ! -d '{at}'")),
        ("moved away", format!("mv '{at}' '{at}-old'")),
        // Not what is in a folder: a part that was there has more in it (`HEAD`, `index`), which is the program's.
        ("taken away", format!("test -e '{at}' && rm -f '{at}'")),
    ];
    ways.map(|(how, script)| (format!("{at} {how}"), script)).to_vec()
}

/// What git goes by in the worktree of `lane`: what says where its
/// repository is, its settings, and the folders those are in.
fn goes_by(project: &Project, lane: &str) -> Vec<(String, String)> {
    let part = project.part(lane);
    let files = ["commondir", "gitdir", "config.worktree"].map(|file| part.join(file));
    let folders = [part.clone(), project.0.join(".git/worktrees"), project.part(".kept/locked")];
    files.iter().chain(&folders).flat_map(|path| changes(path)).collect()
}

/// A project with one file committed, and a worktree for each of `lanes` on a branch of its own.
fn project(lanes: &[&str]) -> Project {
    let project = Project::with(&[]);
    with_a_file(&project);
    lanes.iter().for_each(|lane| add(&project, lane));
    project
}

fn with_a_file(project: &Project) {
    std::fs::write(project.0.join("README.md"), "# Shop\n").unwrap();
    project.git(&["add", "README.md"]);
    project.git(&[&ADA[..], &["commit", "--quiet", "-m", "a file"]].concat());
}

fn lane(project: &Project, lane: &str) -> PathBuf {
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
fn wall(project: &Project, git: Git, work: &Path) -> Shown {
    let own = work != project.0;
    let mut shown = Shown::starting_in(work);
    shown.change(work);
    if own {
        shown.read(&project.0);
    } else {
        repository::lanes_of(&project.0);
        shown.read(&project.0.join(".lanes"));
    }
    repository::show(&mut shown, git, &project.0, own.then_some(work));
    shown
}

/// A repository of the program's own, at `own` in the folder it works in,
/// whose settings have git run something: here, make the file `ran`.
fn makes_its_own(project: &Project, ran: &Path) -> String {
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
    for at in [project.0.clone(), lane(&project, "shop-1")] {
        program.does(&commits(&at));
        assert_eq!(last(&at), "inside");
    }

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
    add(project, new);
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
    let rig = Rig::holding(Walls::system()).await;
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

    // What a command does today it goes on doing: it writes and commits, in the project and in a lane that is there.
    let does = |what: &str, script: String| (what.to_string(), script);
    let ada = ADA.join(" ");
    let goes_on = [
        does("the project written", "echo built > built".into()),
        does("a lane written", "echo built > .lanes/shop-1/built".into()),
        does("the project committed", format!("git {ada} commit --quiet --allow-empty -m inside")),
        does(
            "a lane committed",
            format!("cd .lanes/shop-1 && git add built && git {ada} commit --quiet -m inside"),
        ),
    ];
    let expected = goes_on.each_ref().map(|(what, _)| what.clone());
    assert_eq!(could(&rig, &project, "shop-3", &goes_on).await, expected);
    let [first, third] = ["shop-1", "shop-3"].map(|at| lane(&project, at).display().to_string());
    assert_eq!(project.git(&["-C", &first, "log", "-1", "--format=%s"]).trim(), "inside");
    // And each lane is git's to take away from outside.
    commit(&project, "shop-3");
    assert_eq!(project.git(&["-C", &third, "log", "-1", "--format=%s"]).trim(), "outside");
    ["shop-1", "shop-2", "shop-3"].iter().for_each(|at| remove(&project, at));
    assert_eq!(project.git(&["worktree", "list"]).lines().count(), 1);
}
