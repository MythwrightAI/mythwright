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
//!   too, so that no link inside the repository leads there either. It is made as
//!   every wall is ([`Walls::held_over_the_device`]), so a program that is still at work gains
//!   nothing by putting a link back, before the start or as the wall is made.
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
use std::process::{Command, Output, Stdio};
use std::sync::Mutex;

use kernel::git::{self, BUILDS};
use kernel::whole;

use crate::Walls;
use crate::opened::{Folder, Is};
use crate::repository::{COMMON, FOLDERS, LANES, PARTS, asked_in, common_of, is_file, led_elsewhere};
use crate::wall::apart::plain;
use crate::wall::device::May;

mod unmade;

pub use unmade::never_asked;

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

/// `git`, which is asked `asked` in `dir` of `project` and has been told so, to
/// be started so that it writes nowhere but there; why it is not to be started
/// at all, where a link is in the way that nobody but a person takes away.
/// `signs` says that the person's settings have commits signed.
pub fn ready(
    walls: &Walls,
    project: &Path,
    dir: &Path,
    git: Command,
    asked: &[&str],
    signs: bool,
) -> Result<Ready, String> {
    if !git::writes(asked) {
        return Ok(Ready { git, held: false, taken: Vec::new(), unheld: None });
    }
    let there = Written::of(project, dir, true)?;
    let alone = git::reaches_out(asked) || (signs && git::makes_commits(asked));
    let holds = match walls {
        Walls::Held(_) if !alone => Some(can(walls)),
        _ => None,
    };
    // Only what the system cannot hold leaves the look alone. What could not be
    // planned here is no reason to: a program at work may have seen to that.
    let behind = (holds == Some(Ok(()))).then(|| match &there {
        Some(there) => there.behind(walls, &git, git::lists(asked)),
        // Git says itself that there is no repository, and has none to write in
        // where one is put there just then.
        None => behind(walls, Vec::new(), &git),
    });
    let behind = behind.transpose().map_err(|why| unmade::raced(&why))?;
    let taken = there.map_or(Ok(Vec::new()), |there| there.look(asked, behind.is_none()))?;
    let unheld = holds.and_then(Result::err);
    Ok(Ready { held: behind.is_some(), git: behind.unwrap_or(git), taken, unheld })
}

/// Whether the index of the worktree at `dir` of `project` is git's own file:
/// through a link it would read, and then write, whatever that leads to. Asked
/// before anything is, since git's own words for what it reads there say nothing
/// of a link.
pub fn has_its_index(project: &Path, dir: &Path) -> Result<(), String> {
    // Where git is led elsewhere, only what writes is refused for it (`ready`).
    let Ok(Some(there)) = Written::of(project, dir, false) else { return Ok(()) };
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

/// Whether the system holds a wall of this kind, and in a sentence why not. It
/// is not the wall a program is held behind (`Walls::can`), and may be refused
/// where that one is held: every mount of the device is in it, and has to be let
/// be shown only to read. One that cannot be (which a holder from 0.12.0 on stops
/// at) leaves the look alone, for every git here. So the shape that is used is
/// tried, with git itself, once for each holder: first as the daemon starts
/// (`Hosting::tries_its_walls`). A disk mounted later can have it refused all the
/// same, so it is tried again where a git was refused its wall ([`never_asked`]).
pub fn can(walls: &Walls) -> Result<(), String> {
    walls.can()?;
    let Walls::Held(holder) = walls else { return Ok(()) };
    let mut tried = TRIED.lock().expect("walls lock");
    if let Some(known) = tried.get(holder) {
        return known.clone();
    }
    let found = tries(walls).map_err(|why| unmade::cannot(holder, &why));
    tried.insert(holder.clone(), found.clone());
    found
}

/// What was found of each holder, and why not.
static TRIED: Mutex<BTreeMap<PathBuf, Result<(), String>>> = Mutex::new(BTreeMap::new());

/// Asks git which it is behind such a wall, with a folder to change and a file
/// in it only to read. Nothing is written there.
fn tries(walls: &Walls) -> Result<(), String> {
    let own = crate::proc::program().and_then(|own| whole::whole(own).ok());
    let mut lays = Vec::new();
    if let Some((own, folder)) = own.as_ref().and_then(|own| Some((own, own.parent()?))) {
        lays.push((May::Change, folder.to_path_buf()));
        lays.push((May::Read, own.clone()));
    }
    // Not in the folder the daemon was started in, which may be anybody's to change.
    let mut trial = behind(walls, lays, git::asking_version().current_dir("/"))?;
    let ran = trial.output().map_err(|err| format!("it could not be started: {err}"))?;
    if ran.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&ran.stderr);
    let why = said.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or("it gave no reason");
    Err(plain(why).into_owned())
}

