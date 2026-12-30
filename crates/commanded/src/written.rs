//! Where a command writes a file at the word of whoever calls it.
//!
//! An agent held to its commands starts this program unasked, and its own
//! program holds the agent's hand and not this one's: what a command writes
//! where the agent says (`--out`, `--to`) could be the settings its program
//! goes by at the next turn. So every such file goes by way of here
//! ([`file`], [`folder`]), which is asked before anything is written:
//!
//! - on `read`, nothing is written. What a command answers can still be printed;
//! - on `edit`, only in the folder the turn works in, by its real path, with
//!   every link on the way followed first: never through a link in the file's
//!   own place, nor at or below a name that begins with a dot, where programs
//!   keep what they go by;
//! - a person, a step and an agent on `full` write as they always did.
//!
//! What it may write is then written within that folder held open, by no link
//! (`hosting::opened`): one put on the way since is not followed.
//!
//! The command line's suite reads the sources of this crate and of `cli` for
//! every place that writes a file, and holds each to be here or to be said free
//! and why (`writes.rs`).

use std::ffi::{OsStr, OsString};
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};

use agents::launches::Origin;
use hosting::opened::{Folder, Is, Part};

/// One file, that may be written where it was said.
pub struct Place(Where);

enum Where {
    Anywhere(PathBuf),
    Within(Within),
}

/// A file in the folder a held agent works in.
struct Within {
    work: PathBuf,
    /// The folders on the way to it from there, and its own name.
    folders: Vec<OsString>,
    name: OsString,
}

/// A file being written: it is there once it is done ([`Writing::done`]).
pub enum Writing {
    Anywhere(std::fs::File),
    Within(Part),
}

/// Where the file `path` may be written; or a sentence, where whoever calls may
/// not, with what else there is to do (`or`: "leave `--out` out to …").
pub fn file(path: &str, or: &str) -> Result<Place, String> {
    placed(Origin::here()?.as_ref(), or, Path::new(path), Path::new(path))
}

/// A folder for the files of an answer to be written into.
pub struct Into {
    origin: Option<Origin>,
    or: String,
    folder: PathBuf,
}

/// The folder `path`, where whoever calls may write in it.
pub fn folder(path: &str, or: &str) -> Result<Into, String> {
    let into = Into { origin: Origin::here()?, or: or.into(), folder: path.into() };
    // Asked of a file that is never written, so that nothing is fetched for a folder that is refused.
    placed(into.origin.as_ref(), or, &into.folder.join("file"), &into.folder)?;
    Ok(into)
}

impl Into {
    /// Where its file `under` may be written.
    pub fn file(&self, under: &Path) -> Result<Place, String> {
        let at = self.folder.join(under);
        placed(self.origin.as_ref(), &self.or, &at, &at)
    }
}

impl Place {
    /// Writes the file whole. The folders it is in are made where `makes`, and
    /// are otherwise to be there.
    pub fn write(self, bytes: &[u8], makes: bool) -> io::Result<()> {
        let mut writing = self.begins(makes)?;
        writing.write_all(bytes)?;
        writing.done()
    }

    /// Begins it, for what comes a piece at a time.
    pub fn begins(self, makes: bool) -> io::Result<Writing> {
        let within = match self.0 {
            Where::Anywhere(path) => {
                let folder = path.parent().filter(|folder| makes && !folder.as_os_str().is_empty());
                folder.map_or(Ok(()), std::fs::create_dir_all)?;
                return std::fs::File::create(path).map(Writing::Anywhere);
            }
            Where::Within(within) => within,
        };
        let mut here = Folder::at(&within.work)?;
        for name in &within.folders {
            if makes && here.is(name)? == Is::Nothing {
                here.make(name)?;
            }
            here = here.within(name)?.ok_or(io::ErrorKind::NotADirectory)?;
        }
        if here.is(&within.name)? == Is::Folder {
            return Err(io::ErrorKind::IsADirectory.into());
        }
        here.begins(&within.name, false).map(Writing::Within)
    }
}

impl Writing {
    pub fn done(self) -> io::Result<()> {
        match self {
            Writing::Anywhere(mut file) => file.flush(),
            Writing::Within(part) => part.done(),
        }
    }
}

impl Write for Writing {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        match self {
            Writing::Anywhere(file) => file.write(bytes),
            Writing::Within(part) => part.write(bytes),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Writing::Anywhere(file) => file.flush(),
            Writing::Within(part) => part.flush(),
        }
    }
}

/// Where `path` may be written, said as `said` where it may not.
fn placed(origin: Option<&Origin>, or: &str, path: &Path, said: &Path) -> Result<Place, String> {
    let Some(origin) = origin else { return Ok(Place(Where::Anywhere(path.to_path_buf()))) };
    let refused = |why: &str| {
        Err(format!(
            "`{}` was not written: {why}. Name one in the folder you work in, `{}`, or {or}.",
            said.display(),
            origin.works_in().display()
        ))
    };
    if origin.only_reads() {
        return Err(format!(
            "`{}` was not written: your slot is on `read`, which writes no file. Instead, {or}.",
            said.display()
        ));
    }
    let Some((folder, rest, name)) = led(path) else {
        return refused("where it would be cannot be made out");
    };
    let work = kernel::whole::whole(origin.works_in()).unwrap_or_else(|_| origin.works_in().to_path_buf());
    let at = folder.join(&rest);
    let Ok(within) = at.strip_prefix(&work) else {
        return refused("your slot is on `edit`, which writes only in the folder you work in");
    };
    if origin.home_within().is_some_and(|home| at.join(&name).starts_with(home)) {
        return refused("it is in your own home, and not in your work");
    }
    let folders: Vec<OsString> = within.iter().map(OsStr::to_os_string).collect();
    if let Some(dotted) = folders.iter().chain([&name]).find(|name| name.to_string_lossy().starts_with('.')) {
        return refused(&format!(
            "`{}` begins with a dot, and programs keep what they go by under such names",
            dotted.display()
        ));
    }
    let own = at.join(&name).symlink_metadata();
    if own.is_ok_and(|is| is.is_symlink()) {
        return refused("there is a link in its place, which leads elsewhere");
    }
    Ok(Place(Where::Within(Within { work, folders, name })))
}

/// The folder nearest `path` that is there, as it is with every link followed;
/// what is not there yet on the way from it; and the file's own name. Nothing
/// where a link on the way leads nowhere, or a way up is in what is not there.
fn led(path: &Path) -> Option<(PathBuf, PathBuf, OsString)> {
    let path = std::path::absolute(path).ok()?;
    // `x/..` and `x/` name a folder.
    let Some(Component::Normal(name)) = path.components().next_back() else { return None };
    let mut folder = path.parent()?;
    let mut rest = Vec::new();
    loop {
        match kernel::whole::whole(folder) {
            Ok(whole) => return Some((whole, rest.iter().rev().collect(), name.to_os_string())),
            Err(_) if folder.symlink_metadata().is_ok() => return None,
            Err(_) => {
                let Some(Component::Normal(name)) = folder.components().next_back() else { return None };
                rest.push(name.to_os_string());
                folder = folder.parent()?;
            }
        }
    }
}
