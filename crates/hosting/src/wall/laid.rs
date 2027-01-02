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
use crate::opened::{Folder, Stopped};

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

    /// Each folder in `own` that is held where it is, since something that is
    /// only read is in it ([`Shown::holds_in_its_own`]), from the top of that
    /// home: to be there before the start as well.
    pub fn held_in(&self, own: &Path) -> Vec<PathBuf> {
        let own = real(own);
        let mut held: Vec<PathBuf> = Vec::new();
        for (at, steps) in self.steps_to_what_is_read() {
            for (_, here) in steps.iter().filter(|(there, _)| there != at) {
                if let Ok(within) = here.strip_prefix(&own)
                    && !held.iter().any(|known| known == within)
                {
                    held.push(within.to_path_buf());
                }
            }
        }
        held
    }

    /// Sees to it that no link is on the way to anything that is laid in `own`,
    /// a home that a program behind this wall is given and keeps from one start
    /// to the next, or shares with one before it: each is taken away, by its
    /// name in the folder that is held open. No holder follows one: it starts
    /// nothing then, and one that a command left would stop every later start.
    /// A folder that is shut against writing is left so, since another program
    /// may be at work there. An agent's home is readied by who keeps a record of
    /// it (`agents::laid`).
    pub fn readied(&self, own: &Path) -> Result<(), String> {
        let home =
            Folder::at(own).map_err(|err| format!("`{}` could not be opened ({err})", own.display()))?;
        let mut laid = self.laid_in(own).into_iter();
        laid.try_for_each(|place| home.without_links(&place.within, false).map(|_| ())).map_err(|stopped| {
            match stopped {
                Stopped::Turned(at) => format!(
                    "`{}`, in the home it is given, was a link again each time the link there was taken away. \
                     Another program is at work there and puts it back: ask again once that one has ended",
                    at.display()
                ),
                Stopped::Shut(at) => format!(
                    "`{}`, in the home it is given, is shut against writing, and something is to be laid there. Let \
                     it be written again (`chmod u+rwx`)",
                    at.display()
                ),
                Stopped::Not(at, err) => format!(
                    "`{}`, in the home it is given, could not be made ready for what is to be shown there ({err})",
                    at.display()
                ),
            }
        })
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
