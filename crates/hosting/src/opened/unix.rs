//! A folder held open by the system: everything is asked of the open folder and
//! a name in it (`openat` and what goes with it), and no link is followed.

use std::ffi::{OsStr, OsString};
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