/// Where there is a place for what is not kept, behind the wall, and the
/// variable that says so: the system's own is not to be written.
pub const SCRATCH: (&str, &str) = ("TMPDIR", "/dev/shm");

/// What starts `git` behind a wall that shows the whole device to read, and
/// `lays` over it, each as it is said.
fn behind(walls: &Walls, lays: Vec<(May, PathBuf)>, git: &Command) -> Result<Command, String> {
    let from = git.get_current_dir().map(Path::to_path_buf).or_else(|| std::env::current_dir().ok());
    let words = walls.held_over_the_device(lays, from)?;
    let mut held = Command::new(&words[0]);
    held.args(&words[1..]).arg(git.get_program()).args(git.get_args());
    for (name, value) in git.get_envs() {
        match value {
            Some(value) => held.env(name, value),
            None => held.env_remove(name),
        };
    }
    held.env(SCRATCH.0, SCRATCH.1);
    // What `kernel::git` says of every git, which cannot be read back from one.
    held.stdin(Stdio::null());
    crate::group::leads(&mut held);
    Ok(held)
}

/// What is said beside git's own words where it, or what it started, was refused
/// to write behind the wall: the system says only that it may not.
pub const ELSEWHERE: &str = "The daemon's git, and a filter or a merge driver that it starts, may write only in the \
                             repository and in the folder it works in; anywhere else is `Read-only file system` to \
                             them. Have what was to write elsewhere keep that in the repository. For a store of large \
                             files, take the setting that moves it (`lfs.storage`) out of your git settings: its \
                             default place is inside the repository";

/// Whether something `ran` behind the wall was refused so, by what was said:
/// also where git ended well, having gone on without it.
pub fn was_elsewhere(ran: &Output) -> bool {
    let refused =
        |said: &[u8]| String::from_utf8_lossy(said).to_ascii_lowercase().contains("read-only file system");
    refused(&ran.stderr) || refused(&ran.stdout)
}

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
    (PARTS, true),
    ("packed-refs", false),
    ("shallow", false),
];

/// Where `dir` is a card's worktree of `project` or a build's, or in one: the
/// project, whole, and the way there from its top, as it is named.
fn placed<'a>(project: &Path, dir: &'a Path) -> Option<(PathBuf, &'a Path)> {
    let within = dir.strip_prefix(project).ok()?;
    if ![LANES, BUILDS].iter().any(|all| within.starts_with(all)) {
        return None;
    }
    Some((whole::whole(project).ok()?, within))
}

/// `at` by its own name, in the folder it is in as that is, whole.
fn named(at: &Path) -> Option<PathBuf> {
    Some(whole::whole(at.parent()?).ok()?.join(at.file_name()?))
}

/// Where the folder `found`, by which git goes in `top`, reads as a worktree's
/// part: the repository's own folder, by its own name, and the part's. In
/// `modules` are repositories, of which one can be called so.
fn part_of<'a>(top: &Path, found: &'a Path) -> Option<(PathBuf, &'a OsStr)> {
    let of = found.parent().filter(|list| found != top && list.ends_with(PARTS)).and_then(Path::parent)?;
    Some((named(of).filter(|_| !of.ends_with("modules"))?, found.file_name()?))
}

/// What is said where `.git` in `top` is a link, with what puts right the
/// worktrees that were made meanwhile: git writes in each where the link led.
fn is_a_link(top: &Path) -> String {
    let at = top.join(".git");
    let (wanted, then) = match at.is_file() {
        true => ("file", String::new()),
        false => (
            "folder",
            format!(
                ". A worktree, such as a card's, may still name the place it was in: once the folder is back, run \
                 `git worktree repair` in `{}`, which puts that right in each",
                top.display()
            ),
        ),
    };
    format!(
        "`{}` is a link, and has to be the folder of the repository, or the file in which git says where that is: the \
         daemon's git would write wherever it leads. Put the {wanted} itself in its place{then}",
        at.display()
    )
}

