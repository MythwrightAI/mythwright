//! What stands where a wall or git looks is looked at once, and shown by its own
//! name: whatever a program at work beside turns a name into, between two looks or
//! between the look and the wall, nothing a link leads to is shown.
//!
//! A link is put there right after a look, after each there is in turn
//! (`hosting::opened::moment`), and while a wall is made right before each of its
//! holders. So none of that goes by luck. A lane that is made and cleared goes on
//! beside the asking, a bounded number of times and with nobody waiting. What a
//! link leads to is a stand-in, beside the project. Unix's alone, as `walls.rs` is.
#![cfg(unix)]

use std::collections::BTreeSet;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use hosting::opened::moment;
use hosting::repository::{self, Git};
use hosting::{Shown, Walls};

use crate::later::{ADA, lane, planned, project};
use crate::refused::{Project, held};
use crate::walls::program;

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
    let (over, turns) = (AtomicBool::new(false), AtomicUsize::new(0));
    let said = std::thread::scope(|all| {
        all.spawn(|| {
            while !over.load(Ordering::Relaxed) {
                turn();
                turns.fetch_add(1, Ordering::Relaxed);
            }
        });
        let _over = Over(&over);
        (1..=most).find_map(|nth| Some((nth, ask()?)))
    });
    let turns = turns.into_inner();
    println!("turned {turns} times beside {most} askings");
    assert!(turns > 0, "nothing was turned about beside the asking, so nothing is known of it");
    said
}

/// What is at a place while no link is.
#[derive(Clone, Copy)]
enum Right {
    Nothing,
    File,
    Folder,
}

/// A place in a project, and a link to something of the person's that comes and
/// goes there.
#[derive(Clone)]
struct Turned {
    at: PathBuf,
    /// Where what is right there is meanwhile.
    aside: PathBuf,
    to: PathBuf,
    right: Right,
}

impl Turned {
    /// The place `name` of `project`, with what is right there, and a link to what
    /// is of its kind in `elsewhere`.
    fn new(project: &Project, elsewhere: &Project, name: &str, right: Right) -> Turned {
        let at = project.0.join(name);
        let to = match right {
            Right::Folder if name == ".git" => elsewhere.0.join(".git"),
            Right::Folder => elsewhere.0.clone(),
            _ => elsewhere.0.join("secret"),
        };
        if matches!(right, Right::Nothing) {
            let _ = std::fs::remove_file(&at);
        }
        Turned { aside: at.with_file_name("aside"), at, to, right }
    }

    /// The link is there.
    fn led(&self) {
        match self.right {
            // But for the empty file that what held a wall before made there, to lay something on.
            Right::Nothing => {
                let _ = std::fs::remove_file(&self.at);
            }
            Right::File | Right::Folder => std::fs::rename(&self.at, &self.aside).unwrap(),
        }
        symlink(&self.to, &self.at).unwrap();
    }

    /// What is right there is there again.
    fn back(&self) {
        std::fs::remove_file(&self.at).unwrap();
        if !matches!(self.right, Right::Nothing) {
            std::fs::rename(&self.aside, &self.at).unwrap();
        }
    }

