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
//! What git goes by can be held only where it is a file or a folder of the
//! project's own. A link stays in what the program may change, and whoever
//! may change that says where it leads. So where one is in the place of
//! something held here, what is around it is only read, and whoever is
//! stopped by that is told why ([`Unheld`]).
//!
//! An agent that part of its project is kept from (`studio::closed`) has
//! no repository whatever the word, where the repository holds anything
//! of that part: its history would show what the wall hides.

use std::path::{Path, PathBuf};

use kernel::git::BUILDS;
use kernel::{Error, whole};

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
    pub fn said(said: Option<&str>, had: Option<&str>) -> kernel::Result<Git> {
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

/// Where the `.git` file of a worktree leads git.
enum Leads {
    /// Nowhere: there is no such file, or none git reads as one.
    Nowhere,
    /// To this part of the repository asked about, which may be gone.
    Part(PathBuf),
    /// To anything else: a repository whose settings somebody else wrote.
    Elsewhere(PathBuf),
}

/// Where git is led in `worktree`, for the repository whose own folder,
/// whole, is `common`; everywhere is elsewhere, where there is none.
fn leads(worktree: &Path, common: Option<&Path>) -> Leads {
    let says = worktree.join(".git");
    let Some(to) = is_file(&says).then(|| led_by(&says)).flatten() else { return Leads::Nowhere };
    let of = to.parent().filter(|list| list.ends_with(PARTS)).and_then(Path::parent);
    let of = of.and_then(|of| whole::whole(of).ok());
    match (common, to.file_name()) {
        (Some(common), Some(name)) if of.is_some_and(|of| whole::same(&of, common)) => {
            Leads::Part(common.join(PARTS).join(name))
        }
        _ => Leads::Elsewhere(to),
    }
}

/// The folder that the file `says` leads git to, read as git reads it: all
/// that is after its first word, but for the end of the line.
fn led_by(says: &Path) -> Option<PathBuf> {
    let said = std::fs::read(says).ok()?;
    Some(says.parent()?.join(path_in(said.strip_prefix(b"gitdir: ")?)))
}

/// The path that a file of git's says, whatever bytes are in it.
fn path_in(said: &[u8]) -> PathBuf {
    let ends = said.iter().rposition(|byte| !matches!(byte, b'\n' | b'\r')).map_or(0, |last| last + 1);
    #[cfg(unix)]
    return PathBuf::from(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(&said[..ends]));
    #[cfg(not(unix))]
    return PathBuf::from(String::from_utf8_lossy(&said[..ends]).into_owned());
}

/// Where git asked in `dir`, a whole path, works, as it finds that from there:
/// the top of the files, and the folder it keeps what is that worktree's in.
pub(crate) fn asked_in(dir: &Path) -> Option<(PathBuf, PathBuf)> {
    dir.ancestors().find_map(|top| {
        let own = top.join(".git");
        if own.is_file() {
            return led_by(&own).map(|own| (top.to_path_buf(), own));
        }
        // One with no files beside it is its own folder.
        let is_all = |at: &Path| kernel::git::is_one(at) && at.join("objects").is_dir();
        let own = [own.as_path(), top].into_iter().find(|at| is_all(at))?;
        Some((top.to_path_buf(), own.to_path_buf()))
    })
}

/// The folder that all worktrees of the repository `project` is in share,
/// whole, as git finds it from there: its own; that of the repository it is
/// itself a worktree or a submodule of, where its `.git` is a file; or that
/// of the one it is a folder of.
pub(crate) fn common_of(project: &Path) -> Option<PathBuf> {
    let project = whole::whole(project).ok()?;
    let (_, found) = asked_in(&project)?;
    // The daemon's git is told where one of the project's own is (`kernel::git::own`).
    let own = whole::same(&found, &project.join(".git"));
    let says = if own { None } else { std::fs::read(found.join(COMMON)).ok() };
    whole::whole(&says.map_or_else(|| found.clone(), |says| found.join(path_in(&says)))).ok()
}

/// The worktree's own part of the repository, from what its `.git` file
/// says, where that is one of this repository's and a folder of its own.
fn own_part(lane: &Path, repository: &Path) -> Option<PathBuf> {
    match leads(lane, whole::whole(repository).ok().as_deref()) {
        Leads::Part(part) if part.parent().is_some_and(is_folder) && is_folder(&part) => Some(part),
        _ => None,
    }
}

/// What a program is only shown to read after all, since what git goes by in
/// it could not be held: a link, mostly, where a folder or a file is to be.
/// Whoever may change what is around a link says where it leads, so what is
/// around it is only read; and whoever is stopped by that is told why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unheld {
    pub only: Only,
    /// What is in the way and what to do, with no stop at its end.
    pub why: String,
}

