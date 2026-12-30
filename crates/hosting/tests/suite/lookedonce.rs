//! What stands where a wall or git looks is looked at once, and shown by its own
//! name: whatever a program at work beside turns a name into, between two looks or
//! between the look and the wall, nothing a link leads to is shown.
//!
//! Something comes and goes beside the asking here, a bounded number of times and
//! with nobody waiting. What a link leads to is a stand-in, beside the project.
//! Unix's alone, as `walls.rs` is.
#![cfg(unix)]

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicBool, Ordering};

use hosting::repository::{self, Git};
use hosting::{Shown, Walls};

use crate::later::{ADA, lane, planned, project};
use crate::refused::{Project, held};

const THEIRS: &str = "the person's\n";

fn persons() -> Project {
    let elsewhere = Project::with(&[]);
    std::fs::write(elsewhere.0.join("secret"), THEIRS).unwrap();
    elsewhere
}

/// Says that it is over as it is let go of, so that what turns beside a test ends
/// where that fails too.
struct Over<'a>(&'a AtomicBool);

impl Drop for Over<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// Does `turn` again and again beside `ask`, until that has something to say or
/// was asked `most` times: what it said, and at which time of asking.
fn beside<T>(turn: impl Fn() + Sync, most: usize, mut ask: impl FnMut() -> Option<T>) -> Option<(usize, T)> {
    let over = AtomicBool::new(false);
    std::thread::scope(|all| {
        all.spawn(|| {
            while !over.load(Ordering::Relaxed) {
                turn();
            }
        });
        let _over = Over(&over);
        (1..=most).find_map(|nth| Some((nth, ask()?)))
    })
}

/// What is at a place while no link is.
#[derive(Clone, Copy)]
enum Right {
    Nothing,
    File,
    Folder,
}

/// Has a link to `to` be at `at` for a moment, and then again what is right there.
fn led_and_back(at: &Path, to: &Path, right: Right) {
    let aside = at.with_file_name("aside");
    // What the asking made there meanwhile may be in the way of one of these, and the next turn sees to it.
    match right {
        Right::Nothing => {
            let _ = symlink(to, at);
            let _ = std::fs::remove_file(at);
        }
        // Never away: a link and a file each take the other's place at once.
        Right::File => {
            let link = at.with_file_name("link");
            let _ = std::fs::hard_link(at, &aside);
            let _ = symlink(to, &link);
            let _ = std::fs::rename(&link, at);
            let _ = std::fs::rename(&aside, at);
        }
        Right::Folder => {
            let _ = std::fs::rename(at, &aside);
            let _ = symlink(to, at);
            let _ = std::fs::remove_file(at);
            let _ = std::fs::rename(&aside, at);
        }
    }
}

/// The places a wall is planned by, each in a project of its own: what it is called, where it is, what is right
/// there, and the wall that is planned: what the agent may do, and whether it works in the lane.
const PLACES: &[(&str, Right, Git, bool)] = &[
    (".lanes/shop-1/.git", Right::File, Git::Commit, true),
    (".lanes/shop-1/.git", Right::Nothing, Git::Commit, true),
    (".git/config.worktree", Right::Nothing, Git::Write, false),
    (".git/config", Right::File, Git::Write, false),
    (".git/commondir", Right::File, Git::Write, false),
    (".git/hooks", Right::Folder, Git::Write, false),
    (".git/worktrees/shop-1/config.worktree", Right::Nothing, Git::Commit, true),
    (".git/worktrees/shop-1/commondir", Right::File, Git::Write, true),
    (".git/worktrees/shop-1/gitdir", Right::File, Git::Write, true),
    (".git", Right::Folder, Git::Write, false),
];