/// Why nothing is to be written by a git asked in `dir`, a whole path, where
/// it comes to the repository by a link: `.git` is one, or it is a file that
/// names one. A link in the place of a worktree's part is looked at later
/// ([`Look::parts`]).
fn come_to_by_no_link(dir: &Path) -> Result<(), String> {
    let Some((top, found)) = asked_in(dir) else { return Ok(()) };
    if top.join(".git").is_symlink() {
        return Err(is_a_link(&top));
    }
    let part = part_of(&top, &found);
    let named = part.as_ref().map(|(common, _)| common.clone()).or_else(|| named(&found));
    let Some(link) = named.filter(|named| named.is_symlink()) else { return Ok(()) };
    // Git takes such a file for right, so `git worktree repair` leaves it as it is.
    let say = whole::whole(&link).map_or_else(
        |_| "name that folder".to_string(),
        |real| {
            let real = part.map_or_else(|| real.clone(), |(_, name)| real.join(PARTS).join(name));
            format!("say `gitdir: {}`", real.display())
        },
    );
    // As it is said where the wall met one that was put there since (`unmade::by_a_link`).
    Err(format!(
        "`{}` is a link, and has to be the folder itself where a `.git` file names it as the repository's: the daemon's \
         git would write wherever it leads. Have the file that names it, `{}`, {say}",
        link.display(),
        top.join(".git").display()
    ))
}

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
    /// Those of git asked in `dir`, for `project`; nothing where no repository is
    /// found, and why it is not to be asked, where it is led to another than the
    /// project's.
    ///
    /// A worktree, its part and the repository are given by their own names, and
    /// not by where those lead: a link in the place of one, there as this looks,
    /// would else be taken for the place itself, and shown to be written.
    ///
    /// What `writes` is refused where the project comes to its repository by a
    /// link, wherever git is asked: a worktree's own `.git` is a file, which may
    /// name where that leads and say nothing of it. What reads goes on there.
    fn of(project: &Path, dir: &Path, writes: bool) -> Result<Option<Written>, String> {
        let placed = placed(project, dir);
        let whole = |at: &Path| whole::whole(at).ok();
        if writes && let Some(project) = whole(project) {
            come_to_by_no_link(&project)?;
        }
        let Some(dir) = placed.as_ref().map(|(project, within)| project.join(within)).or_else(|| whole(dir))
        else {
            return Ok(None);
        };
        if writes {
            come_to_by_no_link(&dir)?;
        }
        let Some((top, found)) = asked_in(&dir) else { return Ok(None) };
        let its_own = top.join(".git");
        if found == its_own && found.is_symlink() {
            return Err(is_a_link(&top));
        }
        // Gone by what is written there alone, which only git writes, and by nothing that may be another the next
        // moment.
        let (own, common) = match (part_of(&top, &found), named(&found)) {
            (Some((common, name)), _) => (Some(common.join(PARTS).join(name)), Some(common)),
            (_, own) if found == its_own || !found.join(COMMON).exists() => (own.clone(), own),
            (_, own) => (own, common_of(&dir)),
        };
        let (Some(own), Some(common)) = (own, common) else { return Ok(None) };
        let projects = placed.as_ref().map(|(project, _)| common_of(project));
        let its = projects.is_none_or(|own| own.is_some_and(|own| whole::same(&own, &common)));
        if !its || !own.starts_with(&common) {
            let place = placed.map_or(&*top, |(_, within)| within);
            return Err(led_elsewhere(&place.display().to_string(), &found));
        }
        Ok(Some(Written { dir, top, own, common }))
    }

    /// What starts `git` so that it may write only here. Where it writes the
    /// list of worktrees (`lists`) that is its to change, with the folders they
    /// are in; and otherwise neither is, but for its own part.
    fn behind(&self, walls: &Walls, git: &Command, lists: bool) -> Result<Command, String> {
        let mut lays = vec![(May::Change, self.top.clone()), (May::Change, self.common.clone())];
        let common = |name: &&str| self.common.join(name);
        let mut read: Vec<PathBuf> = ["config", COMMON, "config.worktree"].iter().map(common).collect();
        read.extend(FOLDERS.iter().map(common));
        if !lists {
            read.push(self.common.join(PARTS));
            // What is worked there is another git's, asked there.
            read.extend([LANES, BUILDS].map(|worktrees| self.dir.join(worktrees)));
        }
        // One that is not there is left out, and one that is a link is looked
        // behind: what it leads to is what git goes by.
        lays.extend(read.iter().filter_map(|at| Some((May::Read, whole::whole(at).ok()?))));
        if self.own != self.common && !lists {
            lays.push((May::Change, self.own.clone()));
            let says = [COMMON, "gitdir", "config.worktree"].map(|says| self.own.join(says));
            lays.extend(says.into_iter().filter(|says| is_file(says)).map(|says| (May::Read, says)));
        }
        behind(walls, lays, git)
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
        look.parts(asked)?;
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

    /// Whether git, doing what is `asked`, may write in the part `name` of
    /// another worktree than the one it is asked in, or empty it: what goes over
    /// the whole list does, and of the rest what names that worktree, which is
    /// the one its part says it is of.
    fn reaches(&self, name: &OsStr, asked: &[&str]) -> bool {
        if !git::lists(asked) {
            return false;
        }
        if ["prune", "repair", "maintenance"].iter().any(|all| asked.contains(all)) {
            return true;
        }
        // Read as a plain file and no more: what is behind the link may be anything.
        let part = self.common.join(PARTS).join(name);
        let says = Folder::at(&part).and_then(|part| part.read(OsStr::new("gitdir"), 1 << 16));
        let Ok(Some(says)) = says else { return false };
        let says = part.join(String::from_utf8_lossy(&says).trim_end());
        let Some(its) = says.parent().and_then(named) else { return false };
        asked.iter().any(|word| named(&self.dir.join(word)).is_some_and(|at| at == its))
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
            Some((_, _, Is::Link)) => Err(self.a_link(name, is_folder)),
            _ => Ok(()),
        }
    }

    /// What is said where `name` was seen to be a link: told, and not looked at again.
    fn a_link(&self, name: &Path, is_folder: bool) -> String {
        let (wanted, or) = match is_folder {
            true => {
                ("folder", "; to have it on another disk, mount a folder of that disk there (`mount --bind`)")
            }
            false => ("file", ""),
        };
        format!(
            "`{}` is a link, and has to be a {wanted} of the repository's own: the daemon's git would write wherever it \
             leads. Put the {wanted} itself in its place{or}",
            self.said(name)
        )
    }

    /// Whether each worktree's part that git writes in, or takes away, as it
    /// does what is `asked` is a folder and no link to one: that of the worktree
    /// it is asked in, and those it reaches by the list ([`Written::reaches`]).
    fn parts(&self, asked: &[&str]) -> Result<(), String> {
        let own = self.there.own.strip_prefix(self.there.common.join(PARTS)).ok().map(Path::as_os_str);
        let Some((folder, names)) = self.within(Path::new(PARTS)) else { return Ok(()) };
        let led = names.iter().find(|name| {
            matches!(folder.is(name), Ok(Is::Link))
                && (own == Some(name.as_os_str()) || self.there.reaches(name, asked))
        });
        let Some(name) = led else { return Ok(()) };
        // A disk is mounted for all of them, and not for one that goes with its worktree.
        Err(format!(
            "`{}` is a link, and has to be the folder in which git keeps what is that worktree's: the daemon's git would \
             write wherever it leads, or empty it. Put the folder itself in its place. Where that is gone, keep what you \
             want of the worktree somewhere else and take both away, the worktree and this link: the factory makes a \
             card's worktree again, on its branch",
            self.said(&Path::new(PARTS).join(name))
        ))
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
    /// branch that is itself a link it writes in its place: so of what was seen to
    /// be a link it is asked whether it leads to a folder, and never whether it is
    /// one still.
    fn no_folder_led(&self, name: &Path) -> Result<(), String> {
        let Some((folder, names)) = self.within(name) else { return Ok(()) };
        for one in names {
            let at = name.join(&one);
            match folder.is(&one) {
                Ok(Is::Link) if self.there.common.join(&at).is_dir() => return Err(self.a_link(&at, true)),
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
                return Err(self.a_link(&Path::new("objects").join(one), true));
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
