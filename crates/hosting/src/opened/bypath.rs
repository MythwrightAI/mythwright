//! A folder gone by its path, where no wall is held and nothing is kept from a
//! program: nothing is held open, and nothing is left by a wall.

use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};

use super::Is;

#[derive(Debug)]
pub(super) struct Held(PathBuf);

impl Held {
    pub(super) fn at(path: &Path) -> io::Result<Held> {
        match std::fs::metadata(path)?.is_dir() {
            true => Ok(Held(path.to_path_buf())),
            false => Err(io::ErrorKind::NotADirectory.into()),
        }
    }

    pub(super) fn again(&self) -> io::Result<Held> {
        Ok(Held(self.0.clone()))
    }

    pub(super) fn within(&self, name: &OsStr) -> io::Result<Option<Held>> {
        let is = self.is(name)? == Is::Folder;
        Ok(is.then(|| Held(self.0.join(name))))
    }

    pub(super) fn is(&self, name: &OsStr) -> io::Result<Is> {
        match self.0.join(name).symlink_metadata() {
            Ok(there) if there.is_symlink() => Ok(Is::Link),
            Ok(there) if there.is_dir() => Ok(Is::Folder),
            Ok(_) => Ok(Is::Other),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Is::Nothing),
            Err(err) => Err(err),
        }
    }

    pub(super) fn names(&self) -> io::Result<Vec<OsString>> {
        std::fs::read_dir(&self.0)?.map(|entry| Ok(entry?.file_name())).collect()
    }

    pub(super) fn take_away(&self, name: &OsStr) -> io::Result<()> {
        std::fs::remove_file(self.0.join(name))
    }

    pub(super) fn make(&self, name: &OsStr) -> io::Result<()> {
        std::fs::create_dir(self.0.join(name))
    }

    pub(super) fn may_be_written(&self) -> io::Result<()> {
        Ok(())
    }

    pub(super) fn opens_to_us(&self) -> io::Result<()> {
        Ok(())
    }
}
