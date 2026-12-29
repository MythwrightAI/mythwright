//! What the daemon's git may write: the repository it is asked in and the
//! folder it works in there, and nothing else of the device.
//!
//! Git keeps files of its own in a repository's folder, and in the part of it
//! each worktree has, and writes many of them where they are: the words of the
//! commit it is making, what a merge is to say, what each branch was at. It
//! follows a link there. An agent or a command that may commit may write in
//! that folder too, and the daemon's git runs as whoever runs the daemon: a
//! link left in the place of such a file would have it write in any file of
//! theirs. Two things keep it from that ([`ready`]):
//!
//! - **It is started behind a wall of its own.** It sees the whole device, as
//!   it always has, since it goes by the person's settings and their filters,
//!   and may write only in the repository and that folder. What git itself goes
//!   by there (its settings, its hooks, where the repository is) is only read
//!   too, so that no link inside the repository leads there either. A program
//!   that is still at work gains nothing by putting a link back.
//! - **Each place is looked at just before.** A link where git keeps a file is
//!   a program's: git makes none. It is taken away and the work goes on, and
//!   whoever asked is told, to say so. Where a person may have made one (the
//!   folder of its objects on another disk) nothing is taken away: git is not
//!   asked, and a sentence says what to do.
//!
//! The look is all there is where git is started with no such wall: on a
//! system that holds none; for what speaks to a remote, whose ssh and keeper of
//! passwords write in the person's home; and for a commit that is signed,
//! since what signs may have to start a program that writes there. Between the
//! look and git a program at work can put a link back, so
//! `docs/working/security.md` says who that leaves.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;

use kernel::git::{self, BUILDS};
use kernel::whole;

use crate::Walls;
use crate::opened::{Folder, Is};
use crate::repository::{COMMON, FOLDERS, LANES, PARTS, asked_in, common_of, is_file};

/// Git as it is to be started, once what it would write through was looked at.
pub struct Ready {
    pub git: Command,
    /// Whether it is behind a wall, and so leads a group that is to be ended
    /// with it where nobody waits for it any more ([`Ends`]).
    pub held: bool,
    /// Where a link was, and was taken away: each as it is said to a person.
    pub taken: Vec<String>,
    /// Why there is no wall, where one was to be held and could not be.
    pub unheld: Option<String>,
}

/// `git`, which is asked `asked` in `dir` and has been told so, to be started
/// so that it writes nowhere but there; why it is not to be started at all,
/// where a link is in the way that nobody but a person takes away. `signs`
/// says that the person's settings have commits signed.
pub fn ready(walls: &Walls, dir: &Path, git: Command, asked: &[&str], signs: bool) -> Result<Ready, String> {
    let plain = |git, taken, unheld| Ready { git, held: false, taken, unheld };
    let there = git::writes(asked).then(|| Written::of(dir)).flatten();
    // Where there is no repository git says so itself.
    let Some(there) = there else { return Ok(plain(git, Vec::new(), None)) };
    let (holder, unheld) = match walls {
        _ if git::reaches_out(asked) || (signs && git::makes_commits(asked)) => (None, None),
        Walls::Open => (None, None),
        Walls::Held(holder) => match can(holder) {
            Ok(()) => (Some(holder), None),
            Err(why) => (None, Some(why)),
        },
    };
    let taken = there.look(asked, holder.is_none())?;
    Ok(match holder {
        Some(holder) => {
            Ready { git: there.behind(holder, &git, git::lists(asked)), held: true, taken, unheld: None }
        }
        None => plain(git, taken, unheld),
    })
}

/// Whether the index of the worktree at `dir` is git's own file: through a link
/// it would read, and then write, whatever that leads to. Asked before anything
/// is, since git's own words for what it reads there say nothing of a link.
pub fn has_its_index(dir: &Path) -> Result<(), String> {
    let Some(there) = Written::of(dir) else { return Ok(()) };
    let index = there.own.join("index");
    if !index.is_symlink() {
        return Ok(());
    }
    Err(format!(
        "`{}` is a link, and has to be the file in which git keeps what is put forward there: the daemon's git would \
         write wherever it leads. Take it away, and have git write it again (`git reset` in `{}`)",
        there.said(&index),
        there.top.display()
    ))
}

/// What is ended, with everything it started, once nobody waits for it: held
/// while a git behind a wall is waited for, which is a program that starts it.
pub struct Ends(Option<u32>);

