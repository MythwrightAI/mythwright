//! A folder held open, and what is in it looked at and changed there.
//!
//! A home of an agent's own is the agent's to change while the daemon sees to
//! it: a program at work there can put a link in a folder's place between any
//! two things the daemon does by a path. Looked at by its path a name is in the
//! home; removed by the same path a moment later it is in whatever folder of
//! the person's the link leads to.
//!
//! So nothing in such a home is done by a path from the top. Whoever keeps it
//! opens a folder no such program can put another in the place of
//! ([`Folder::at`]), and goes on from there a name at a time, each folder opened
//! within the one before and never by way of a link ([`Folder::within`]). What
//! is then looked at, taken away, made or let be written is a name in the
//! folder that is held open, or that folder itself, wherever it has been moved
//! to since. A program that turns a folder and a link about over and over is
//! given up on after a few tries ([`Stopped::Turned`]).
//!
//! A file is written there the same way ([`Folder::write`]): made beside what is
//! there, as one that was not there before, and given its name within the held
//! folder. And read ([`Folder::read`]) only where it is a plain file: what a link
//! leads to is somebody else's, and a pipe would keep the daemon waiting.
//!
//! Where the system is not a Unix no wall is held, so no program is behind one
//! that could change only its home: there the same is done by a path (`bypath`).

use std::ffi::{OsStr, OsString};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Component, Path, PathBuf};

pub mod moment;

#[cfg(unix)]
#[path = "opened/unix.rs"]
mod held;

#[cfg(not(unix))]
#[path = "opened/bypath.rs"]
mod held;

/// How many times one name is come to again, because it was something else
/// when it was to be opened or changed, before it is given up. Two are had
/// where nobody turns anything about: a link taken away, and a folder made.
const TRIES: usize = 8;

/// What a name in a folder is, a link never followed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Is {
    Nothing,
    Link,
    Folder,
    /// A file that is empty and that nobody may write (0444), as what holds a
    /// wall leaves one it made to lay something on.
    Left,
    /// Any other file, or whatever else a system keeps under a name.
    Other,
}

/// Why something in a folder could not be seen to.
#[derive(Debug)]
pub enum Stopped {
    /// A link was there again each time it had been taken away.
    Turned(PathBuf),
    /// This folder is shut against writing, and was not to be opened now.
    Shut(PathBuf),
    /// The system would not, at this place.
    Not(PathBuf, io::Error),
}

/// A folder held open.
#[derive(Debug)]
pub struct Folder {
    held: held::Held,
    /// What it was opened as: to say it, and never to go by.
    at: PathBuf,
}

impl Folder {
    /// The folder at `path`, links followed: only one that whoever asks can
    /// vouch for, all the way to it.
    pub fn at(path: &Path) -> io::Result<Folder> {
        Ok(Folder { held: held::Held::at(path)?, at: path.to_path_buf() })
    }

    /// The folder `name` in this one. `None` where that is no folder now, a
    /// link to one included.
    pub fn within(&self, name: &OsStr) -> io::Result<Option<Folder>> {
        let held = self.held.within(name)?;
        moment::looked(|| self.at.join(name));
        Ok(held.map(|held| Folder { held, at: self.at.join(name) }))
    }

    /// What `name` in it is.
    pub fn is(&self, name: &OsStr) -> io::Result<Is> {
        let is = self.held.is(name)?;
        moment::looked(|| self.at.join(name));
        Ok(is)
    }

    /// The names of what is in it.
    pub fn names(&self) -> io::Result<Vec<OsString>> {
        let names = self.held.names()?;
        moment::looked(|| self.at.clone());
        Ok(names)
    }

    /// Takes `name` in it away: a file or a link, and never a folder.
    pub fn take_away(&self, name: &OsStr) -> io::Result<()> {
        self.held.take_away(name)
    }

    /// Takes `name` in it away, whatever it is: a folder with all that is in
    /// it, and a link in it as a link. The first thing that cannot be taken
    /// away ends it.
    pub fn take_away_whole(&self, name: &OsStr) -> io::Result<()> {
        one(name)?;
        let Some(folder) = self.within(name)? else { return self.take_away(name) };
        for inside in folder.names()? {
            folder.take_away_whole(&inside)?;
        }
        self.held.take_away_emptied(name)
    }