/// What is only read then.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Only {
    /// The project, whole: what is in the way is in its folder.
    Project,
    /// The folder the program works in: a card's worktree.
    Place,
    /// The repository, whose list of worktrees could not be held.
    Worktrees,
    /// The repository, for anything else in it.
    Repository,
}

impl Only {
    /// What that is, to the program that works there.
    pub fn words(self) -> &'static str {
        match self {
            Only::Project => "all of the project",
            Only::Place => "the folder you work in",
            Only::Worktrees | Only::Repository => "the project's repository",
        }
    }
}

impl Unheld {
    /// Whether a command is not started for it. One whose repository alone
    /// is only read is, and is told so: most never write there.
    pub(crate) fn stops(&self) -> bool {
        self.only != Only::Repository
    }
}

/// The folder of a repository's own that says what the branches of pieces of
/// work are called, where not as always (`places::branched`, which alone
/// writes there). Held with the rest: the daemon merges, sends and deletes
/// the branch it reads there.
pub const NAMES: &str = "lanes";

/// The folder of a project that its cards are worked in, from its top.
pub const LANES: &str = ".lanes";

/// The folders git goes by in a repository's own: its hooks, which a
/// person's git runs; the settings and hooks of what is inside it from
/// elsewhere; and remotes as they were once written down. With them, what
/// the branches of pieces of work are called.
pub(crate) const FOLDERS: [&str; 5] = ["hooks", "modules", "remotes", "branches", NAMES];

/// The file that leads git from a worktree's part to the repository, and
/// from a repository's own folder to another's where it has one.
pub(crate) const COMMON: &str = "commondir";

/// The folder of a repository's own that has a part for each worktree.
pub(crate) const PARTS: &str = "worktrees";

/// What git would run or go by, in a repository's own folder: shown as it
/// is, whatever else there may be changed. Asked once [`holds`] said that
/// it can be.
///
/// The settings are one file, and what is laid on it goes when a git
/// outside puts another in its place, as every git that writes them does.
/// So nothing the daemon asks of git writes them (`places`); and a person's
/// own `git config` opens them to a program that is running until it ends.
fn as_it_is(shown: &mut Shown, repository: &Path) {
    for run in ["config", COMMON].iter().chain(&FOLDERS) {
        shown.read(&repository.join(run));
    }
    shown.shut(&repository.join("config.worktree"));
}

/// Has everything git goes by be there in a repository's own folder, since a
/// wall holds only what is there as it is planned: an empty folder, where
/// there was none, says nothing to git. The folder of the worktrees' parts,
/// where all of it can be held; and what is in the way, where something of it
/// is a link: all of the repository is then only read.
fn holds(repository: &Path) -> Result<PathBuf, Unheld> {
    let parts = parts_of(repository).map_err(|why| Unheld { only: Only::Worktrees, why })?;
    // A repository may have no settings, which is what an empty file says.
    let config = repository.join("config");
    let _ = std::fs::OpenOptions::new().write(true).create_new(true).open(&config);
    let folders = FOLDERS.iter().try_for_each(|folder| {
        let at = repository.join(folder);
        a_folder(&at).map_err(|_| in_the_way(&format!(".git/{folder}"), &at, "folder"))
    });
    let held = folders
        .and_then(|()| its_own_file(repository, ".git", "config"))
        .and_then(|()| none_or_its_own(repository, ".git", "config.worktree"))
        .and_then(|()| leads_nowhere(repository));
    held.map(|()| parts).map_err(|why| Unheld { only: Only::Repository, why })
}