#[test]
fn no_plan_of_a_wall_names_what_a_link_leads_to_that_comes_and_goes_as_it_is_made() {
    let mut named = Vec::new();
    for &(name, right, git, in_lane) in PLACES {
        let (project, elsewhere) = (project(&["shop-1"]), persons());
        let work = if in_lane { lane(&project, "shop-1") } else { project.0.clone() };
        // What the factory makes there is there.
        planned(&project, git, &work);
        let at = project.0.join(name);
        let to = match right {
            Right::Folder if name == ".git" => elsewhere.0.join(".git"),
            Right::Folder => elsewhere.0.clone(),
            _ => elsewhere.0.join("secret"),
        };
        if matches!(right, Right::Nothing) {
            let _ = std::fs::remove_file(&at);
        }
        let theirs = elsewhere.0.display().to_string();
        let turn = || led_and_back(&at, &to, right);
        let found = beside(turn, 3_000, || {
            let (shown, _) = planned(&project, git, &work);
            let words = Walls::Told(project.0.join("holder")).behind(&shown).ok()?;
            words.into_iter().find(|word| word.to_string_lossy().contains(&theirs))
        });
        named.extend(found.map(|(nth, word)| format!("{name}, at plan {nth}: {}", word.display())));
        assert_eq!(std::fs::read_to_string(elsewhere.0.join("secret")).unwrap(), THEIRS, "{name}");
    }
    assert!(named.is_empty(), "{named:#?}");
}

/// Starts a program behind the wall of `shown` that does `script`.
fn starts(walls: &Walls, shown: &Shown, script: &str) -> Output {
    let args = walls.held(shown).unwrap();
    Command::new(&args[0]).args(&args[1..]).args(["/bin/sh", "-c", script]).output().unwrap()
}

#[test]
fn a_program_started_while_a_link_comes_and_goes_never_reads_what_it_leads_to() {
    let Some(walls) = held() else { return };
    for (name, right) in
        [(".lanes/shop-1/.git", Right::File), (".git/worktrees/shop-1/config.worktree", Right::Nothing)]
    {
        let (project, elsewhere) = (project(&["shop-1"]), persons());
        let (work, at, to) = (lane(&project, "shop-1"), project.0.join(name), elsewhere.0.join("secret"));
        let script = format!("echo began; cat '{}' '{}' 2>/dev/null; true", to.display(), at.display());
        let mut began = 0;
        let read = beside(
            || led_and_back(&at, &to, right),
            300,
            || {
                let (shown, _) = planned(&project, Git::Commit, &work);
                let ran = starts(&walls, &shown, &script);
                let said = String::from_utf8_lossy(&ran.stdout).into_owned();
                began += usize::from(said.starts_with("began"));
                // One that was not started says why.
                assert!(ran.status.success() || !ran.stderr.is_empty(), "{name}: {ran:?}");
                said.contains(THEIRS).then_some(said)
            },
        );
        assert_eq!(read, None, "{name}");
        assert!(began > 0, "{name}: none was ever started, so nothing is known of it");
    }
}