impl Ends {
    pub fn with(leader: Option<u32>) -> Ends {
        Ends(leader)
    }

    /// It ended by itself.
    pub fn over(mut self) {
        self.0 = None;
    }
}

impl Drop for Ends {
    fn drop(&mut self) {
        if let Some(leader) = self.0 {
            let _ = crate::group::stop(leader, true);
        }
    }
}

/// Whether the system holds a wall of this kind, and why not: tried once with
/// each holder. It is not the wall a program is held behind (`Walls::can`):
/// everything on the device is in it, and has to be let be shown only to read.
fn can(holder: &Path) -> Result<(), String> {
    static TRIED: Mutex<BTreeMap<PathBuf, Result<(), String>>> = Mutex::new(BTreeMap::new());
    let mut tried = TRIED.lock().expect("walls lock");
    if let Some(known) = tried.get(holder) {
        return known.clone();
    }
    let ran =
        Command::new(holder).args(ONLY_READ).args(["--", "/bin/sh", "-c", ":"]).stdin(Stdio::null()).output();
    let found = match ran {
        Ok(ran) if ran.status.success() => Ok(()),
        Ok(ran) => {
            let said = String::from_utf8_lossy(&ran.stderr);
            Err(said
                .lines()
                .find(|line| !line.trim().is_empty())
                .unwrap_or("it gave no reason")
                .trim()
                .to_string())
        }
        Err(err) => Err(format!("`{}` could not be started: {err}", holder.display())),
    };
    tried.insert(holder.to_path_buf(), found.clone());
    found
}

/// The whole device, to read; and devices of its own, with a place for what is
/// not kept, since the system's own is not to be written.
const ONLY_READ: [&str; 5] = ["--ro-bind", "/", "/", "--dev", "/dev"];

/// Where that place is, behind the wall.
const SCRATCH: &str = "/dev/shm";

/// The files git writes where they are, or beside which it writes one that
/// takes their place wherever they lead, in a worktree's part and in a
/// repository's own folder. Some are safe with the git that was tried and were
/// not with one before. None is ever a link of git's.
const FILES: &[&str] = &[
    "COMMIT_EDITMSG",
    "MERGE_MSG",
    "MERGE_HEAD",
    "MERGE_MODE",
    "MERGE_RR",
    "MERGE_AUTOSTASH",
    "SQUASH_MSG",
    "ORIG_HEAD",
    "FETCH_HEAD",
    "AUTO_MERGE",
    "REBASE_HEAD",
    "REVERT_HEAD",
    "CHERRY_PICK_HEAD",
    "logs/HEAD",
];

/// The folders there that git makes for as long as a rebase or a row of
/// commits is under way, writes in, and empties after.
const UNDER_WAY: &[&str] = &["rebase-merge", "rebase-apply", "sequencer"];

/// The same of what only a repository's own folder has: what its upkeep writes.
const KEPT_UP: &[&str] = &[
    "gc.log",
    "gc.pid",
    "objects/info/commit-graph",
    "objects/info/commit-graphs",
    "objects/info/commit-graphs/commit-graph-chain",
    "objects/info/packs",
    "objects/pack/multi-pack-index",
];

/// What of a repository's own folder a person may have put elsewhere, which is
/// not taken away: with whether it is a folder.
const A_PERSONS: &[(&str, bool)] = &[
    ("objects", true),
    ("objects/info", true),
    ("objects/pack", true),
    ("refs", true),
    ("refs/heads", true),
    ("refs/remotes", true),
    ("logs", true),
    ("logs/refs", true),
    ("logs/refs/heads", true),
    ("logs/refs/remotes", true),
    ("rr-cache", true),
    ("packed-refs", false),
    ("shallow", false),
];

/// Where git asked in a folder writes. All of it is whole paths.
struct Written {
    /// The folder git was asked in.
    dir: PathBuf,
    /// The top of the files it works on.
    top: PathBuf,
    /// Its own part of the repository: `common`, or a worktree's in it.
    own: PathBuf,
    /// The repository's own folder, which its worktrees share.
    common: PathBuf,
}

impl Written {
    fn of(dir: &Path) -> Option<Written> {
        let dir = whole::whole(dir).ok()?;
        let (top, own) = asked_in(&dir)?;
        Some(Written { top, own: whole::whole(&own).ok()?, common: common_of(&dir)?, dir })
    }