/// Has a repository's own folder say that its settings, branches and
/// objects are in it (`.` in [`COMMON`]), so that no program can say that
/// they are elsewhere: every git asked in the project goes by that file
/// where it is there, a person's too, which is not told as the daemon's is
/// (`kernel::git::own`). An empty one stops git, so it is made whole.
fn leads_nowhere(repository: &Path) -> Result<(), String> {
    let at = repository.join(COMMON);
    let settings = std::fs::read(repository.join("config")).map_err(|err| {
        format!(
            "the repository's settings (`.git/config`) could not be read: {err}. Let whoever runs the factory read \
             that file"
        )
    })?;
    if !is_there(&at) {
        // Git passes over these two settings where that file is there.
        let settings = String::from_utf8_lossy(&settings);
        if sets_worktree(&settings) {
            return Err(
                "the repository's settings say that its files are elsewhere (`core.worktree`), and git \
                        does not go by that once a wall holds where the repository is. Take it out \
                        (`git config --unset core.worktree`)"
                    .into(),
            );
        }
        if sets_bare(&settings) {
            return Err(
                "the repository's settings say that it has no files beside it (`core.bare`), and git does not go by \
                 that once a wall holds where the repository is: every file would look deleted. Its worktrees are \
                 worked in as ever; for programs to change the repository itself, have the project be a clone that \
                 is not bare"
                    .into(),
            );
        }
        whole_at_once(repository, &at, ".\n")
            .map_err(|err| format!("`.git/{COMMON}` could not be made: {err}"))?;
    }
    its_own_file(repository, ".git", COMMON)?;
    match std::fs::read_to_string(&at) {
        Ok(said) if said.trim_end() == "." => Ok(()),
        _ => Err(format!(
            "`.git/{COMMON}` leads git to the settings of another repository. Take that file away, unless you put \
             it there yourself"
        )),
    }
}

/// Makes the file `at` in `folder` saying `says`, never there with less in
/// it, and never in the place of one that is there, which a wall may hold.
fn whole_at_once(folder: &Path, at: &Path, says: &str) -> std::io::Result<()> {
    use std::io::{ErrorKind, Write};
    let make = |at: &Path| {
        let new = std::fs::OpenOptions::new().write(true).create_new(true).open(at);
        new.and_then(|mut file| file.write_all(says.as_bytes()))
    };
    let unfinished = folder.join(format!(".unfinished-{}", kernel::id::secret()));
    let there = |err: std::io::Error| match err.kind() {
        // Another that is started just now made it first.
        ErrorKind::AlreadyExists => Ok(()),
        _ => Err(err),
    };
    let made = make(&unfinished).and_then(|()| std::fs::hard_link(&unfinished, at)).or_else(there);
    let _ = std::fs::remove_file(&unfinished);
    // Not every disk gives a file two names.
    made.or_else(|_| make(at).or_else(there))
}

/// What a repository's settings, as they are written, say for `name`, in
/// whatever section: what is after each such name, on its line.
fn said_for<'a>(settings: &'a str, name: &'a str) -> impl Iterator<Item = &'a str> {
    settings.lines().filter_map(move |line| {
        let line = line.trim_start();
        let line =
            if line.starts_with('[') { line.split_once(']').map_or("", |(_, rest)| rest) } else { line };
        let line = line.trim_start();
        let ends = line.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(line.len());
        line[..ends].eq_ignore_ascii_case(name).then(|| line[ends..].trim())
    })
}

/// Whether they say where its files are.
fn sets_worktree(settings: &str) -> bool {
    said_for(settings, "worktree").next().is_some()
}

/// Whether they say that it has no files beside it: a name alone says so
/// too, and nearly every repository says that it is not so.
fn sets_bare(settings: &str) -> bool {
    said_for(settings, "bare").any(|said| {
        let Some(said) = said.strip_prefix('=') else { return !said.starts_with('-') };
        let said = said.split(['#', ';']).next().unwrap_or_default().trim().trim_matches('"');
        let word = |known: &&str| said.eq_ignore_ascii_case(known);
        ["true", "yes", "on"].iter().any(word) || said.parse::<i64>().is_ok_and(|said| said != 0)
    })
}

/// The folder [`NAMES`] of the repository whose own folder is `repository`,
/// made where there is none; nothing, where it is no folder of its own.
pub fn names_of(repository: &Path) -> Option<PathBuf> {
    let names = repository.join(NAMES);
    a_folder(&names).is_ok().then_some(names)
}

/// The same as [`as_it_is`], of one worktree's part: where the rest of the
/// repository is, and its own settings. Asked once [`part_holds`] said that
/// they can be held.
fn part_as_it_is(shown: &mut Shown, own: &Path) {
    for says in [COMMON, "gitdir"] {
        shown.read(&own.join(says));
    }
    shown.shut(&own.join("config.worktree"));
}

/// Whether what git goes by in one worktree's part can be held; what is in
/// the way, where not.
fn part_holds(own: &Path) -> Result<(), String> {
    let part = format!(".git/worktrees/{}", own.file_name().unwrap_or_default().to_string_lossy());
    [COMMON, "gitdir"].iter().try_for_each(|says| its_own_file(own, &part, says))?;
    none_or_its_own(own, &part, "config.worktree")
}

/// What is kept in the folder of the worktrees' parts beside them, and is
/// no worktree's: a name git gives none.
const KEPT: &str = ".kept";

