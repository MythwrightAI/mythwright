//! A start its wall refused because something it was to show was taken
//! away: told apart from a program that began, whatever that printed; and
//! nothing of what went is put back, in a repository above all.
//!
//! What is asked here is what the system's own holder does, so these need
//! one, and say so where there is none. Unix's alone, as `walls.rs` is.
#![cfg(unix)]

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use hosting::repository::{self, Git};
use hosting::wall::apart::plain as plain_of;
use hosting::wall::refused::{Marked, Refused, why_left};
use hosting::{Shown, Walls};
use runner::{Apply, RunInfo};
use serde_json::{Value, json};

use crate::plan::{plan, step as decided};
use crate::{Rig, step};

/// Walls the system holds, or nothing where it holds none.
pub(crate) fn held() -> Option<Walls> {
    let walls = crate::system_walls();
    match walls.can() {
        Ok(()) => Some(walls),
        Err(why) => {
            println!("skipped: this system holds no wall ({why})");
            None
        }
    }
}

/// What a worktree's own settings say in these tests.
pub(crate) const THEIRS: &str = "the tea is in the blue tin";

/// A project of a test's own, a repository with a worktree for each of `lanes`.
pub(crate) struct Project(pub(crate) PathBuf);

impl Project {
    pub(crate) fn with(lanes: &[&str]) -> Project {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("refused-{}", &kernel::id::secret()[..12]));
        std::fs::create_dir_all(&dir).unwrap();
        Project::at(&dir, lanes)
    }

    pub(crate) fn at(dir: &Path, lanes: &[&str]) -> Project {
        let project = Project(dir.canonicalize().unwrap());
        project.git(&["init", "--quiet"]);
        let ada = ["-c", "user.name=Ada", "-c", "user.email=ada@example.invalid"];
        project.git(&[&ada[..], &["commit", "--quiet", "--allow-empty", "-m", "first"]].concat());
        for lane in lanes {
            let at = format!(".lanes/{lane}");
            project.git(&["worktree", "add", "--quiet", "--detach", &at, "HEAD"]);
        }
        project
    }

    fn asked(&self, args: &[&str]) -> Output {
        kernel::git::git(&self.0).args(args).output().unwrap()
    }

    pub(crate) fn git(&self, args: &[&str]) -> String {
        let ran = self.asked(args);
        assert!(ran.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&ran.stderr));
        String::from_utf8_lossy(&ran.stdout).into_owned()
    }

    /// Git as a person asks it in a terminal of their own: told neither where the repository is nor to run no
    /// hooks, as the daemon's is.
    pub(crate) fn theirs(&self, args: &[&str]) -> String {
        let hooks = format!("core.hooksPath={}", self.0.join(".git/hooks").display());
        let mut git = kernel::git::git(&self.0);
        let ran = git.env_remove("GIT_COMMON_DIR").args(["-c", &hooks]).args(args).output().unwrap();
        assert!(ran.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&ran.stderr));
        String::from_utf8_lossy(&ran.stdout).into_owned()
    }

    pub(crate) fn part(&self, lane: &str) -> PathBuf {
        self.0.join(".git/worktrees").join(lane)
    }

    /// Gives the worktree of `lane` settings of its own, which say [`THEIRS`]. They are covered in every wall: of a
    /// worktree that a program does not work in, all that is laid by itself.
    pub(crate) fn settles(&self, lane: &str) {
        std::fs::write(self.part(lane).join("config.worktree"), format!("[shop]\n\tsaid = {THEIRS}\n"))
            .unwrap();
    }

    /// The plan of a wall for a program that may write to the repository, working in `lane`, which leaves its mark.
    fn planned(&self, lane: &str) -> (Shown, Marked) {
        let work = self.0.join(".lanes").join(lane);
        let mut shown = Shown::starting_in(&work);
        shown.read(&self.0);
        shown.change(&work);
        repository::show(&mut shown, Git::Write, &self.0, Some(&work));
        let marked = shown.marks(&self.0.join("marks")).unwrap();
        (shown, marked)
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A factory whose walls the system's holder holds, with what `before.1`, `before.2` in the folder `here` say
/// done as the first command is started, the second: after its wall is planned and opened, and before it is held.
/// `after.1` likewise. Of the three holders of one wall only the first sees that folder; and the trial of whether one
/// can be held leaves no mark.
async fn between(here: &Path) -> Rig {
    crate::system_walls();
    let holder = here.join("holder");
    let script = format!(
        "#!/bin/sh\nHERE='{}'\n[ -d \"$HERE\" ] || exec /usr/bin/bwrap \"$@\"\n\
         case \" $* \" in *' /.wall '*) ;; *) exec /usr/bin/bwrap \"$@\" ;; esac\n\
         echo start >> \"$HERE/starts\"\nn=$(grep -c start \"$HERE/starts\")\n\
         [ -f \"$HERE/before.$n\" ] && . \"$HERE/before.$n\"\n/usr/bin/bwrap \"$@\"\ncode=$?\n\
         [ -f \"$HERE/after.$n\" ] && . \"$HERE/after.$n\"\nexit $code\n",
        here.display()
    );
    crate::walls::program(&holder, &script);
    Rig::holding(Walls::Held(holder)).await
}

/// Runs `with` as a step of the project whose folder the rig's is.
pub(crate) async fn command(rig: &Rig, with: Value) -> RunInfo {
    let plan = plan("sh", &[], vec![decided("one", "shell", with)], json!({}));
    let asked = rig.request(plan, json!({}));
    let applied = rig.engine.apply(Apply { project: Some("shop".into()), ..asked }).await.unwrap();
    rig.finished(&applied).await
}

#[tokio::test]
async fn a_command_whose_start_lost_a_cards_worktree_is_started_again_and_one_that_began_is_not() {
    if held().is_none() {
        return;
    }
    let beside = Project::with(&[]);
    let here = &beside.0;
    let rig = between(here).await;
    let project =
        Project::at(&rig.dir, &["shop-1", "shop-2", "shop-3", "shop-4", "shop-5", "shop-6", "shop-7"]);
    (1..=7).for_each(|lane| project.settles(&format!("shop-{lane}")));
    let goes = |lane: usize, when: &str| {
        let (part, lane) =
            (project.part(&format!("shop-{lane}")), project.0.join(format!(".lanes/shop-{lane}")));
        std::fs::write(here.join(when), format!("rm -rf '{}' '{}'\n", part.display(), lane.display()))
            .unwrap();
    };
    let began = || std::fs::read_to_string(project.0.join("began")).unwrap_or_default().lines().count();

    // Two go, one before each start: it is run once, and its log says why it was started again.
    goes(1, "before.1");
    goes(2, "before.2");
    let run = command(&rig, json!({ "run": "echo began >> began; echo ran" })).await;
    assert_eq!(step(&run, "one").output["stdout"], "ran", "{:?}", step(&run, "one").error);
    assert_eq!(began(), 1);
    let log = rig.engine.step_log(&run.id, "one", 0, 20);
    let again = log.iter().filter(|line| line.stream == 's' && line.text.ends_with("It is started again"));
    assert_eq!(again.count(), 2, "{log:?}");

    // One goes at every start: it fails saying which, though the holder's code was one of those that count as success.
    for (start, lane) in [(4, 3), (5, 4), (6, 5), (7, 6)] {
        goes(lane, &format!("before.{start}"));
    }
    let run = command(&rig, json!({ "run": "echo began >> began", "ok_codes": [0, 1] })).await;
    let why = step(&run, "one").error.as_deref().unwrap();
    // What it was to be shown of that worktree: its part, whose settings are covered.
    assert!(why.contains(&format!("`{}`", project.part("shop-6").display())), "{why}");
    assert!(why.contains("It was tried 4 times"), "{why}");
    assert_eq!(began(), 1);

    // One that began, and says the holder's very line of what went as it ran, is not run a second time.
    goes(7, "after.8");
    let lost = project.part("shop-7").join("commondir");
    let says = format!("bwrap: Can't find source path {}: No such file or directory", lost.display());
    let run =
        command(&rig, json!({ "run": format!("echo began >> began; echo \"{says}\" >&2; exit 1") })).await;
    assert_eq!(step(&run, "one").error.as_deref(), Some(format!("exited with code 1: {says}").as_str()));
    assert_eq!(began(), 2);
    assert_eq!(project.git(&["worktree", "list"]).lines().count(), 1);
    assert_eq!(std::fs::read_dir(rig.path(".run/walls")).unwrap().count(), 0, "a mark was left");
}

/// Starts `script` as the holder is told in `args`: the code it ended with, and what it said on standard error.
fn start(args: &[OsString], script: &str) -> (Option<i32>, String) {
    let ran = Command::new(&args[0])
        .args(&args[1..])
        .args(["/bin/sh", "-c", script])
        .env_clear()
        .env("PATH", "/usr/local/bin:/usr/bin:/bin")
        .output()
        .unwrap();
    (ran.status.code(), String::from_utf8_lossy(&ran.stderr).into_owned())
}

#[test]
fn a_start_refused_for_a_worktree_that_went_names_it_and_leaves_nothing_of_it_behind() {
    let Some(walls) = held() else { return };
    let project = Project::with(&["shop-1", "shop-2"]);
    project.settles("shop-2");
    let (shown, marked) = project.planned("shop-1");
    let args = walls.held(&shown).unwrap();
    project.git(&["worktree", "remove", "--force", ".lanes/shop-2"]);

    let (code, said) = start(&args, "echo began > began");
    assert_eq!(code, Some(1), "{said}");
    assert_eq!(marked.refused(code, &said), Some(Refused::Gone(project.part("shop-2"))), "{said}");
    // It is said by its own name, before anything was started that could say it another way.
    let first = project.0.join(".lanes/shop-2/.git");
    assert!(said.contains("which it was to show, is not there"), "{said}");
    assert!(said.contains("shop-2") && !said.contains("bwrap"), "{} or its part: {said}", first.display());
    assert!(!project.0.join(".lanes/shop-1/began").exists());
    // Refused before anything was laid: git goes on as if nobody had tried.
    assert!(!project.part("shop-2").exists());
    assert_eq!(project.git(&["worktree", "list"]).lines().count(), 2);

    // Planned anew it starts, and one that was whole says so, however its program ended.
    let (shown, marked) = project.planned("shop-1");
    let (code, said) = start(&walls.held(&shown).unwrap(), "echo began > began; exit 1");
    assert_eq!((code, said.as_str()), (Some(1), ""));
    assert_eq!(marked.refused(code, &said), None);
    assert!(project.0.join(".lanes/shop-1/began").exists());
}

#[test]
fn a_program_that_began_and_says_what_the_holder_would_is_never_taken_for_one_that_did_not() {
    let Some(walls) = held() else { return };
    let project = Project::with(&["shop-1", "shop-2"]);
    project.settles("shop-2");
    let (shown, marked) = project.planned("shop-1");
    let args = walls.held(&shown).unwrap();
    let lost = project.part("shop-2").join("commondir");
    let line = format!("bwrap: Can't find source path {}: No such file or directory", lost.display());

    // It says the very line of a path that was planned, ends as the holder would, and tries to take its mark away; and
    // by the time it is asked about, the path is gone.
    let script =
        format!("rm -rf /.wall/whole 2>/dev/null; rmdir /.wall 2>/dev/null; echo \"{line}\" >&2; exit 1");
    let (code, said) = start(&args, &script);
    assert_eq!((code, said.trim()), (Some(1), line.as_str()));
    project.git(&["worktree", "remove", "--force", ".lanes/shop-2"]);
    assert_eq!(marked.refused(code, &said), None);
    // The mark is what tells the two apart: the same words with none are a start that was refused.
    std::fs::remove_dir(project.0.join("marks/whole")).unwrap();
    let gone = Some(Refused::Gone(project.part("shop-2")));
    assert_eq!(marked.refused(code, &said), gone);
    // What was said is no part of it, which another version of the holder may say in other words: what went is what
    // was planned and is not there.
    assert_eq!(marked.refused(code, "in words of its own\nand more\n"), gone);
    // Any doubt whether it began is enough: another code than the holder's own, and no folder for a mark.
    assert_eq!(marked.refused(Some(2), &said), None);
    assert_eq!(marked.refused(None, &said), None);
    std::fs::remove_dir_all(project.0.join("marks")).unwrap();
    assert_eq!(marked.refused(code, &said), None);
}

#[test]
fn a_start_whose_wall_was_not_whole_with_nothing_gone_was_raced_and_no_private_place_is_named() {
    let project = Project::with(&["shop-1"]);
    let (_, marked) = project.planned("shop-1");
    let (given, put) = (kernel::id::secret(), kernel::id::secret());
    let said = format!(
        "bwrap: Can't bind mount /oldroot/given/{given} on /newroot/put/{put}/.tool/sign-in: No such file\n"
    );
    let Some(Refused::Raced(plain)) = marked.refused(Some(1), &said) else { panic!("it began") };
    let place = "<a folder it is shown>";
    assert_eq!(plain, format!("bwrap: Can't bind mount {place} on {place}/.tool/sign-in: No such file"));
    let why = why_left("builder's program", &Refused::Raced(plain));
    assert!(why.contains("was changing something in a folder that is shown to it just then"), "{why}");
    assert!(why.contains("It was tried 4 times, and nothing of this was done"), "{why}");
    // What a program says of folders of its own is left as it is.
    for said in ["/given/name/1 and /put/something/2", "cat /proc/self/fd/3", "nothing of the kind"] {
        assert_eq!(plain_of(said), said);
    }
    // Once its mark is there it began, whatever is said.
    std::fs::create_dir(project.0.join("marks/whole")).unwrap();
    assert_eq!(marked.refused(Some(1), &said), None);
}

#[test]
fn passing_over_what_went_would_start_nothing_and_puts_no_empty_part_of_it_back() {
    let Some(walls) = held() else { return };
    let project = Project::with(&["shop-1", "shop-2"]);
    project.settles("shop-2");
    let (shown, _marked) = project.planned("shop-1");
    let args = walls.held(&shown).unwrap();
    project.git(&["worktree", "remove", "--force", ".lanes/shop-2"]);
    // The same wall, told to pass over what is not there. The holder makes the folders of what it is to shut
    // (`config.worktree`), and did so here while the folder of the parts could be changed: an empty part was left, whose
    // name was then taken. A plan that says so has a word no wall is made of, and it starts nothing.
    let passes: Vec<OsString> = args
        .iter()
        .map(|word| match word.to_str() {
            Some("--ro-bind") => "--ro-bind-try".into(),
            Some("--bind") => "--bind-try".into(),
            _ => word.clone(),
        })
        .collect();
    let (code, said) = start(&passes, "exit 0");
    assert_eq!(code, Some(1), "{said}");
    assert!(said.contains("which this program does not know"), "{said}");
    assert!(!project.part("shop-2").exists());
    // The same card's worktree made again has its own name in git's list.
    assert_eq!(project.git(&["worktree", "list"]).lines().count(), 2);
    project.git(&["worktree", "add", "--quiet", "--detach", ".lanes/shop-2", "HEAD"]);
    let says = std::fs::read_to_string(project.0.join(".lanes/shop-2/.git")).unwrap();
    assert_eq!(Path::new(says.trim().strip_prefix("gitdir: ").unwrap()), project.part("shop-2"));
}

#[test]
fn a_worktree_half_taken_away_as_the_wall_is_planned_is_only_read_and_is_not_put_back() {
    let Some(walls) = held() else { return };
    let project = Project::with(&["shop-1", "shop-2"]);
    let part = project.part("shop-2");
    // As git takes it away, a file at a time.
    std::fs::remove_file(part.join("commondir")).unwrap();
    let (shown, _marked) = project.planned("shop-1");
    let args = walls.held(&shown).unwrap();
    let writes = |file: &Path| format!("(echo x > {}) 2>/dev/null && exit 3 || exit 4", file.display());
    for file in ["config.worktree", "commondir", "gitdir"] {
        let (code, said) = start(&args, &writes(&part.join(file)));
        assert_eq!(code, Some(4), "{file} could be written: {said}");
    }
    assert!(!part.join("config.worktree").exists());

    // Gone altogether before the start, which shows nothing of it by itself, it is in nobody's way, and nothing of
    // it is made again.
    let (shown, marked) = project.planned("shop-1");
    let args = walls.held(&shown).unwrap();
    std::fs::remove_dir_all(&part).unwrap();
    let (code, said) = start(&args, "exit 0");
    assert_eq!((code, marked.refused(code, &said)), (Some(0), None), "{said}");
    assert!(!part.exists());
}

#[test]
fn a_start_refused_for_a_folder_that_was_to_be_hidden_and_went_names_it() {
    let Some(walls) = held() else { return };
    let project = Project::with(&["shop-1", "shop-2"]);
    let days = project.0.join(".lanes/shop-2/days");
    std::fs::create_dir(&days).unwrap();
    let planned = || {
        let (mut shown, _) = project.planned("shop-1");
        shown.hide(&days);
        let marked = shown.marks(&project.0.join("marks")).unwrap();
        (shown, marked)
    };
    let (shown, marked) = planned();
    let args = walls.held(&shown).unwrap();
    std::fs::remove_dir_all(project.0.join(".lanes/shop-2")).unwrap();
    let (code, said) = start(&args, "exit 0");
    assert_eq!(marked.refused(code, &said), Some(Refused::Gone(project.0.join(".lanes/shop-2"))), "{said}");
    assert!(!project.0.join(".lanes/shop-2").exists());
    // One that was not there as it was planned was not taken away.
    assert!(matches!(planned().1.refused(code, &said), Some(Refused::Raced(_))), "{said}");
}
