//! A folder held open by the system: everything is asked of the open folder and
//! a name in it (`openat` and what goes with it), and no link is followed.

use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io;
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use rustix::fs::{self, Access, AtFlags, CWD, Dir, FileType, Mode, OFlags};
use rustix::io::Errno;

use super::Is;

/// How a folder is opened to go on from. On Linux it is only held, which takes
/// being let through it and not being let list it.
#[cfg(target_os = "linux")]
const HOLDS: OFlags = OFlags::PATH;
#[cfg(not(target_os = "linux"))]
const HOLDS: OFlags = OFlags::RDONLY;

#[derive(Debug)]
pub(super) struct Held(OwnedFd);

impl Held {
    pub(super) fn at(path: &Path) -> io::Result<Held> {
        let how = HOLDS | OFlags::DIRECTORY | OFlags::CLOEXEC;
        Ok(Held(fs::openat(CWD, path, how, Mode::empty())?))
    }

    pub(super) fn again(&self) -> io::Result<Held> {
        Ok(Held(self.0.try_clone()?))
    }

    pub(super) fn within(&self, name: &OsStr) -> io::Result<Option<Held>> {
        let how = HOLDS | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        match fs::openat(&self.0, name, how, Mode::empty()) {
            Ok(held) => Ok(Some(Held(held))),
            Err(Errno::NOENT | Errno::NOTDIR | Errno::LOOP) => Ok(None),
            Err(err) => Err(err.into()),
        }
    }

    pub(super) fn is(&self, name: &OsStr) -> io::Result<Is> {
        let there = match fs::statat(&self.0, name, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(there) => there,
            Err(Errno::NOENT) => return Ok(Is::Nothing),
            Err(err) => return Err(err.into()),
        };
        let mode = Mode::from_raw_mode(there.st_mode);
        Ok(match FileType::from_raw_mode(there.st_mode) {
            FileType::Symlink => Is::Link,
            FileType::Directory => Is::Folder,
            FileType::RegularFile if there.st_size == 0 && mode == Mode::from_raw_mode(0o444) => Is::Left,
            _ => Is::Other,
        })
    }

    /// Whatever has the name, held as it is, and whether that is a folder. `None`
    /// where it is a link: held so, `NOFOLLOW` opens the link itself and is no
    /// error, and what is held would be followed by whoever it is handed to.
    pub(super) fn holds(&self, name: &OsStr) -> io::Result<Option<(OwnedFd, bool)>> {
        let held = fs::openat(
            &self.0,
            name,
            HOLDS | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC,
            Mode::empty(),
        );
        let held = match held {
            Err(Errno::LOOP) => return Ok(None),
            held => held?,
        };
        Ok(match FileType::from_raw_mode(fs::fstat(&held)?.st_mode) {
            FileType::Symlink => None,
            is => Some((held, is == FileType::Directory)),
        })
    }

    pub(super) fn names(&self) -> io::Result<Vec<OsString>> {
        let mut names = Vec::new();
        for entry in Dir::new(self.read()?)? {
            let entry = entry?;
            let name = entry.file_name().to_bytes();
            if name != b"." && name != b".." {
                names.push(OsStr::from_bytes(name).to_os_string());
            }
        }
        Ok(names)
    }

    pub(super) fn take_away(&self, name: &OsStr) -> io::Result<()> {
        Ok(fs::unlinkat(&self.0, name, AtFlags::empty())?)
    }

    /// Takes the folder `name` away, which has nothing in it.
    pub(super) fn take_away_emptied(&self, name: &OsStr) -> io::Result<()> {
        Ok(fs::unlinkat(&self.0, name, AtFlags::REMOVEDIR)?)
    }

    /// What has the name, opened to be read, and nobody waited for: not a link,
    /// nor what cannot be opened as a file is (a socket).
    pub(super) fn opened(&self, name: &OsStr) -> io::Result<Option<File>> {
        let how = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
        match fs::openat(&self.0, name, how, Mode::empty()) {
            Ok(file) => Ok(Some(file.into())),
            Err(Errno::NOENT | Errno::LOOP | Errno::NXIO) => Ok(None),
            Err(err) => Err(err.into()),
        }
    }

    /// A file that was not there until now, to be written.
    pub(super) fn new_file(&self, name: &OsStr, private: bool) -> io::Result<File> {
        let how = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let mode = Mode::from_raw_mode(if private { 0o600 } else { 0o666 });
        Ok(fs::openat(&self.0, name, how, mode)?.into())
    }

    pub(super) fn rename(&self, from: &OsStr, to: &OsStr) -> io::Result<()> {
        Ok(fs::renameat(&self.0, from, &self.0, to)?)
    }

    pub(super) fn make(&self, name: &OsStr) -> io::Result<()> {
        Ok(fs::mkdirat(&self.0, name, Mode::from_raw_mode(0o755))?)
    }

    /// An error where something could not be made in it for its mode.
    pub(super) fn may_be_written(&self) -> io::Result<()> {
        Ok(fs::accessat(&self.0, ".", Access::WRITE_OK | Access::EXEC_OK, AtFlags::empty())?)
    }

    pub(super) fn opens_to_us(&self) -> io::Result<()> {
        let folder = self.read()?;
        let mode = Mode::from_raw_mode(fs::fstat(&folder)?.st_mode);
        Ok(fs::fchmod(&folder, mode | Mode::RWXU)?)
    }

    /// The very same folder, opened to be read and to have its mode changed.
    fn read(&self) -> io::Result<OwnedFd> {
        let how = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        Ok(fs::openat(&self.0, ".", how, Mode::empty())?)
    }
}