    /// What is in the file `name` in it, and no more than its first `most`
    /// bytes. `None` where there is no plain file of that name, a link to one
    /// included.
    pub fn read(&self, name: &OsStr, most: usize) -> io::Result<Option<Vec<u8>>> {
        one(name)?;
        let mut read = None;
        if let Some(file) = self.held.opened(name)?
            && file.metadata()?.is_file()
        {
            let mut said = Vec::new();
            file.take(most as u64).read_to_end(&mut said)?;
            read = Some(said);
        }
        moment::looked(|| self.at.join(name));
        Ok(read)
    }

    /// Writes the file `name` in it, whole at once: over what file or link was
    /// there, and never over a folder. Where it is `private`, nobody but its
    /// owner can read it from the moment it is there.
    pub fn write(&self, name: &OsStr, bytes: &[u8], private: bool) -> io::Result<()> {
        let mut part = self.begins(name, private)?;
        part.write_all(bytes)?;
        part.done()
    }

    /// Begins the file `name` in it, for what comes a piece at a time: it has
    /// its name once it is done ([`Part::done`]), and is gone where it never is.
    pub fn begins(&self, name: &OsStr, private: bool) -> io::Result<Part> {
        one(name)?;
        let mut beside = OsString::from(".");
        beside.push(name);
        beside.push(format!(".{}.part", &kernel::id::secret()[..12]));
        let folder = self.again()?;
        let file = Some(folder.held.new_file(&beside, private)?);
        Ok(Part { folder, file, beside, name: name.to_os_string() })
    }

    /// Makes the folder `name` in it.
    pub fn make(&self, name: &OsStr) -> io::Result<()> {
        self.held.make(name)
    }

    /// Lets whoever owns it write in it, as they may say of what is theirs.
    pub fn opens_to_us(&self) -> io::Result<()> {
        self.held.opens_to_us()
    }

    /// Sees to it that no link is on the way to `within`, from the top of this
    /// folder and that name included: each is taken away. Answers what is
    /// there then. Where nothing is, something can be made there: a folder on
    /// the way that is shut against writing is opened, where `may_open`.
    pub fn without_links(&self, within: &Path, may_open: bool) -> Result<Is, Stopped> {
        self.sees_to(within, may_open, false).map(|(is, _)| is)
    }

    /// The folder `within`, from the top of this one, made where it is not
    /// there, and in the place of a link on the way to it.
    pub fn folder(&self, within: &Path, may_open: bool) -> Result<Folder, Stopped> {
        let (_, folder) = self.sees_to(within, may_open, true)?;
        folder.ok_or_else(|| Stopped::Not(self.at.join(within), ErrorKind::NotADirectory.into()))
    }

    /// What `within` is, with the folder it is in and its name there, where it
    /// is come to by no link. Nothing is changed.
    pub fn look(&self, within: &Path) -> Option<(Folder, OsString, Is)> {
        let mut names = names_of(within).ok()?;
        let last = names.pop()?;
        let mut here = self.again().ok()?;
        for name in names {
            here = here.within(&name).ok()??;
        }
        let is = here.is(&last).ok()?;
        Some((here, last, is))
    }

    fn again(&self) -> io::Result<Folder> {
        Ok(Folder { held: self.held.again()?, at: self.at.clone() })
    }

    fn sees_to(&self, within: &Path, may_open: bool, make: bool) -> Result<(Is, Option<Folder>), Stopped> {
        let not = |at: &Path, err: io::Error| Stopped::Not(at.to_path_buf(), err);
        let names = names_of(within).map_err(|err| not(&self.at.join(within), err))?;
        let mut here = self.again().map_err(|err| not(&self.at, err))?;
        for (nth, name) in names.iter().enumerate() {
            let (at, last) = (here.at.join(name), nth + 1 == names.len());
            let mut tries = 0;
            here = loop {
                if tries == TRIES {
                    return Err(Stopped::Turned(at));
                }
                tries += 1;
                // What it is may be otherwise by the next line: then that
                // comes to nothing, in this folder, and it is asked again.
                match here.is(name).map_err(|err| not(&at, err))? {
                    Is::Link => {
                        let taken = here.changing(may_open, |here| here.take_away(name))?;
                        let gone = |err: &io::Error| {
                            matches!(err.kind(), ErrorKind::NotFound | ErrorKind::IsADirectory)
                        };
                        taken.or_else(|err| if gone(&err) { Ok(()) } else { Err(not(&at, err)) })?;
                    }
                    Is::Folder if last && !make => return Ok((Is::Folder, None)),
                    Is::Folder => {
                        if let Some(next) = here.within(name).map_err(|err| not(&at, err))? {
                            break next;
                        }
                    }
                    Is::Nothing if make => {
                        let made = here.changing(may_open, |here| here.make(name))?;
                        let there = |err: &io::Error| err.kind() == ErrorKind::AlreadyExists;
                        made.or_else(|err| if there(&err) { Ok(()) } else { Err(not(&at, err)) })?;
                    }
                    Is::Nothing => {
                        here.changing(may_open, |here| here.held.may_be_written())?
                            .map_err(|err| not(&here.at, err))?;
                        return Ok((Is::Nothing, None));
                    }
                    is if last && !make => return Ok((is, None)),
                    // A file, where a folder is to be.
                    _ if make => return Err(not(&at, ErrorKind::NotADirectory.into())),
                    _ => return Ok((Is::Other, None)),
                }
            };
        }
        Ok((Is::Folder, Some(here)))
    }