    /// What starts `git` so that it may write only here. Where it writes the
    /// list of worktrees (`lists`) that is its to change, with the folders they
    /// are in; and otherwise neither is, but for its own part.
    fn behind(&self, holder: &Path, git: &Command, lists: bool) -> Command {
        let mut held = Command::new(holder);
        held.args(ONLY_READ);
        let mut bind = |how: &str, at: &Path| {
            held.arg(how).arg(at).arg(at);
        };
        bind("--bind", &self.top);
        bind("--bind", &self.common);
        let common = |name: &&str| self.common.join(name);
        let mut read: Vec<PathBuf> = ["config", COMMON, "config.worktree"].iter().map(common).collect();
        read.extend(FOLDERS.iter().map(common));
        if !lists {
            read.push(self.common.join(PARTS));
            // What is worked there is another git's, asked there.
            read.extend([LANES, BUILDS].map(|worktrees| self.dir.join(worktrees)));
        }
        // One that is a link is looked behind: what it leads to is what git goes by.
        for at in read.iter().filter_map(|at| whole::whole(at).ok()) {
            bind("--ro-bind-try", &at);
        }
        if self.own != self.common && !lists {
            bind("--bind", &self.own);
            for says in [COMMON, "gitdir", "config.worktree"].map(|says| self.own.join(says)) {
                if is_file(&says) {
                    bind("--ro-bind-try", &says);
                }
            }
        }
        held.args(["--setenv", "TMPDIR", SCRATCH, "--"]).arg(git.get_program()).args(git.get_args());
        for (name, value) in git.get_envs() {
            match value {
                Some(value) => held.env(name, value),
                None => held.env_remove(name),
            };
        }
        if let Some(dir) = git.get_current_dir() {
            held.current_dir(dir);
        }
        // What `kernel::git` says of every git, which cannot be read back from one.
        held.stdin(Stdio::null());
        crate::group::leads(&mut held);
        held
    }

    /// Takes away each link that is where git keeps a file, and answers where
    /// they were; why git is not to be asked, where one may be a person's or
    /// could not be taken away. `all` looks at every branch too, and not only at
    /// those that are named: for a git with nothing else to hold it.
    fn look(&self, asked: &[&str], all: bool) -> Result<Vec<String>, String> {
        let folder = Folder::at(&self.common)
            .map_err(|err| format!("`{}` could not be looked at: {err}", self.common.display()))?;
        let mut look = Look { there: self, folder, taken: Vec::new() };
        for (name, is_folder) in A_PERSONS {
            look.is_no_link(Path::new(name), *is_folder)?;
        }
        look.objects()?;
        KEPT_UP.iter().try_for_each(|name| look.away(Path::new(name)))?;
        let part = self.own.strip_prefix(&self.common).unwrap_or(Path::new(""));
        if part != Path::new("") {
            ["logs", "refs"].iter().try_for_each(|name| look.away(&part.join(name)))?;
        }
        for name in FILES.iter().chain(UNDER_WAY) {
            look.away(&part.join(name))?;
        }
        for name in UNDER_WAY {
            look.all_away(&part.join(name))?;
        }
        if all {
            look.all_away(Path::new("logs/refs"))?;
            look.no_folder_led(Path::new("refs"))?;
        } else {
            self.branches(asked).iter().try_for_each(|branch| look.branch(branch))?;
        }
        Ok(look.taken)
    }

    /// The branches git may write as it does what is `asked`: the one checked
    /// out where it is asked, and whatever is named that could be one.
    fn branches(&self, asked: &[&str]) -> Vec<PathBuf> {
        let head = std::fs::read_to_string(self.own.join("HEAD")).unwrap_or_default();
        let on = head.trim().strip_prefix("ref: ");
        let named = asked.iter().copied().filter(|word| !word.is_empty() && !word.starts_with('-'));
        let branch = |word: &str| PathBuf::from(word.strip_prefix("refs/heads/").unwrap_or(word));
        let down = |branch: &PathBuf| branch.components().all(|part| matches!(part, Component::Normal(_)));
        on.into_iter().chain(named).map(branch).filter(down).collect()
    }

    /// `at` as it is said to a person: from the project's top, where the
    /// repository is the project's own.
    fn said(&self, at: &Path) -> String {
        match at.strip_prefix(&self.common) {
            Ok(within) if self.common.ends_with(".git") => {
                Path::new(".git").join(within).display().to_string()
            }
            _ => at.display().to_string(),
        }
    }
}

