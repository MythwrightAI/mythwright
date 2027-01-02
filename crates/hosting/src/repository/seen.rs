//! What stands at a path, looked at once.
//!
//! A program at work in a folder can put a link in the place of a file there
//! between any two looks at it. So whoever decides something by what is at a path
//! asks here one time, and goes by that answer alone: what is let be, what is
//! refused and the sentence that says so. No link is followed in the place itself.
//!
//! What a file says is taken from the file that was found to be one, opened by no
//! link ([`said_in`]), and never from its path a second time.
//!
//! What was found so is then shown by its own name (`Shown::read_within` and
//! those beside it), since a link can be put there after the look as well.

use std::io;
use std::path::{Path, PathBuf};

use crate::opened::{Folder, Is, moment};

/// What is at a path, a link never followed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Seen {
    /// Nothing, or nothing that can be looked at.
    Nothing,
    Link,
    Folder,
    File,
    /// Whatever else a system keeps under a name.
    Other,
}

impl Seen {
    pub(crate) fn at(path: &Path) -> Seen {
        let there = std::fs::symlink_metadata(path);
        moment::looked(|| path.to_path_buf());
        let Ok(there) = there else { return Seen::Nothing };
        let is =
            [(there.is_symlink(), Seen::Link), (there.is_dir(), Seen::Folder), (there.is_file(), Seen::File)];
        is.into_iter().find(|(is, _)| *is).map_or(Seen::Other, |(_, seen)| seen)
    }

    /// That in a word, as it is said to a person.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Seen::Nothing => "nothing",
            Seen::Link => "a link",
            Seen::Folder => "a folder",
            Seen::File => "a file",
            Seen::Other => "something else",
        }
    }
}

/// Whether `path` is a folder, and not a link to one: whoever may change
/// what is around a link says where it leads.
pub fn is_folder(path: &Path) -> bool {
    Seen::at(path) == Seen::Folder
}

/// The same of a file.
pub fn is_file(path: &Path) -> bool {
    Seen::at(path) == Seen::File
}

/// As much as is read of a file in which git says one path: longer than any path
/// a system takes.
pub(crate) const A_PATH: usize = 1 << 16;

/// How many times a file is come to that was something else as it was opened, and
/// a file again as it was looked at.
const TRIES: usize = 8;

/// What the file `name` in `folder` says, no more than its first `most` bytes;
/// or what is there in its place. Neither the file nor the folder is come to by
/// a link in its place; those on the way to the folder are followed. An error
/// where it could not be read, or was another thing each time.
pub(crate) fn said_in(folder: &Path, name: &str, most: usize) -> io::Result<Result<Vec<u8>, Seen>> {
    let (top, within) = match (folder.parent(), folder.file_name()) {
        (Some(around), Some(own)) => (around, Path::new(own).join(name)),
        _ => (folder, PathBuf::from(name)),
    };
    let top = Folder::at(top)?;
    for _ in 0..TRIES {
        match top.look(&within) {
            Some((_, _, Is::Link)) => return Ok(Err(Seen::Link)),
            Some((_, _, Is::Folder)) => return Ok(Err(Seen::Folder)),
            Some((around, name, Is::Left | Is::Other)) => {
                if let Some(said) = around.read(&name, most)? {
                    return Ok(Ok(said));
                }
            }
            Some((_, _, Is::Nothing)) | None => {}
        }
        // Nothing, or what is no file and cannot be read as one.
        match Seen::at(&folder.join(name)) {
            // It is there by now.
            Seen::File => {}
            is => return Ok(Err(is)),
        }
    }
    Err(io::Error::other("something else was put in its place each time it was opened"))
}

/// What the log of where a worktree has been at says, kept in `own`, its own folder
/// of the repository's; nothing where there is none, or another thing in its place.
pub fn log_of(own: &Path) -> Option<String> {
    let said = said_in(&own.join("logs"), "HEAD", usize::MAX).ok()?.ok()?;
    Some(String::from_utf8_lossy(&said).into_owned())
}

/// The first link on the way to `within` from the top of `folder`, its own place
/// included, said from there; nothing where there is none as far as it goes.
pub(crate) fn a_link_to(folder: &Path, within: &Path) -> Option<PathBuf> {
    let mut here = Folder::at(folder).ok()?;
    let mut way = PathBuf::new();
    for name in within {
        way.push(name);
        match here.is(name).ok()? {
            Is::Link => return Some(way),
            _ => here = here.within(name).ok()??,
        }
    }
    None
}