/// Says in it that it stays: git takes away none that has this file.
const STAYS: &str = "This is no worktree. It keeps the folder it is in there when the last worktree goes, so that what \
                     is shown of that folder behind a wall stays shown as it is.\n";

/// Whether `path` is a folder, and not a link to one: whoever may change
/// what is around a link says where it leads.
pub fn is_folder(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|there| there.is_dir())
}

/// The same of a file.
pub fn is_file(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|there| there.is_file())
}

/// Whether anything is at `path`, a link that leads nowhere too.
fn is_there(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

/// What is said where `path`, called `name`, is to be a `wanted` of its own and is not one.
fn in_the_way(name: &str, path: &Path, wanted: &str) -> String {
    match is_a(path) {
        Some(is) => {
            format!(
                "`{name}` is {is}, and has to be a {wanted} of its own. Put the {wanted} itself in its place"
            )
        }
        None => format!("`{name}` is not there, and could not be made"),
    }
}

/// What is at `path`, in a word; nothing, where nothing is.
fn is_a(path: &Path) -> Option<&'static str> {
    let there = std::fs::symlink_metadata(path).ok()?;
    let is = [(there.is_symlink(), "a link"), (there.is_dir(), "a folder"), (there.is_file(), "a file")];
    Some(is.into_iter().find(|(is, _)| *is).map_or("something else", |(_, word)| word))
}

/// What a person does about a place the factory made, to have it anew: git
/// adds no worktree where its list has one that is gone.
const ANEW: &str = "and the factory makes the folder (`git worktree prune` in the project first, where git still \
                    lists it)";

fn its_own_file(folder: &Path, called: &str, name: &str) -> Result<(), String> {
    let at = folder.join(name);
    if is_file(&at) { Ok(()) } else { Err(in_the_way(&format!("{called}/{name}"), &at, "file")) }
}

fn none_or_its_own(folder: &Path, called: &str, name: &str) -> Result<(), String> {
    if is_there(&folder.join(name)) { its_own_file(folder, called, name) } else { Ok(()) }
}

/// Whether nothing the daemon's git goes by in `project` is behind a link
/// that a program which may change the project could write through, however
/// much of the repository itself it is only shown to read. In a worktree, its
/// part and the names of branches only git and the daemon write, and neither
/// writes a link, so none is let pass there. Of the rest, one that leads out
/// of the project is held by the folder it is in; and hooks are a person's
/// own to keep in their project, as `core.hooksPath` has them: the daemon's
/// git runs none.
fn none_leads_within(project: &Path) -> Result<(), String> {
    let repository = project.join(".git");
    let files = ["config", "config.worktree", COMMON].map(|name| repository.join(name)).into_iter();
    let mut asked: Vec<(PathBuf, &str)> = files.map(|at| (at, "file")).collect();
    for name in FOLDERS.iter().filter(|name| **name != "hooks").chain(&[PARTS, "info"]) {
        asked.push((repository.join(name), "folder"));
    }
    ["remotes", "branches", "info"].iter().for_each(|name| all_in(&repository.join(name), &mut asked));
    of_modules(&repository.join("modules"), &mut asked);
    if let Some((at, wanted)) = asked.iter().find(|(at, _)| leads_within(at, project)) {
        return Err(in_the_way(&from_the_top(project, at), at, wanted));
    }
    inside(&repository.join(NAMES)).try_for_each(|name| no_link(project, &name, "file"))?;
    let common = whole::whole(&repository).unwrap_or(repository);
    inside(&common.join(PARTS)).try_for_each(|part| its_part(project, &part, &common))?;
    let worktrees = [LANES, BUILDS].into_iter().flat_map(|all| inside(&project.join(all)));
    for worktree in worktrees.filter(|worktree| is_folder(worktree)) {
        no_link(project, &worktree.join(".git"), "file")?;
        // One led out of the project is what was here before the project was moved, and nothing of a program's.
        if let Leads::Elsewhere(to) = leads(&worktree, Some(&common))
            && is_within(&to, project)
        {
            return Err(led_elsewhere(&from_the_top(project, &worktree), &to));
        }
    }
    Ok(())
}

/// All that is in `folder`, and in the folders in it, as what is to be a
/// file. Not for one that may hold very much.
fn all_in(folder: &Path, asked: &mut Vec<(PathBuf, &str)>) {
    for at in inside(folder) {
        all_in(&at, asked);
        asked.push((at, "file"));
    }
}