/// A look at a repository's own folder, held open: nothing in it is come to by
/// way of a link.
struct Look<'a> {
    there: &'a Written,
    folder: Folder,
    taken: Vec<String>,
}

impl Look<'_> {
    fn said(&self, name: &Path) -> String {
        self.there.said(&self.there.common.join(name))
    }

    fn is_no_link(&self, name: &Path, is_folder: bool) -> Result<(), String> {
        match self.folder.look(name) {
            Some((_, _, Is::Link)) => {
                let (wanted, else_) = match is_folder {
                    true => (
                        "folder",
                        "; to have it on another disk, mount a folder of that disk there (`mount --bind`)",
                    ),
                    false => ("file", ""),
                };
                Err(format!(
                    "`{}` is a link, and has to be a {wanted} of the repository's own: the daemon's git would write \
                     wherever it leads. Put the {wanted} itself in its place{else_}",
                    self.said(name)
                ))
            }
            _ => Ok(()),
        }
    }

    /// Takes `name` away, where it is a link.
    fn away(&mut self, name: &Path) -> Result<(), String> {
        let Some((folder, last, Is::Link)) = self.folder.look(name) else { return Ok(()) };
        self.gone(&folder, &last, name)
    }

    fn gone(&mut self, folder: &Folder, last: &OsStr, name: &Path) -> Result<(), String> {
        match folder.take_away(last) {
            Err(err) if err.kind() != std::io::ErrorKind::NotFound => Err(format!(
                "`{}` is a link, where git keeps a file of its own: the daemon's git would write wherever it leads. \
                 It could not be taken away ({err}): take it away",
                self.said(name)
            )),
            _ => {
                self.taken.push(self.said(name));
                Ok(())
            }
        }
    }

    /// The folder `name`, with the names in it; nothing where it is none.
    fn within(&self, name: &Path) -> Option<(Folder, Vec<OsString>)> {
        let (around, last, Is::Folder) = self.folder.look(name)? else { return None };
        let folder = around.within(&last).ok()??;
        let names = folder.names().ok()?;
        Some((folder, names))
    }

    /// Takes away each link in the folder `name`, and in the folders in it.
    fn all_away(&mut self, name: &Path) -> Result<(), String> {
        let Some((folder, names)) = self.within(name) else { return Ok(()) };
        for one in names {
            let at = name.join(&one);
            match folder.is(&one) {
                Ok(Is::Link) => self.gone(&folder, &one, &at)?,
                Ok(Is::Folder) => self.all_away(&at)?,
                _ => {}
            }
        }
        Ok(())
    }

    /// Whether every folder of branches in the folder `name` is one, and no
    /// link to one: git puts a file beside a branch and gives it its name. A
    /// branch that is itself a link it writes in its place.
    fn no_folder_led(&self, name: &Path) -> Result<(), String> {
        let Some((folder, names)) = self.within(name) else { return Ok(()) };
        for one in names {
            let at = name.join(&one);
            match folder.is(&one) {
                Ok(Is::Link) if self.there.common.join(&at).is_dir() => self.is_no_link(&at, true)?,
                Ok(Is::Folder) => self.no_folder_led(&at)?,
                _ => {}
            }
        }
        Ok(())
    }

    /// The same of the folders git keeps objects in, by the first two letters of each.
    fn objects(&self) -> Result<(), String> {
        let Some((folder, names)) = self.within(Path::new("objects")) else { return Ok(()) };
        for one in names.iter().filter(|one| one.len() == 2) {
            if matches!(folder.is(one), Ok(Is::Link)) {
                self.is_no_link(&Path::new("objects").join(one), true)?;
            }
        }
        Ok(())
    }

    /// One branch: the folders on the way to it, and what it was at.
    fn branch(&mut self, branch: &Path) -> Result<(), String> {
        let ways: Vec<&Path> = branch.ancestors().skip(1).filter(|way| *way != Path::new("")).collect();
        for way in ways.iter().rev() {
            self.is_no_link(&Path::new("refs/heads").join(way), true)?;
            self.away(&Path::new("logs/refs/heads").join(way))?;
        }
        self.away(&Path::new("logs/refs/heads").join(branch))
    }
}
