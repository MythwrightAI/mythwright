//! What a wall's holder lays something on in a home of a program's own.
//!
//! To show something at a name the holder needs a file or a folder of that
//! name to lay it on, and makes one where there is none. In a home of the
//! program's own that is on this device, and stays when the wall is gone. So
//! whoever keeps such a home asks what that will be before a start
//! ([`Shown::laid_in`]): to see that no link leads out of the home there, and
//! to know afterwards which of the files in it are the holder's.

use std::path::{Path, PathBuf};

use super::{Access, Given, Shown, real};

/// A place in a home that something is laid on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Laid {
    /// Where, from the top of that home.
    pub within: PathBuf,
    /// Whether it is a file that is laid there, and not a folder.
    pub file: bool,
}

impl Shown {
    /// Each folder in `own`, a home of the program's own as this device has it,
    /// that is shown in place of one the program is pointed at, from the top of
    /// that home ([`Shown::put_in_place_of`]): to be there before the start.
    pub fn put_from(&self, own: &Path) -> Vec<PathBuf> {
        let own = real(own);
        let put = self.given.iter().filter(|given| self.own.contains(&given.at));
        let within = put.filter_map(|given| given.from.as_ref()?.strip_prefix(&own).ok());
        within.filter(|within| !within.as_os_str().is_empty()).map(Path::to_path_buf).collect()
    }

    /// Each place in `own`, a home or a folder of the program's own as this
    /// device has it, that something is laid on, wherever in the view it is
    /// seen. Not what is laid in something nearer that is itself laid there: a
    /// file hidden in a project of the home is that project's.
    pub fn laid_in(&self, own: &Path) -> Vec<Laid> {
        let own = real(own);
        let place = |given: &Given| -> Option<PathBuf> {
            let around =
                self.given.iter().filter(|over| over.at != given.at && given.at.starts_with(&over.at));
            // The nearest, and of several at one place the last that is said.
            let nearest = around.max_by_key(|over| (over.at.components().count(), over.access))?;
            // In one of these there is nothing of this device's to lay it on.
            if matches!(nearest.access, Access::Hidden | Access::Private) {
                return None;
            }
            let there = nearest.from.as_ref().unwrap_or(&nearest.at);
            let at = there.join(given.at.strip_prefix(&nearest.at).ok()?);
            at.strip_prefix(&own).ok().filter(|within| !within.as_os_str().is_empty()).map(Path::to_path_buf)
        };
        let mut laid: Vec<Laid> = Vec::new();
        for given in &self.given {
            let Some(within) = place(given) else { continue };
            let file = match given.access {
                Access::Private => false,
                Access::Hidden => given.at.is_file(),
                _ => !given.from.as_ref().unwrap_or(&given.at).is_dir(),
            };
            let one = Laid { within, file };
            if !laid.contains(&one) {
                laid.push(one);
            }
        }
        laid
    }
}