    /// Does `what` in this folder, and once more with the folder opened to
    /// whoever owns it where it was shut against them and `may_open`.
    fn changing(
        &self,
        may_open: bool,
        what: impl Fn(&Folder) -> io::Result<()>,
    ) -> Result<io::Result<()>, Stopped> {
        match what(self) {
            Err(err) if err.kind() == ErrorKind::PermissionDenied => {
                if !may_open {
                    return Err(Stopped::Shut(self.at.clone()));
                }
                self.opens_to_us().map_err(|err| Stopped::Not(self.at.clone(), err))?;
                Ok(what(self))
            }
            came => Ok(came),
        }
    }
}

/// A file being written in a folder held open, under a name of its own beside
/// the one it is to have ([`Folder::begins`]).
#[derive(Debug)]
pub struct Part {
    folder: Folder,
    /// Closed before it has its name: some systems let no open file be renamed.
    file: Option<std::fs::File>,
    beside: OsString,
    name: OsString,
}

impl Part {
    /// Gives it its name, in the place of what file or link is there.
    pub fn done(mut self) -> io::Result<()> {
        drop(self.file.take());
        self.folder.held.rename(&self.beside, &self.name)
    }

    fn file(&mut self) -> io::Result<&mut std::fs::File> {
        self.file.as_mut().ok_or_else(|| ErrorKind::BrokenPipe.into())
    }
}

impl Write for Part {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.file()?.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file()?.flush()
    }
}

impl Drop for Part {
    fn drop(&mut self) {
        // Where it was given its name nothing is there under this one.
        drop(self.file.take());
        let _ = self.folder.take_away(&self.beside);
    }
}

/// What is at `path`, a file or a folder, held open to be handed on, and whether
/// it is a folder. It is come to a name at a time from the top and by no link,
/// its own name included: whoever plans to show something writes it with every
/// link followed, so that one on the way is one somebody put there since.
#[cfg(unix)]
pub fn by_no_link(path: &Path) -> io::Result<(std::os::fd::OwnedFd, bool)> {
    let not_so = |why: &str| io::Error::new(ErrorKind::InvalidInput, why);
    let within = path.strip_prefix("/").map_err(|_| not_so("it is not written from the top"))?;
    let mut names = names_of(within)?;
    // The whole device is the top itself.
    let last = names.pop().unwrap_or_else(|| ".".into());
    let mut here = Folder::at(Path::new("/"))?;
    let a_link = |at: &Path| io::Error::other(format!("`{}` is a link", at.display()));
    for name in names {
        here = match here.within(&name)? {
            Some(next) => next,
            None if here.is(&name)? == Is::Link => return Err(a_link(&here.at.join(&name))),
            None => return Err(ErrorKind::NotFound.into()),
        };
    }
    here.held.holds(&last)?.ok_or_else(|| a_link(path))
}

/// Holds that `name` is one name in a folder, and no way to anywhere else.
fn one(name: &OsStr) -> io::Result<()> {
    match names_of(Path::new(name))?.as_slice() {
        [only] if only == name => Ok(()),
        _ => Err(io::Error::new(ErrorKind::InvalidInput, "it is not one name in the folder")),
    }
}

/// The names of a path that goes only down, one after another.
fn names_of(within: &Path) -> io::Result<Vec<OsString>> {
    let down = |part| match part {
        Component::Normal(name) => Ok(name.to_os_string()),
        _ => Err(io::Error::new(ErrorKind::InvalidInput, "it does not go only down from the folder")),
    };
    within.components().map(down).collect()
}