    /// Asks over and over, with the link put there right after another of the
    /// looks that one asking has at what is in `project`, until each had its turn:
    /// once with the link there from then on, and once until the next look alone.
    /// `came` is told of each, with whatever is there still there. How many looks
    /// one asking has.
    fn at_each_look<T>(&self, project: &Path, ask: impl Fn() -> T, mut came: impl FnMut(&str, T)) -> usize {
        let mut nth = 0;
        loop {
            nth += 1;
            for stays in [true, false] {
                let looks = Arc::new(AtomicUsize::new(0));
                let (count, turned) = (looks.clone(), self.clone());
                let held = moment::after_each_look(project, move |_| {
                    let look = count.fetch_add(1, Ordering::SeqCst) + 1;
                    if look == nth {
                        turned.led();
                    } else if look == nth + 1 && !stays {
                        turned.back();
                    }
                });
                let asked = ask();
                drop(held);
                if looks.load(Ordering::SeqCst) < nth {
                    return nth - 1;
                }
                let until = if stays { "from then on" } else { "until the next" };
                came(&format!("with a link there after look {nth}, {until}"), asked);
                if self.at.is_symlink() {
                    self.back();
                }
            }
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
        let turned = Turned::new(&project, &elsewhere, name, right);
        let theirs = elsewhere.0.display().to_string();
        let told = Walls::Told(project.0.join("holder"));
        let plans = || told.behind(&planned(&project, git, &work).0).ok();
        let stood = plans().expect("with nobody in the way it is planned");
        let looks = turned.at_each_look(&project.0, plans, |when, words| {
            let word = words.into_iter().flatten().find(|word| word.to_string_lossy().contains(&theirs));
            named.extend(word.map(|word| format!("{name}, {when}: {}", word.display())));
        });
        println!("{name}: a link after each of {looks} looks");
        // One that looks another way than is told here is not seen by this test.
        assert!(looks > 0, "{name}: no look was made at anything in the project");
        assert_eq!(plans(), Some(stood), "{name}: what is right there is there again");
        assert_eq!(std::fs::read_to_string(elsewhere.0.join("secret")).unwrap(), THEIRS, "{name}");
    }
    assert!(named.is_empty(), "{named:#?}");
}

/// Starts a program behind the wall of `shown` that does `script`.
fn starts(walls: &Walls, shown: &Shown, script: &str) -> Output {
    let args = walls.held(shown).unwrap();
    Command::new(&args[0]).args(&args[1..]).args(["/bin/sh", "-c", script]).output().unwrap()
}

/// The system's holder, but that whoever started it is asked first, right before
/// the one of a wall's three that `ASKS_BEFORE` numbers. It asks in the folder that
/// has the file `here`, which the first finds where it is and the other two where the
/// one before shows it, and goes on once it is told there, or the folder is gone.
const ASKS: &str = r#"#!/bin/sh
if [ -n "$ASKS_BEFORE" ]; then
    HOLDER=$((${HOLDER:-0} + 1))
    export HOLDER
    if [ "$HOLDER" = "$ASKS_BEFORE" ]; then
        for folder in "$ASKS_IN" /given/* /put/*; do
            [ -f "$folder/here" ] || continue
            : > "$folder/asks"
            while [ -f "$folder/here" ] && [ ! -f "$folder/goes" ]; do :; done
            break
        done
    fi
fi
exec /usr/bin/bwrap "$@"
"#;

/// The same as [`starts`] by `asks`, which is [`ASKS`], with `meanwhile` done right
/// before the holder `nth` of the three. Each of them has `folder` to change.
fn starts_after(
    asks: &Path,
    nth: usize,
    folder: &Path,
    (shown, script): (&Shown, &str),
    meanwhile: impl FnOnce(),
) -> Output {
    let args = Walls::Held(asks.to_path_buf()).held(shown).unwrap();
    let [here, asked, goes] = ["here", "asks", "goes"].map(|name| folder.join(name));
    std::fs::write(&here, "").unwrap();
    let mut started = Command::new(&args[0])
        .args(&args[1..])
        .args(["/bin/sh", "-c", script])
        .env("ASKS_BEFORE", nth.to_string())
        .env("ASKS_IN", folder)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    while !asked.exists() {
        if started.try_wait().unwrap().is_some() {
            panic!("holder {nth} was never come to: {:?}", started.wait_with_output());
        }
        std::thread::yield_now();
    }
    meanwhile();
    std::fs::write(&goes, "").unwrap();
    let ran = started.wait_with_output().unwrap();
    [here, asked, goes].iter().for_each(|file| std::fs::remove_file(file).unwrap());
    ran
}

#[test]
fn a_program_started_while_a_link_comes_and_goes_never_reads_what_it_leads_to() {
    let Some(walls) = held() else { return };
    let beside = Project::with(&[]);
    let asks = beside.0.join("asks");
    program(&asks, ASKS);
    for (name, right) in
        [(".lanes/shop-1/.git", Right::File), (".git/worktrees/shop-1/config.worktree", Right::Nothing)]
    {
        let (project, elsewhere) = (project(&["shop-1"]), persons());
        let work = lane(&project, "shop-1");
        let turned = Turned::new(&project, &elsewhere, name, right);
        let (at, to) = (&turned.at, &turned.to);
        let script = format!("echo began; cat '{}' '{}' 2>/dev/null; true", to.display(), at.display());
        let plans = || planned(&project, Git::Commit, &work).0;
        let (mut began, mut started, mut read) = (0, 0, Vec::new());
        let mut came = |when: &str, ran: Output| {
            let said = String::from_utf8_lossy(&ran.stdout).into_owned();
            started += 1;
            began += usize::from(said.starts_with("began"));
            // One that was not started says why.
            assert!(ran.status.success() || !ran.stderr.is_empty(), "{name}, {when}: {ran:?}");
            if said.contains(THEIRS) {
                read.push(format!("{when}: {said}"));
            }
        };
        // Whatever a link has the wall planned as, started with the link there and with what is right: one
        // that is planned as another was, with the same there, is that one again.
        let mut known = BTreeSet::new();
        let looks = turned.at_each_look(&project.0, plans, |when, shown| {
            if known.insert((walls.behind(&shown).unwrap(), at.is_symlink())) {
                came(when, starts(&walls, &shown, &script));
            }
        });
        assert!(looks > 0, "{name}: no look was made at anything in the project");
        // And put there once all of it is opened, while the wall is made of that.
        let (shown, folder) = (plans(), at.parent().unwrap());
        for nth in 1..=3 {
            let when = format!("with a link there right before holder {nth}");
            came(&when, starts_after(&asks, nth, folder, (&shown, &script), || turned.led()));
            turned.back();
        }
        println!("{name}: {looks} looks, {began} of {started} starts began");
        assert!(read.is_empty(), "{name}: {read:#?}");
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
