//! What an agent may do with its project's repository, behind its wall:
//! the word its slot says and what of the repository's own folder that
//! shows. It is the wall's, and came out of `agents`, which still offers
//! it as `agents::repository` and asks whether anything is kept from the
//! agent there.
//!
//! A repository's own folder is two things at once. It is the history of
//! the project, which an agent may well be meant to read, add to and
//! rearrange. And it is where git is told what to run: its settings and
//! its hooks, which whoever next asks git for something runs, and the
//! daemon asks with no wall around it. So how much of it an agent's
//! program may change is said of the agent, a word of four, and whatever
//! the word, what git would run stays as it is:
//!
//! - `off`: the repository is not there.
//! - `read`: it is there to read. What the agent changes is committed for
//!   it by whatever gave it the work (`std/lane-round`).
//! - `commit`: it may commit its own work. In a card's worktree that is
//!   the worktree's own state, new objects, and the branch it is on with
//!   those named beside it; the project's own branch is not its to move.
//!   In the project itself it is the branches, and nothing else.
//! - `write`: all of it, but what git would run. The list of worktrees is
//!   not its to add to or take from: what git would run in one that is made
//!   while the program works is held only by all of the list being held.
//!
//! An agent that part of its project is kept from (`studio::closed`) has
//! no repository whatever the word, where the repository holds anything
//! of that part: its history would show what the wall hides.

use std::path::{Path, PathBuf};

use kernel::{Error, Result, whole};

use crate::Shown;

/// How much of its project's repository an agent's program may change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Git {
    Off,
    Read,
    Commit,
    Write,
}

const WORDS: &[(&str, Git)] =
    &[("off", Git::Off), ("read", Git::Read), ("commit", Git::Commit), ("write", Git::Write)];

impl Git {
    pub fn word(self) -> &'static str {
        WORDS.iter().find(|(_, git)| *git == self).map_or("read", |(word, _)| word)
    }

    pub fn parse(word: &str) -> Option<Git> {
        WORDS.iter().find(|(known, _)| *known == word).map(|(_, git)| *git)
    }

    /// What a slot is to have: as said; unsaid, as it had (`had`, the word
    /// of the slot that is there); and a new one reads.
    pub fn said(said: Option<&str>, had: Option<&str>) -> Result<Git> {
        match said.map(str::trim).filter(|word| !word.is_empty()) {
            Some(word) => Git::parse(word).ok_or_else(|| {
                let known: Vec<&str> = WORDS.iter().map(|(word, _)| *word).collect();
                Error::invalid(format!(
                    "`{word}` is not something an agent may do with a repository; there are: {}",
                    known.join(", ")
                ))
            }),
            None => Ok(had.and_then(Git::parse).unwrap_or(Git::Read)),
        }
    }

    /// What a slot may do in a turn: what it was told (`said`, its word),
    /// held to reading where it is held to reading everything (`reads`),
    /// and to nothing where the repository `holds` something that is kept
    /// from it.
    pub fn of(said: &str, reads: bool, holds: bool) -> Git {
        let said = Git::parse(said).unwrap_or(Git::Read);
        match (holds, reads) {
            (true, _) => Git::Off,
            (false, true) => said.min(Git::Read),
            (false, false) => said,
        }
    }
}

/// The worktree's own part of the repository, from what its `.git` file
/// says, where that is one of this repository's.
fn own_part(lane: &Path, repository: &Path) -> Option<PathBuf> {
    let said = std::fs::read_to_string(lane.join(".git")).ok()?;
    let at = said.lines().find_map(|line| line.strip_prefix("gitdir:"))?.trim();
    let own = whole::whole(&lane.join(at)).ok()?;
    let among = whole::whole(repository).ok()?.join("worktrees");
    whole::same(own.parent()?, &among).then_some(own)
}

/// The folder of a repository's own that says what the branches of pieces of
/// work are called, where not as always (`places::branched`, which alone
/// writes there). Held with the rest: the daemon merges, sends and deletes
/// the branch it reads there.
pub const NAMES: &str = "lanes";

/// The folders git goes by in a repository's own: the settings and hooks of
/// what is inside it from elsewhere, and remotes as they were once written
/// down. With them, what the branches of pieces of work are called.
const FOLDERS: [&str; 4] = ["modules", "remotes", "branches", NAMES];

/// What git would run or go by, in a repository's own folder: shown as it
/// is, whatever else there may be changed. Asked once [`holds`] said that
/// it can be.
///
/// The settings are one file, and what is laid on it goes when a git
/// outside puts another in its place, as every git that writes them does.
/// So nothing the daemon asks of git writes them (`places`); and a person's
/// own `git config` opens them to a program that is running until it ends.
fn as_it_is(shown: &mut Shown, repository: &Path) {
    for run in ["config", "hooks"].iter().chain(&FOLDERS) {
        shown.read(&repository.join(run));
    }
    shown.shut(&repository.join("config.worktree"));
}

