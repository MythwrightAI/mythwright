//! A start whose wall was never whole: something it was to show was taken away
//! between the planning of the wall and the start, or was being changed by
//! another program as the wall was made.
//!
//! What a wall shows is read as it is planned, and is opened as it starts
//! ([`super::opens`]): a card's worktree that is taken away in between is still
//! in the plan, and nothing is started. So is nothing where a program at work
//! puts a link in the place of something that is to be laid on. Such a start may
//! be made again with the wall planned anew, but only where it is certain that
//! the program never began: a program that did something and is started again
//! does it twice. What was printed is no proof of that, since a program can
//! print the very words the holder does.
//!
//! So the plan has the holder leave a mark ([`Shown::marks`]): a folder it
//! makes, on this device and out of the program's reach, as the very last
//! thing before it starts the program. With no mark the wall was never
//! whole and nothing ran behind it. What went is then said by what the plan
//! showed and is not there now, and not by the holder's words, which another
//! version of it may say otherwise.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::{Access, Shown, real};

/// How many times a start that was refused so is made again, at once.
/// Several worktrees may go one after another, as a train lands; and
/// nothing was run, so that a try costs nothing.
pub const AGAIN: usize = 3;

/// Where the folder the mark is made in is, behind the wall: at the top,
/// where nothing else is shown, and only to read.
pub(super) const AT: &str = "/.wall";
/// The mark: the folder made there once everything else is shown.
const WHOLE: &str = "whole";

/// One start's mark: where it is left, and what of the wall's plan was
/// there. It is taken away, with its folder, when this is let go of.
#[derive(Debug)]
pub struct Marked {
    folder: PathBuf,
    there: Vec<PathBuf>,
}

/// Why a start never began.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// This was to be shown, and was taken away just then.
    Gone(PathBuf),
    /// Its wall could not be made, which was said in these words: all that the
    /// plan showed is there. Another program at work was changing something in a
    /// folder it shows, as far as can be told.
    Raced(String),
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
        self.mark = Some(real(folder));
        Ok(Marked { folder: folder.to_path_buf(), there })
    }
}

impl Marked {
    /// Why a start that ended with `code`, having printed `errors` on standard
    /// error, never began: `None` where it did, or where that is in doubt. It
    /// takes the code that what holds a wall ends with, and no mark in a folder
    /// that is there. That nothing was printed otherwise is for whoever read it
    /// to see to.
    pub fn refused(&self, code: Option<i32>, errors: &str) -> Option<Refused> {
        // A link that leads nowhere is there: it was put in the place of what went.
        let gone = |path: &Path| {
            path.symlink_metadata().is_err_and(|err| err.kind() == std::io::ErrorKind::NotFound)
        };
        if code != Some(1) || !self.folder.is_dir() || !gone(&self.folder.join(WHOLE)) {
            return None;
        }
        if let Some(path) = self.there.iter().find(|path| gone(path)) {
            // The folder it was in, where that went with it: a worktree's.
            let lost = path.parent().filter(|folder| gone(folder)).unwrap_or(path);
            return Some(Refused::Gone(lost.to_path_buf()));
        }
        let said =
            errors.lines().map(str::trim).rfind(|line| !line.is_empty()).unwrap_or("it gave no reason");
        Some(Refused::Raced(super::apart::plain(said).into_owned()))
    }
}

/// Why `what` was not started, for whoever reads it.
pub fn why(what: &str, refused: &Refused) -> String {
    match refused {
        Refused::Gone(lost) => format!(
            "{what} was not started: `{}`, which was to be shown to it behind its wall, was taken away just then",
            lost.display()
        ),
        Refused::Raced(said) => format!(
            "{what} was not started: its wall could not be made ({said}). As far as can be told, another program at \
             work was changing something in a folder that is shown to it just then"
        ),
    }
}

/// The same after the last try there is.
pub fn why_left(what: &str, refused: &Refused) -> String {
    let (why, tries) = (why(what, refused), AGAIN + 1);
    match refused {
        Refused::Gone(_) => format!(
            "{why}. It was tried {tries} times, and something was taken away each time. Nothing of this was done: ask \
             again to have it done"
        ),
        Refused::Raced(_) => format!(
            "{why}. It was tried {tries} times, and nothing of this was done. Ask again to have it done, once what \
             else is at work there has ended"
        ),
    }
}