/// The settings of each submodule kept in `folder`, whose name may be a path,
/// and of those kept in that one; with whatever is on the way to them. What
/// else a submodule's repository holds is not looked at.
fn of_modules(folder: &Path, asked: &mut Vec<(PathBuf, &str)>) {
    for at in inside(folder) {
        if is_folder(&at) && kernel::git::is_one(&at) {
            asked.push((at.join("config"), "file"));
            of_modules(&at.join("modules"), asked);
        } else {
            of_modules(&at, asked);
        }
        asked.push((at, "folder"));
    }
}

/// Whether git may go by `part`, a worktree's part of the repository whose
/// own folder is `common`: it is a folder there, with no link in the place
/// of what git goes by, and leads git to that repository. One that is gone,
/// or was never finished, is git's to speak of.
fn its_part(project: &Path, part: &Path, common: &Path) -> Result<(), String> {
    let list = common.join(PARTS);
    no_link(project, &list, "folder")?;
    no_link(project, part, "folder")?;
    [COMMON, "gitdir", "config.worktree"]
        .iter()
        .try_for_each(|says| no_link(project, &part.join(says), "file"))?;
    let leads = match std::fs::read(part.join(COMMON)) {
        Ok(said) if said.is_empty() => return Ok(()),
        Ok(said) => whole::whole(&part.join(path_in(&said))).is_ok_and(|to| whole::same(&to, common)),
        // With none it is a repository by itself, where it has what one has.
        Err(_) => !is_there(&part.join("objects")),
    };
    if leads {
        return Ok(());
    }
    Err(format!(
        "`{}` leads git to the settings of another repository. Have it say `../..`, as git writes it",
        from_the_top(project, &part.join(COMMON))
    ))
}

fn no_link(project: &Path, at: &Path, wanted: &str) -> Result<(), String> {
    if at.is_symlink() { Err(in_the_way(&from_the_top(project, at), at, wanted)) } else { Ok(()) }
}

/// What is said of the worktree `place`, whose `.git` file leads git `to` what is not this repository's.
pub(crate) fn led_elsewhere(place: &str, to: &Path) -> String {
    format!(
        "`{place}/.git` leads git to `{}`, which is no worktree's part of this project's repository. Where the \
         project was moved by hand, have git write that file again (`git worktree repair {place}` in the project). \
         Otherwise keep what you want of `{place}` somewhere else and take it away, {ANEW}",
        to.display()
    )
}

/// `at` as it is said to a person: from the top of `project`, where it is in it.
fn from_the_top(project: &Path, at: &Path) -> String {
    let real = whole::whole(project).unwrap_or_default();
    let said = at.strip_prefix(project).or_else(|_| at.strip_prefix(real)).unwrap_or(at);
    said.display().to_string()
}

/// What is in `folder`, where it is a folder and no link to one.
fn inside(folder: &Path) -> impl Iterator<Item = PathBuf> + use<> {
    let there = is_folder(folder).then(|| std::fs::read_dir(folder).ok()).flatten();
    there.into_iter().flatten().flatten().map(|entry| entry.path())
}

/// Whether `at` is a link that leads into `project`, at once or in the end,
/// or to nothing, which somebody may yet put there.
fn leads_within(at: &Path, project: &Path) -> bool {
    let (Some(folder), Ok(to)) = (at.parent(), std::fs::read_link(at)) else { return false };
    let is_in = |path: &Path| {
        let all = whole::whole(project).unwrap_or_else(|_| project.to_path_buf());
        whole::whole(path).map_or(true, |path| whole::within(&path, &all))
    };
    folder.join(to).parent().is_none_or(is_in) || is_in(at)
}

/// Whether `path` is in `project`, or would be: by the nearest folder above
/// it that is there.
fn is_within(path: &Path, project: &Path) -> bool {
    let there = path.ancestors().find_map(|at| whole::whole(at).ok());
    there.is_some_and(|there| whole::whole(project).is_ok_and(|project| whole::within(&there, &project)))
}