/// Has everything git goes by be there in a repository's own folder, since a
/// wall holds only what is there as it is planned: an empty folder, where
/// there was none, says nothing to git. The folder of the worktrees' parts,
/// where all of it can be held. Nothing, where something of it is a link,
/// which whoever may change what is around it can put another way; all of
/// the repository is then only read. A link in place of the hooks alone is
/// let be: some keep them so, and the daemon's git runs none.
fn holds(repository: &Path) -> Option<PathBuf> {
    let _ = a_folder(&repository.join("hooks"));
    // A repository may have no settings, which is what an empty file says.
    let config = repository.join("config");
    let _ = std::fs::OpenOptions::new().write(true).create_new(true).open(&config);
    let is_file = std::fs::symlink_metadata(&config).is_ok_and(|there| there.is_file());
    let folders = FOLDERS.iter().all(|folder| a_folder(&repository.join(folder)).is_ok());
    if is_file && folders { parts_of(repository) } else { None }
}

/// The folder [`NAMES`] of the repository whose own folder is `repository`,
/// made where there is none; nothing, where it is no folder of its own.
pub fn names_of(repository: &Path) -> Option<PathBuf> {
    let names = repository.join(NAMES);
    a_folder(&names).is_ok().then_some(names)
}

/// The same, of one worktree's part: where the rest of the repository is,
/// and its own settings.
fn part_as_it_is(shown: &mut Shown, own: &Path) {
    for says in ["commondir", "gitdir"] {
        shown.read(&own.join(says));
    }
    shown.shut(&own.join("config.worktree"));
}

/// What is kept in the folder of the worktrees' parts beside them, and is
/// no worktree's: a name git gives none.
const KEPT: &str = ".kept";

/// Says in it that it stays: git takes away none that has this file.
const STAYS: &str = "This is no worktree. It keeps the folder it is in there when the last worktree goes, so that what \
                     is shown of that folder behind a wall stays shown as it is.\n";

/// Whether `path` is a folder, and not a link to one: whoever may change
/// what is around a link says where it leads.
fn is_folder(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|there| there.is_dir())
}

/// The folder a repository keeps its worktrees' parts in, there whether it
/// has a worktree or not, and there for good. What a wall says of a folder
/// goes when the folder does, and git takes this one away with the last
/// worktree and makes it again with the next: that one would be the
/// program's to change. Nothing, where it cannot be so.
fn parts_of(repository: &Path) -> Option<PathBuf> {
    let parts = repository.join("worktrees");
    let kept = parts.join(KEPT);
    let there = || is_folder(&parts) && is_folder(&kept) && kept.join("locked").is_file();
    // A git that is taking the folder away just now, or what is unfinished
    // in it, may do so between the two: then they are made again.
    let make = || a_folder(&parts).and_then(|()| stays(&kept, "locked", STAYS));
    (0..8).any(|_| there() || (make().is_ok() && there())).then_some(parts)
}

/// Makes the folder `at`, where it is not there: an error, where something
/// else is, a link to a folder too.
fn a_folder(at: &Path) -> std::io::Result<()> {
    std::fs::create_dir(at).or_else(|err| if is_folder(at) { Ok(()) } else { Err(err) })
}

/// Makes `folder` with the file `name` in it saying `says`. The daemon
/// writes it with no wall, so a link somebody left there is not followed.
fn stays(folder: &Path, name: &str, says: &str) -> std::io::Result<()> {
    use std::io::Write;
    a_folder(folder)?;
    let new = std::fs::OpenOptions::new().write(true).create_new(true).open(folder.join(name));
    match new {
        Ok(mut file) => file.write_all(says.as_bytes()),
        Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(err) => Err(err),
    }
}

/// The folder of `project` that its cards' worktrees are in, there whether
/// a card has one or not, with the list that has git pass over it
/// (`places` writes the same one): a wall can hold only what is there as
/// it is planned. Nothing, where there is no such folder of its own.
pub fn lanes_of(project: &Path) -> Option<PathBuf> {
    apart(project.join(".lanes"))
}

/// The same of the folder that what is built is checked out in
/// (`place.checkout`), one worktree for each environment.
pub fn builds_of(project: &Path) -> Option<PathBuf> {
    apart(project.join(kernel::git::BUILDS))
}

/// `folder`, there with the list that has git pass over it.
fn apart(folder: PathBuf) -> Option<PathBuf> {
    // Without its list the folder is held all the same.
    let _ = stays(&folder, ".gitignore", "*\n");
    is_folder(&folder).then_some(folder)
}

/// Shows the lanes of `project`, a repository, to a program that may change
/// all of the project: each that is there is its to change, but for the
/// file that says where its repository is. One made later is in the folder
/// that is only read, that file with it.
pub(crate) fn show_lanes(shown: &mut Shown, project: &Path) {
    show_worktrees(shown, lanes_of(project), &project.join(".lanes"), |_| true);
}

/// Shows the checkouts of what is built in `project` the same way. One that
/// works in such a checkout is given that one and reads the others, any of
/// which may be made anew just as it starts.
pub(crate) fn show_builds(shown: &mut Shown, project: &Path) {
    let builds = builds_of(project);
    let own = builds.as_deref().and_then(|builds| build_in(shown, builds));
    let its = |build: &Path| own.as_deref().is_none_or(|own| whole::whole(build).is_ok_and(|at| at == own));
    show_worktrees(shown, builds.clone(), &project.join(kernel::git::BUILDS), its);
}

