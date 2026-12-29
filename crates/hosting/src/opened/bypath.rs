//! A folder gone by its path, where no wall is held and nothing is kept from a
//! program: nothing is held open, and nothing is left by a wall.

use std::ffi::{OsStr, OsString};
use std::fs::File;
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

    pub(super) fn take_away_emptied(&self, name: &OsStr) -> io::Result<()> {
        std::fs::remove_dir(self.0.join(name))
    }

    pub(super) fn opened(&self, name: &OsStr) -> io::Result<Option<File>> {
        match self.is(name)? {
            Is::Left | Is::Other => File::open(self.0.join(name)).map(Some),
            _ => Ok(None),
        }
    }

    /// The system has no word for a file that is its owner's alone as it is
    /// made: it has what the folder gives.
    pub(super) fn new_file(&self, name: &OsStr, _private: bool) -> io::Result<File> {
        File::create_new(self.0.join(name))
    }

    pub(super) fn rename(&self, from: &OsStr, to: &OsStr) -> io::Result<()> {
        std::fs::rename(self.0.join(from), self.0.join(to))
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