/// The folder a repository keeps its worktrees' parts in, there whether it
/// has a worktree or not, and there for good. What a wall says of a folder
/// goes when the folder does, and git takes this one away with the last
/// worktree and makes it again with the next: that one would be the
/// program's to change. What is in the way, where it cannot be so.
fn parts_of(repository: &Path) -> Result<PathBuf, String> {
    let parts = repository.join(PARTS);
    let kept = parts.join(KEPT);
    let locked = kept.join("locked");
    let there = || is_folder(&parts) && is_folder(&kept) && is_file(&locked);
    // A git that is taking the folder away just now, or what is unfinished
    // in it, may do so between the two: then they are made again.
    let make = || a_folder(&parts).and_then(|()| stays(&kept, "locked", STAYS));
    if (0..8).any(|_| there() || (make().is_ok() && there())) {
        return Ok(parts);
    }
    let name = ".git/worktrees";
    Err(match (is_folder(&parts), is_folder(&kept)) {
        (false, _) => in_the_way(name, &parts, "folder"),
        (_, false) => in_the_way(&format!("{name}/{KEPT}"), &kept, "folder"),
        // What the factory wrote there it writes again.
        _ => format!(
            "{}, or take it away and the factory makes it",
            in_the_way(&format!("{name}/{KEPT}/locked"), &locked, "file")
        ),
    })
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
/// a card has one or not, with the list that has git pass over it: a wall
/// can hold only what is there as it is planned. What is in the way, where
/// it is no folder of the project's own.
pub fn lanes_of(project: &Path) -> Result<PathBuf, String> {
    apart(project, LANES)
}

/// The same of the folder that what is built is checked out in
/// (`place.checkout`), one worktree for each environment.
pub fn builds_of(project: &Path) -> Result<PathBuf, String> {
    apart(project, BUILDS)
}

/// `name` in `project`, there with the list that has git pass over it.
fn apart(project: &Path, name: &str) -> Result<PathBuf, String> {
    is_apart(project, name)?;
    let folder = project.join(name);
    // Without its list the folder is held all the same.
    let _ = stays(&folder, ".gitignore", "*\n");
    if is_folder(&folder) { Ok(folder) } else { Err(in_the_way(name, &folder, "folder")) }
}

/// Whether `name` in `project`, a folder that worktrees are made in, is not
/// there or is a folder of the project's own; what is in the way, where it
/// is a link or a file. It makes nothing, and looks at nothing behind a link.
pub fn is_apart(project: &Path, name: &str) -> Result<(), String> {
    let at = project.join(name);
    // One look: at a second, one that somebody made just now would be in the way.
    let is = match is_a(&at) {
        None | Some("a folder") => return Ok(()),
        Some(is) => is,
    };
    Err(format!(
        "`{name}` in the project is {is}, and has to be a folder of the project's own: worktrees are made in it, and \
         a program that works in the project could have a link lead them anywhere. Put a folder in its place; to have \
         it on another disk, mount a folder of that disk there (`mount --bind`)"
    ))
}

/// Whether git may be asked in the worktree at `place` of `project`, from
/// its top: where one is there it is a folder of its own, what says in it
/// whose worktree it is is a file that leads to a part of the repository the
/// project belongs to ([`common_of`]), and what git goes by in that part is
/// that repository's. What is in the way, where not. Where there is no such
/// file, or that part is gone, git says so itself and nothing is refused.
pub fn is_a_worktree(project: &Path, place: &str) -> Result<(), String> {
    let at = project.join(place);
    if let Some(is) = is_a(&at).filter(|_| !is_folder(&at)) {
        return Err(format!(
            "`{place}` is {is}, and has to be a folder of its own. Take away what is there, {ANEW}"
        ));
    }
    let says = at.join(".git");
    if !is_there(&says) || is_file(&says) {
        // Of its part too, by which git goes as soon as it is asked there.
        let common = common_of(project);
        return match (leads(&at, common.as_deref()), &common) {
            (Leads::Part(part), Some(common)) => its_part(project, &part, common),
            (Leads::Elsewhere(to), _) => Err(led_elsewhere(place, &to)),
            _ => Ok(()),
        };
    }
    let is = if says.is_symlink() { "a link" } else { "no file" };
    Err(format!(
        "`{place}/.git` is {is}, and has to be the file in which git says whose worktree that is. Take it away, and \
         have git write it again (`git worktree repair` in the project)"
    ))
}

/// The same of any folder, for whoever knows only that git is to be asked
/// there: one that is no card's or build's own place is not asked about.
pub fn may_be_asked(dir: &Path) -> Result<(), String> {
    let above = dir.parent().and_then(|all| Some((all.parent()?, all.file_name()?.to_str()?)));
    match (above, dir.file_name().and_then(|name| name.to_str())) {
        (Some((project, all)), Some(name)) if [LANES, BUILDS].contains(&all) => {
            is_apart(project, all).and_then(|()| is_a_worktree(project, &format!("{all}/{name}")))
        }
        _ => Ok(()),
    }
}

/// The folders in `project` that worktrees are made in, where a wall can hold
/// them and what says which repository the project is; what is in the way,
/// where one is a link.
fn apart_in(project: &Path) -> Result<[PathBuf; 2], Unheld> {
    let repository = project.join(".git");
    let found = if repository.is_symlink() {
        Err(in_the_way(".git", &repository, "folder"))
    } else {
        lanes_of(project).and_then(|lanes| Ok([lanes, builds_of(project)?]))
    };
    found.map_err(|why| Unheld { only: Only::Project, why })
}

/// Shows `project`, a repository, to an agent's program that works in all of
/// it and may change it: but for the folders cards are worked in, the first
/// of them too, which may be made as it works, and those that what is built
/// is checked out in. Where they cannot be held the project is only read,
/// nothing behind a link is looked at, and it says why.
pub fn show_whole(shown: &mut Shown, project: &Path) -> Option<Unheld> {
    match apart_in(project) {
        Ok(folders) => {
            shown.change(project);
            folders.iter().for_each(|folder| shown.read(folder));
            None
        }
        Err(unheld) => {
            shown.read(project);
            Some(unheld)
        }
    }
}

/// Shows the folders of `project` that worktrees are made in to a program
/// that only reads them, or to one of a project with no repository: each
/// that is a folder of the project's own, and nothing of where a link leads.
pub fn show_apart(shown: &mut Shown, project: &Path) {
    let folders = [LANES, BUILDS].map(|name| project.join(name));
    folders.iter().filter(|folder| is_folder(folder)).for_each(|folder| shown.read(folder));
}

/// Why `folder`, which a program was given to work in, is only read by it:
/// it is behind a link in the place of a folder of `project` that worktrees
/// are made in.
pub fn behind_a_link(project: &Path, folder: &Path) -> Option<Unheld> {
    [LANES, BUILDS].into_iter().find_map(|name| {
        let why = is_apart(project, name).err()?;
        let led = whole::whole(&project.join(name)).ok()?;
        whole::within(folder, &led).then_some(Unheld { only: Only::Place, why })
    })
}

/// Shows the lanes of `project`, a repository, to a command, which may change
/// all of the project: each that is there is its to change, but for the file
/// that says where its repository is. One made later is in the folder that is
/// only read, that file with it. The checkouts of what is built are shown the
/// same way; one that works in such a checkout is given that one and reads
/// the others, any of which may be made anew just as it starts.
pub(crate) fn show_worktrees(shown: &mut Shown, project: &Path) -> Result<(), Unheld> {
    let [lanes, builds] = apart_in(project)?;
    show_those_in(shown, &lanes, |_| true);
    let own = build_in(shown, &builds);
    let its = |build: &Path| own.as_deref().is_none_or(|own| whole::whole(build).is_ok_and(|at| at == own));
    show_those_in(shown, &builds, its);
    Ok(())
}

/// The checkout in `builds` that the program works in, or in a folder of.
fn build_in(shown: &Shown, builds: &Path) -> Option<PathBuf> {
    let builds = is_folder(builds).then(|| whole::whole(builds).ok())??;
    shown.work().ancestors().find(|dir| dir.parent() == Some(&*builds)).map(Path::to_path_buf)
}

/// Shows the worktrees in the folder `all`, which is only read; each that is
/// there and is `its` is given back on top of it, but for the file that says
/// where its repository is. One with no such file yet is being made: the
/// file, once there, would be the program's to change. So would one that is a
/// link.
fn show_those_in(shown: &mut Shown, all: &Path, its: impl Fn(&Path) -> bool) {
    shown.read(all);
    for worktree in std::fs::read_dir(all).into_iter().flatten().flatten().map(|entry| entry.path()) {
        let says = worktree.join(".git");
        if is_folder(&worktree) && is_file(&says) && its(&worktree) {
            shown.change(&worktree);
            shown.read(&says);
        }
    }
}

/// Whether `project` has no repository of its own: nothing is in its place,
/// or a folder with none in it, as is left where a wall showed that there is
/// none. A link there is somebody's, and is asked about by [`show`].
pub fn has_none(project: &Path) -> bool {
    let at = project.join(".git");
    std::fs::symlink_metadata(&at).map_or(true, |there| there.is_dir() && !kernel::git::is_one(&at))
}

/// Shows `project` to a program that may change it, which has no repository,
/// so that it can make none there: one of its own design would be one the
/// daemon then asks git about. What is hidden is there first, empty: where
/// it cannot be made, all of the project is only there to read, and why is
/// answered.
pub(crate) fn show_none(shown: &mut Shown, project: &Path) -> Option<Unheld> {
    let at = project.join(".git");
    match a_folder(&at) {
        Ok(()) => {
            shown.hide(&at);
            None
        }
        Err(err) => {
            shown.read(project);
            Some(Unheld { only: Only::Project, why: format!("`.git` could not be made there: {err}") })
        }
    }
}

/// Shows `project`'s repository to a program that may do `git` with it,
/// working in the project or in `lane`, a card's worktree of it. Where
/// there is no repository nothing is shown, and whoever asks sees to it that
/// none is made ([`has_none`]). Answers what of it is only read against that
/// word, and why.
pub fn show(shown: &mut Shown, git: Git, project: &Path, lane: Option<&Path>) -> Option<Unheld> {
    let repository = project.join(".git");
    // Nothing is looked at, or made, behind a link in the place of all of it.
    if repository.is_symlink() {
        shown.read(project);
        lane.iter().for_each(|lane| shown.read(lane));
        if git == Git::Off && repository.exists() {
            shown.hide(&repository);
        }
        return Some(Unheld { only: Only::Project, why: in_the_way(".git", &repository, "folder") });
    }
    let mut unheld = None;
    // What says where a worktree's repository is cannot be put another way.
    if let Some(lane) = lane {
        let says = lane.join(".git");
        if is_there(&says) && !is_file(&says) {
            shown.read(lane);
            let why = in_the_way(".git", &says, "file");
            unheld = Some(Unheld { only: Only::Place, why: format!("there, {why}") });
        } else {
            shown.read(&says);
        }
    }
    // One that is itself a part of another's is left to be read.
    if !repository.is_dir() {
        shown.read(&repository);
        return unheld;
    }
    // A folder of that name with no repository in it, as is left where a
    // wall showed that there is none, says the same to the next: one of the
    // program's own making is not to be made there.
    if !kernel::git::is_one(&repository) {
        shown.hide(&repository);
        return unheld;
    }
    // Whatever the word: what a link leads to is the program's to write where the project is.
    if let Err(why) = none_leads_within(project) {
        shown.read(project);
        lane.iter().for_each(|lane| shown.read(lane));
        unheld = Some(Unheld { only: Only::Project, why });
    }
    let own = lane.and_then(|lane| own_part(lane, &repository));
    if unheld.is_none() && git >= Git::Commit {
        // One the factory made has to be this repository's, or git is asked nothing there.
        let led = lane.map_or(Ok(()), may_be_asked);
        let held = led.and_then(|()| own.as_deref().map_or(Ok(()), part_holds));
        unheld = held.err().map(|why| Unheld { only: Only::Repository, why });
    }
    let git = if unheld.is_some() { git.min(Git::Read) } else { git };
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
        (Git::Commit | Git::Write, _, _) => match holds(&repository) {
            Ok(parts) => {
                shown.change(&repository);
                as_it_is(shown, &repository);
                if git == Git::Write {
                    show_parts(shown, project, &parts);
                    return unheld;
                }
                for kept in ["worktrees", "refs/tags", "refs/remotes", "packed-refs", "info"] {
                    shown.read(&repository.join(kept));
                }
            }
            // Where what git goes by cannot be held, all of it is only read.
            Err(why) => {
                shown.read(&repository);
                unheld = Some(why);
            }
        },
    }
    unheld
}