/// The checkout in `builds` that the program works in, or in a folder of.
fn build_in(shown: &Shown, builds: &Path) -> Option<PathBuf> {
    let builds = whole::whole(builds).ok()?;
    shown.work().ancestors().find(|dir| dir.parent() == Some(&*builds)).map(Path::to_path_buf)
}

/// Shows the worktrees in the folder `all`, which is only read where it
/// could be `held`; each that is there and is `its` is given back on top of
/// it, but for the file that says where its repository is.
fn show_worktrees(shown: &mut Shown, held: Option<PathBuf>, all: &Path, its: impl Fn(&Path) -> bool) {
    if let Some(held) = &held {
        shown.read(held);
    }
    for worktree in std::fs::read_dir(all).into_iter().flatten().flatten().map(|entry| entry.path()) {
        if held.is_some() && !its(&worktree) {
            continue;
        }
        let says = worktree.join(".git");
        // One with no such file yet is being made: the file, once there,
        // would be the program's to change.
        if held.is_some() && is_folder(&worktree) && says.exists() {
            shown.change(&worktree);
        }
        shown.read(&says);
    }
}

/// Shows `project`'s repository to a program that may do `git` with it,
/// working in the project or in `lane`, a card's worktree of it. Where
/// there is no repository nothing is shown, and whoever asks says whether
/// one may be made.
pub fn show(shown: &mut Shown, git: Git, project: &Path, lane: Option<&Path>) {
    let repository = project.join(".git");
    // What says where a worktree's repository is cannot be put another way.
    if let Some(lane) = lane {
        shown.read(&lane.join(".git"));
    }
    // One that is itself a part of another's is left to be read.
    if !repository.is_dir() {
        shown.read(&repository);
        return;
    }
    // A folder of that name with no repository in it, as is left where a
    // wall showed that there is none, says the same to the next: one of the
    // program's own making is not to be made there.
    if !kernel::git::is_one(&repository) {
        return shown.hide(&repository);
    }
    let own = lane.and_then(|lane| own_part(lane, &repository));
    match (git, lane.is_some(), own) {
        (Git::Off, _, _) => shown.hide(&repository),
        (Git::Read, _, _) | (Git::Commit, true, None) => shown.read(&repository),
        (Git::Commit, _, Some(own)) => {
            shown.read(&repository);
            shown.change_lane_git(&repository.join("objects"));
            shown.change_lane_git(&own);
            part_as_it_is(shown, &own);
            // The branch it is on, with those named beside it: a ref is
            // written by a file beside it being given its name.
            let head = std::fs::read_to_string(own.join("HEAD")).unwrap_or_default();
            let beside = head.trim().strip_prefix("ref: ").and_then(|branch| Path::new(branch).parent());
            if let Some(beside) = beside.filter(|beside| beside.starts_with("refs/heads")) {
                shown.change_lane_git(&repository.join(beside));
                shown.change_lane_git(&repository.join("logs").join(beside));
            }
        }
        (Git::Commit, false, None) => {
            // Where what git goes by cannot be held, all of it is only read.
            if holds(&repository).is_none() {
                return shown.read(&repository);
            }
            shown.change(&repository);
            as_it_is(shown, &repository);
            for kept in ["worktrees", "refs/tags", "refs/remotes", "packed-refs", "info"] {
                shown.read(&repository.join(kept));
            }
        }
        (Git::Write, _, _) => {
            let Some(parts) = holds(&repository) else { return shown.read(&repository) };
            shown.change(&repository);
            as_it_is(shown, &repository);
            // A sibling build can be removed and replaced between planning
            // the wall and starting bwrap. Even a complete pair of files
            // seen here need not exist then. Give a build its own entry
            // alone, including when it runs from a subfolder.
            let build = build_in(shown, &project.join(kernel::git::BUILDS));
            if let Some(own) = build.and_then(|dir| own_part(&dir, &repository)) {
                shown.private(&parts);
                shown.change(&own);
                part_as_it_is(shown, &own);
                return;
            }
            // The folder itself is only read, so that the part of a
            // worktree made while the program runs is too, and each part
            // that is there now is given back on top of it.
            shown.read(&parts);
            let there = std::fs::read_dir(&parts).into_iter().flatten().flatten().map(|part| part.path());
            for part in there.filter(|part| is_folder(part) && !part.ends_with(KEPT)) {
                // One that is half made, or half taken away, is only read,
                // whole. Nothing else here would refuse the start once it
                // is gone, and its settings alone, shut, would have the
                // wall's holder make its folder again, with an empty file
                // in it and nothing that says whose it is.
                if part.join("commondir").exists() && part.join("gitdir").exists() {
                    shown.change(&part);
                    part_as_it_is(shown, &part);
                } else {
                    shown.read(&part);
                }
            }
        }
    }
}
