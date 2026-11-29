//! A folder put somewhere else on the disk, as plain paths: renamed where
//! both places are on one disk, and otherwise copied whole and the old one
//! removed; a move cut off part of the way finished from what is there;
//! and a repository's worktrees told where they now are.
//!
//! What a move is, and what it writes, is [`crate::moving`]; this is only
//! the files, with nothing kept.
//!
//! A copy is made beside where it is going, under a name of its own
//! ([`staging`]), and put in place by one rename once it is whole: a
//! folder at the new place is a whole copy, and one at the staging name
//! may be part of one. So a move cut off in the middle is finished by
//! looking (`finish`): the old folder there and nothing at the new place
//! is a move not yet made (a part copy is thrown away, and it is made
//! again); a whole copy at the new place with the old folder still there
//! is a copy whose old folder was not yet removed; and the old folder gone
//! is a move made.

use std::path::{Path, PathBuf};

use kernel::{Error, Result, git};

use crate::moving::Stop;

/// What came of moving a folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Came {
    /// It is at the new place. `copied` where it went to another disk and
    /// was copied there; `left` where the old one could not then be
    /// removed, and why.
    Moved { copied: bool, left: Option<String> },
    /// Stopped where a test said, as a daemon cut off there would be.
    Stopped,
}

/// Where a copy is made before it is put in place: beside the new place,
/// under a name nobody gives a folder.
pub fn staging(to: &Path) -> PathBuf {
    let name = to.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    to.with_file_name(format!(".{name}.{}-moving", brand::ID))
}

fn said(err: std::io::Error, what: &str, path: &Path) -> Error {
    Error::invalid(format!("{what} {}: {err}", path.display()))
}

/// Whether `path` is a folder with something in it.
pub fn holds_anything(path: &Path) -> bool {
    std::fs::read_dir(path).is_ok_and(|mut entries| entries.next().is_some())
}

/// Moves the folder `from` to `to`, which is not there or is an empty
/// folder, making the folders above `to`: renamed where it can be, and
/// copied and the old one removed where the two are on different disks,
/// or wherever `copy` says.
pub fn shift(from: &Path, to: &Path, copy: bool, stop: Option<Stop>) -> Result<Came> {
    // An empty folder there is taken away first: a folder is not renamed
    // over another on every system.
    if to.exists() {
        std::fs::remove_dir(to).map_err(|err| said(err, "could not make room at", to))?;
    }
    if let Some(above) = to.parent() {
        std::fs::create_dir_all(above).map_err(|err| said(err, "could not make", above))?;
    }
    if !copy {
        match std::fs::rename(from, to) {
            Ok(()) => return Ok(Came::Moved { copied: false, left: None }),
            Err(err) if err.kind() == std::io::ErrorKind::CrossesDevices => {}
            Err(err) => {
                return Err(Error::invalid(format!(
                    "{} could not be moved to {}: {err}",
                    from.display(),
                    to.display()
                )));
            }
        }
    }
    let staging = staging(to);
    if staging.exists() {
        std::fs::remove_dir_all(&staging).map_err(|err| said(err, "could not clear away", &staging))?;
    }
    if let Err(err) = copy_tree(from, &staging) {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(Error::invalid(format!(
            "{} could not be copied to {}: {err}",
            from.display(),
            to.display()
        )));
    }
    if stop == Some(Stop::Copied) {
        return Ok(Came::Stopped);
    }
    std::fs::rename(&staging, to).map_err(|err| said(err, "the copy could not be put in place at", to))?;
    if stop == Some(Stop::Placed) {
        return Ok(Came::Stopped);
    }
    Ok(Came::Moved { copied: true, left: removed(from) })
}

/// Removes the old folder of a copy that is in place: why not, where it
/// could not be.
fn removed(from: &Path) -> Option<String> {
    std::fs::remove_dir_all(from).err().map(|err| format!("{} could not be removed: {err}", from.display()))
}

/// Finishes a move of `from` to `to` that was cut off, from what is there.
pub fn finish(from: &Path, to: &Path, copy: bool) -> Result<Came> {
    if !from.exists() {
        return match to.exists() {
            true => Ok(Came::Moved { copied: false, left: None }),
            false => Err(Error::invalid(format!(
                "neither {} nor {} is there: the folder was taken away while it was being moved",
                from.display(),
                to.display()
            ))),
        };
    }
    let staging = staging(to);
    if holds_anything(to) {
        // A whole copy was put in place: what is left is the old folder.
        let _ = std::fs::remove_dir_all(&staging);
        return Ok(Came::Moved { copied: true, left: removed(from) });
    }
    shift(from, to, copy, None)
}