/// Shows `parts`, the folder of the worktrees' parts of `project`'s
/// repository, to a program that may write all of that.
fn show_parts(shown: &mut Shown, project: &Path, parts: &Path) {
    // A sibling build can be removed and replaced between planning
    // the wall and starting bwrap. Even a complete pair of files
    // seen here need not exist then. Give a build its own entry
    // alone, including when it runs from a subfolder.
    let build = build_in(shown, &project.join(BUILDS));
    let own = build.and_then(|build| own_part(&build, &project.join(".git")));
    if let Some(own) = own.filter(|own| part_holds(own).is_ok()) {
        shown.private(parts);
        shown.change(&own);
        return part_as_it_is(shown, &own);
    }
    // The folder itself is only read, so that the part of a
    // worktree made while the program runs is too, and each part
    // that is there now is given back on top of it.
    shown.read(parts);
    let there = std::fs::read_dir(parts).into_iter().flatten().flatten().map(|part| part.path());
    for part in there.filter(|part| is_folder(part) && !part.ends_with(KEPT)) {
        // One that is half made, or half taken away, is only read,
        // whole. Nothing else here would refuse the start once it
        // is gone, and its settings alone, shut, would have the
        // wall's holder make its folder again, with an empty file
        // in it and nothing that says whose it is. So is one with a
        // link in the place of what git goes by.
        if part_holds(&part).is_ok() {
            shown.change(&part);
            part_as_it_is(shown, &part);
        } else {
            shown.read(&part);
        }
    }
}
