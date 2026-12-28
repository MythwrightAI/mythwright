//! A start that its wall refused, because something it was to show was
//! taken away between the planning of the wall and the start.
//!
//! What a wall shows is read as it is planned, and what holds it looks for
//! each thing again as it starts: a card's worktree that is taken away in
//! between is still in the plan, and nothing is started. Such a start may
//! be made again with the wall planned anew, but only where it is certain
//! that the program never began: a program that did something and is
//! started again does it twice. What was printed is no proof of that,
//! since a program can print the very words the holder does.
//!
//! So the plan has the holder leave a mark ([`Shown::marks`]): a folder it
//! makes, on this device and out of the program's reach, as the very last
//! thing before it starts the program. With no mark the wall was never
//! whole and nothing ran behind it. (The holder can say as much itself, in
//! `--json-status-fd`; that takes handing it one more open file than the
//! three every program has, which the wrapper has no way to do.)

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::{Access, Shown};

/// How many times a start that was refused so is made again, at once.
/// Several worktrees may go one after another, as a train lands; and
/// nothing was run, so that a try costs nothing.
pub const AGAIN: usize = 3;

/// Where the folder the mark is made in is, behind the wall: at the top,
/// where nothing else is shown, and only to read.
const AT: &str = "/.wall";
/// The mark: the folder made there once everything else is shown.
const WHOLE: &str = "whole";
/// How the holder's own words begin.
const HOLDER_SAYS: &str = "bwrap: ";

/// One start's mark: where it is left, and what of the wall's plan was
/// there. It is taken away, with its folder, when this is let go of.
#[derive(Debug)]
pub struct Marked {
    folder: PathBuf,
    there: Vec<PathBuf>,
}

impl Drop for Marked {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// What the holder is told last, to leave its mark in `folder`. Shown only
/// to read once the mark is made, so that no program takes its own away.
pub(super) fn told(folder: &Path) -> Vec<OsString> {
    let (folder, whole) = (folder.into(), Path::new(AT).join(WHOLE).into());
    vec!["--bind".into(), folder, AT.into(), "--dir".into(), whole, "--remount-ro".into(), AT.into()]
}

impl Shown {
    /// Has the wall leave a mark in `folder` once it is whole, and gives
    /// what to ask after the start. The folder is this one start's: it is
    /// made anew. Called once everything is planned.
    pub fn marks(&mut self, folder: &Path) -> std::io::Result<Marked> {
        // A mark left from before that cannot be taken away stands, and
        // then the program is taken to have begun.
        let _ = std::fs::remove_dir_all(folder);
        std::fs::create_dir_all(folder)?;
        // What is hidden or shut may be of something that is not there,
        // which nobody then took away.
        let there = self.given.iter().filter_map(|given| match &given.from {
            None if given.access == Access::Hidden => given.at.exists().then(|| given.at.clone()),
            None => Some(given.at.clone()),
            Some(from) => (from != Path::new("/dev/null")).then(|| from.clone()),
        });
        let there = there.collect();
        self.mark = Some(folder.to_path_buf());
        Ok(Marked { folder: folder.to_path_buf(), there })
    }
}

impl Marked {
    /// What was taken away, where a start that ended with `code`, having
    /// printed `errors` on standard error, was refused for that alone and
    /// its program never began. It takes all of: no mark, the holder's one
    /// line and nothing else, and a path in it that the plan showed and
    /// that is not there now. `None` where any of it is in doubt; that
    /// nothing was printed otherwise is for whoever read it to see to.
    pub fn refused(&self, code: Option<i32>, errors: &str) -> Option<PathBuf> {
        let gone = |path: &Path| matches!(path.try_exists(), Ok(false));
        if code != Some(1) || !self.folder.is_dir() || !gone(&self.folder.join(WHOLE)) {
            return None;
        }
        let mut lines = errors.lines().map(str::trim).filter(|line| !line.is_empty());
        let (line, None) = (lines.next()?, lines.next()) else { return None };
        let said = line.strip_prefix(HOLDER_SAYS)?;
        let named = |path: &Path| path.to_str().is_some_and(|path| said.contains(&format!(" {path}: ")));
        let path = self.there.iter().find(|path| named(path) && gone(path))?;
        // The folder it was in, where that went with it: a worktree's.
        Some(path.parent().filter(|folder| gone(folder)).unwrap_or(path).to_path_buf())
    }
}

/// Why `what` was not started, for whoever reads it: `lost` went.
pub fn why(what: &str, lost: &Path) -> String {
    format!(
        "{what} was not started: `{}`, which was to be shown to it behind its wall, was taken away just then",
        lost.display()
    )
}

/// The same after the last try there is.
pub fn why_left(what: &str, lost: &Path) -> String {
    format!(
        "{}. It was tried {} times, and something was taken away each time. Nothing of this was done: ask again to \
         have it done",
        why(what, lost),
        AGAIN + 1
    )
}