/// Copies a folder and everything in it to `to`, which is made: files
/// with what they hold, when they last changed and who may do what with
/// them; links as links. What is neither (a pipe, a socket) is left out.
pub fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    let meta = std::fs::symlink_metadata(from)?;
    std::fs::create_dir(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let (source, target, kind) = (entry.path(), to.join(entry.file_name()), entry.file_type()?);
        if kind.is_symlink() {
            linked(&source, &target)?;
        } else if kind.is_dir() {
            copy_tree(&source, &target)?;
        } else if kind.is_file() {
            copy_file(&source, &target)?;
        }
    }
    std::fs::set_permissions(to, meta.permissions())
}

/// One file, written and then given the time it last changed and its
/// permissions, in that order: a file that may only be read (git's own
/// are) could not be given its time once it was so.
fn copy_file(source: &Path, target: &Path) -> std::io::Result<()> {
    let meta = std::fs::metadata(source)?;
    let mut read = std::fs::File::open(source)?;
    let mut written = std::fs::File::create_new(target)?;
    std::io::copy(&mut read, &mut written)?;
    written.set_modified(meta.modified()?)?;
    drop(written);
    std::fs::set_permissions(target, meta.permissions())
}

#[cfg(unix)]
fn linked(source: &Path, target: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(std::fs::read_link(source)?, target)
}

#[cfg(windows)]
fn linked(source: &Path, target: &Path) -> std::io::Result<()> {
    let to = std::fs::read_link(source)?;
    match std::fs::metadata(source).is_ok_and(|meta| meta.is_dir()) {
        true => std::os::windows::fs::symlink_dir(to, target),
        false => std::os::windows::fs::symlink_file(to, target),
    }
}

/// What a repository's worktrees came to once its folder was moved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Repaired {
    /// Where each of its worktrees is, as git now says, the folder itself
    /// first; nothing where it is no repository.
    pub worktrees: Vec<String>,
    /// What git said where it could not put them right.
    pub said: Option<String>,
}

/// Tells the repository now at `to`, which was at `from` (`real`: the
/// same, as the system had it with its links followed), where it and its
/// worktrees are: each that was inside the folder is where it went with
/// it, and each elsewhere is told where the folder now is. A folder that
/// is a worktree of another repository tells that one where it is.
/// Nothing is done where there is no repository, or no git.
pub fn repair(from: &Path, real: &Path, to: &Path) -> Repaired {
    let dot = to.join(".git");
    if !dot.exists() {
        return Repaired::default();
    }
    let mut asked = vec!["worktree".to_string(), "repair".to_string()];
    if dot.is_dir() {
        let listed = listed(to);
        // The first is the folder itself, which git knows by where it is asked.
        let others: Vec<PathBuf> = listed.iter().skip(1).map(PathBuf::from).collect();
        if others.is_empty() {
            return Repaired { worktrees: listed, said: None };
        }
        for other in others {
            let inside = kernel::whole::under(&other, real).or_else(|| kernel::whole::under(&other, from));
            if let Some(rest) = inside {
                asked.push(to.join(rest).to_string_lossy().into_owned());
            }
        }
    }
    let ran = git::git(to).args(&asked).output();
    let said = match ran {
        Ok(ran) if ran.status.success() => None,
        Ok(ran) => Some(String::from_utf8_lossy(&ran.stderr).trim().to_string()),
        Err(err) => Some(format!("git could not be asked: {err}")),
    };
    Repaired { worktrees: listed(to), said }
}

/// Where git says each worktree of the repository in `dir` is, the
/// folder itself first, said as the system says a path: git for Windows
/// writes `C:/…`, which is under no folder written `C:\…`.
pub fn listed(dir: &Path) -> Vec<String> {
    let Ok(ran) = git::git(dir).args(["worktree", "list", "--porcelain"]).output() else { return Vec::new() };
    let out = String::from_utf8_lossy(&ran.stdout);
    let said = |path: &str| if cfg!(windows) { path.replace('/', "\\") } else { path.to_string() };
    out.lines().filter_map(|line| line.strip_prefix("worktree ")).map(said).collect()
}