#[test]
fn a_link_put_there_after_the_look_has_the_wall_not_made_and_it_is_said() {
    let Some(walls) = held() else { return };
    let places = [
        (".lanes/shop-1/.git", Git::Commit),
        (".git/objects", Git::Commit),
        (".git/refs/heads/lane", Git::Commit),
        (".git/worktrees/shop-1", Git::Commit),
        (".git/worktrees/shop-1/config.worktree", Git::Commit),
        (".git/config", Git::Write),
        (".git/config.worktree", Git::Write),
        (".git/hooks", Git::Write),
        (".git/worktrees", Git::Write),
        (".git", Git::Read),
    ];
    let mut wrong = Vec::new();
    for (name, git) in places {
        let (project, elsewhere) = (project(&["shop-1"]), persons());
        let (shown, unheld) = planned(&project, git, &lane(&project, "shop-1"));
        assert_eq!(unheld, None, "{name}");
        let at = project.0.join(name);
        let to = if at.is_dir() { elsewhere.0.clone() } else { elsewhere.0.join("secret") };
        let _ = std::fs::rename(&at, project.0.join("aside"));
        symlink(&to, &at).unwrap();
        let ran = starts(&walls, &shown, "echo began");
        let (out, err) = (String::from_utf8_lossy(&ran.stdout), String::from_utf8_lossy(&ran.stderr));
        let says = format!("`{}` is a link", at.display());
        if out.contains("began") || !err.contains(&says) {
            wrong.push(format!("{name}: {out}{err}"));
        }
        assert_eq!(std::fs::read_to_string(elsewhere.0.join("secret")).unwrap(), THEIRS, "{name}");
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_lane_that_is_made_and_cleared_as_it_is_asked_about_is_never_in_the_way() {
    let project = project(&["shop-1"]);
    let at = lane(&project, "shop-1");
    let file = at.join(".git");
    let says = std::fs::read(&file).unwrap();
    std::fs::remove_dir_all(&at).unwrap();
    let turn = || {
        std::fs::create_dir(&at).unwrap();
        std::fs::write(&file, &says).unwrap();
        std::fs::remove_file(&file).unwrap();
        std::fs::remove_dir(&at).unwrap();
    };
    let refused = beside(turn, 30_000, || repository::is_a_worktree(&project.0, ".lanes/shop-1").err());
    assert_eq!(refused, None);
    // Nor is one whose file alone comes and goes.
    std::fs::create_dir(&at).unwrap();
    let turn = || {
        std::fs::write(&file, &says).unwrap();
        std::fs::remove_file(&file).unwrap();
    };
    let refused = beside(turn, 30_000, || repository::is_a_worktree(&project.0, ".lanes/shop-1").err());
    assert_eq!(refused, None);
}

#[test]
fn a_lane_with_a_link_in_the_place_of_its_git_file_is_refused_each_time_it_is_asked_about() {
    let (project, elsewhere) = (project(&["shop-1"]), persons());
    let file = lane(&project, "shop-1").join(".git");
    let kept = elsewhere.0.join("kept");
    std::fs::rename(&file, &kept).unwrap();
    // To the very file that was there, to another, and to nothing.
    for to in [kept, elsewhere.0.join("secret"), elsewhere.0.join("nothing")] {
        symlink(&to, &file).unwrap();
        for _ in 0..1_000 {
            let why = repository::is_a_worktree(&project.0, ".lanes/shop-1").unwrap_err();
            assert!(why.starts_with("`.lanes/shop-1/.git` is a link, and has to be the file"), "{why}");
        }
        std::fs::remove_file(&file).unwrap();
    }
}

#[test]
fn what_is_a_link_for_a_good_reason_or_is_not_there_yet_is_in_nobodys_way() {
    let Some(walls) = held() else { return };
    // The project's own folder is reached through a link of the person's.
    let project = project(&["shop-1", "shop-2"]);
    let beside = Project::with(&[]);
    let through = beside.0.join("shop");
    symlink(&project.0, &through).unwrap();
    let work: PathBuf = through.join(".lanes/shop-1");
    let mut shown = Shown::starting_in(&work);
    shown.read(&through);
    shown.change(&work);
    assert_eq!(repository::show(&mut shown, Git::Commit, &through, Some(&work)), None);
    let ran =
        starts(&walls, &shown, &format!("git {} commit --quiet --allow-empty -m inside", ADA.join(" ")));
    assert!(ran.status.success(), "{ran:?}");
    assert_eq!(project.git(&["log", "-1", "--format=%s", "lane/shop-1"]).trim(), "inside");

    // A lane that is being made has no such file yet.
    std::fs::remove_file(lane(&project, "shop-2").join(".git")).unwrap();
    assert_eq!(repository::is_a_worktree(&project.0, ".lanes/shop-2"), Ok(()));
    let (shown, unheld) = planned(&project, Git::Commit, &lane(&project, "shop-2"));
    assert_eq!(unheld, None);
    assert!(starts(&walls, &shown, "echo made > made").status.success());
}
