//! A file that is, behind a wall, the very one that is on this device.
//!
//! A program that is held to a few commands has them named by a bare name, or by
//! a path, and the program that is there under it is to be the person's. It may
//! change its home and where it works, so there are three ways it could put its
//! own there: in a folder that is not on this device, or that the wall does not
//! show; in one it makes again after it put the folder above out of the way; and
//! where a link leads that is shown when what it leads to is not.
//!
//! So a file is held only where it, each link on the way and each folder it is
//! shown in is shown to be read, as it is on the device ([`Shown::hold_as_it_is`]).
//! Then nothing on the way can be renamed ([`Shown::ways_to_what_is_read`]).
//! What cannot be held is said, and is no reason to start nothing: a place that a
//! link leads to and that is not shown is shut instead ([`Shown::hold_named`]).

use std::fmt;
use std::path::{Path, PathBuf};

use super::{Access, Given, SYSTEM, Shown, links_to, real};
use crate::opened::{Folder, Is};

/// Why a file cannot be held as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Unheld {
    /// It is not on this device.
    Gone,
    /// `place` is in a folder that is shown to be changed: `own` is where the
    /// folder is on this device, where it is a home or a folder of the program's
    /// own in the place of another.
    Changed { place: PathBuf, within: PathBuf, own: Option<PathBuf> },
    /// Nothing is shown at `place`, nor where it would be: that is the wall's own
    /// top, in which the program may make what it likes.
    Nowhere { place: PathBuf },
    /// It is hidden, or something else is shown there.
    Hidden { place: PathBuf },
    /// `link` is a link now, in a folder shown to be changed.
    Linked { link: PathBuf },
}

impl fmt::Display for Unheld {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unheld::Gone => write!(to, "there is no such file"),
            Unheld::Changed { place, within, own: Some(_) } => {
                write!(
                    to,
                    "`{}` is not shown to the agent, for whom `{}` is a folder of its own, the agent's to change",
                    place.display(),
                    within.display()
                )
            }
            Unheld::Changed { place, within, own: None } => {
                write!(
                    to,
                    "`{}` is in `{}`, which is the agent's to change",
                    place.display(),
                    within.display()
                )
            }
            Unheld::Nowhere { place } | Unheld::Hidden { place } => {
                write!(to, "`{}` is not shown to the agent", place.display())
            }
            Unheld::Linked { link } => {
                write!(to, "`{}` is a link in a folder that is the agent's to change", link.display())
            }
        }
    }
}

/// Why a program that is named cannot be held as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotHeld {
    pub why: String,
    /// Whether nothing can be run by that path behind the wall, whatever the
    /// program does there: whoever looks along a path of folders goes on to the
    /// next.
    pub shut: bool,
}

/// The folders of a path as a program behind a wall is to be told them
/// ([`Shown::path_held`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PathHeld {
    pub folders: Vec<PathBuf>,
    /// Those left out, each as it was written.
    pub left_out: Vec<PathBuf>,
}

impl Shown {
    /// Sees to it that the file at `path` is, behind this wall, the very one
    /// that is on this device, and that the program can put no other in its
    /// place: a command that its own program will run. The sentence says why it
    /// is not so. Links on the way are held to the same.
    pub fn hold_as_it_is(&mut self, path: &Path) -> Result<(), String> {
        let held = self.as_it_is(path).map_err(|not| not.to_string())?;
        self.holds(held);
        Ok(())
    }

    /// The same for a program found by its name in a folder of the path, which
    /// may not be possible: `path` may be a link there that leads to what is not
    /// shown. The program behind the wall could make that, so the place is shut:
    /// there is a file there that nobody can run, change or put away.
    pub fn hold_named(&mut self, path: &Path) -> Result<(), NotHeld> {
        let not = match self.as_it_is(path) {
            Ok(held) => {
                self.holds(held);
                return Ok(());
            }
            Err(not) => not,
        };
        let at = match &not {
            Unheld::Changed { place, within, own: Some(own) } if can_be_made(own, place, within) => {
                Some(place)
            }
            // Neither can be shut: what is there is the system's, or its devices'.
            Unheld::Nowhere { place } if !["/proc", "/dev"].iter().any(|made| place.starts_with(made)) => {
                Some(place)
            }
            _ => None,
        };
        // Nor one that something is shown in, by the name that is a link outside.
        let at = at.filter(|at| !self.given.iter().any(|given| given.at.starts_with(at)));
        if let Some(at) = at {
            let nothing = Some(PathBuf::from("/dev/null"));
            self.given.push(Given { at: at.clone(), from: nothing, access: Access::Read });
            self.holds(vec![at.clone()]);
        }
        Err(NotHeld { why: not.to_string(), shut: at.is_some() })
    }

    /// The folders of `path` in which a program behind this wall finds what is in
    /// them on this device, and can put nothing: each held, and said by where it
    /// is shown, since a link on the way to it is not there. Every other is left
    /// out: one that is not written from the top, that is not there, that this
    /// wall does not show or shows to be changed, or that no path can say where
    /// it is shown. To be asked once everything is given.
    pub fn path_held(&mut self, path: &str) -> PathHeld {
        let mut told = PathHeld::default();
        for folder in std::env::split_paths(path) {
            let there = real(&folder);
            // `/bin` is a link the system has, and the wall shows it.
            let systems = SYSTEM.iter().any(|system| folder.starts_with(system));
            let as_written = there == folder
                || (systems && links_to(&folder).is_ok_and(|(_, somebodys)| somebodys.is_empty()));
            let said = if as_written { &folder } else { &there };
            let held = match folder.is_absolute() && there.is_dir() && can_be_said(said) {
                true => self.as_it_is(&there).ok(),
                false => None,
            };
            let Some(held) = held else {
                told.left_out.push(folder);
                continue;
            };
            self.holds(held);
            told.folders.push(said.clone());
        }
        told
    }

    fn holds(&mut self, places: Vec<PathBuf>) {
        self.holds_in_its_own();
        for place in places {
            if !self.only_read.contains(&place) {
                self.only_read.push(place);
            }
        }
    }

    /// Each place that is to be held for the file at `path` to be held.
    fn as_it_is(&self, path: &Path) -> Result<Vec<PathBuf>, Unheld> {
        let (to, links) = links_to(path).map_err(|_| Unheld::Gone)?;
        let mut held = Vec::new();
        for place in links.iter().chain([&to]) {
            let holds = |given: &&Given| place.starts_with(&given.at);
            let nearest = self.given.iter().filter(holds);
            let nearest = nearest.max_by_key(|given| (given.at.components().count(), given.access));
            let place = || place.clone();
            match nearest {
                Some(given) if given.access == Access::Read && given.from.is_none() => {
                    // Each that it is in: a folder on the way to an outer one could be renamed too.
                    held.extend(self.given.iter().filter(holds).map(|given| given.at.clone()));
                }
                None if SYSTEM.iter().any(|system| place().starts_with(system)) => {}
                None => return Err(Unheld::Nowhere { place: place() }),
                Some(given) if matches!(given.access, Access::Change | Access::LaneGit) => {
                    let own = given.from.clone().filter(|_| self.own.contains(&given.at));
                    return Err(Unheld::Changed { place: place(), within: given.at.clone(), own });
                }
                Some(_) => return Err(Unheld::Hidden { place: place() }),
            }
        }
        // One put in the way since it was given stops the whole wall, and is no reason to for this. In a home of
        // the program's own each is taken away before the start.
        let own = |here: &Path| {
            let own = self.given.iter().filter(|given| self.own.contains(&given.at));
            own.filter_map(|given| given.from.as_deref()).any(|own| here.starts_with(own))
        };
        for (_, steps) in held.iter().filter_map(|at| Some((at, self.steps_to(at)?))) {
            if let Some((_, link)) = steps.into_iter().find(|(_, here)| here.is_symlink() && !own(here)) {
                return Err(Unheld::Linked { link });
            }
        }
        Ok(held)
    }

    /// Each folder on the way to `at` that this wall has at its own top, and not
    /// from anywhere: the program could rename it, with all that is shown in it,
    /// and make another.
    pub(super) fn above(&self, at: &Path) -> Vec<PathBuf> {
        let given = |folder: &Path| self.given.iter().any(|given| folder.starts_with(&given.at));
        let systems = |folder: &Path| SYSTEM.iter().any(|system| folder.starts_with(system));
        // Something lies on these in every wall, so they cannot be renamed.
        let made = |folder: &Path| {
            ["/proc", "/dev", "/tmp", "/var/tmp"].iter().any(|made| folder == Path::new(made))
        };
        let around = at.ancestors().skip(1).filter(|folder| folder.parent().is_some());
        around.filter(|at| !given(at) && !systems(at) && !made(at)).map(Path::to_path_buf).collect()
    }
}

/// Whether `folder` can be one of a path of folders, and is that folder there:
/// not where its name holds the sign that stands between two (`:`), which would
/// part it or spoil the whole path, nor where it is no text, which a path is
/// handed on as.
fn can_be_said(folder: &Path) -> bool {
    std::env::join_paths([folder]).is_ok_and(|path| path.to_str().is_some())
}

/// Whether a file can be laid at `place`, seen in `within`, a home that is `own`
/// on this device: not where the program has a folder of that name there, or a
/// file where a folder would have to be. Looked at by no link.
fn can_be_made(own: &Path, place: &Path, within: &Path) -> bool {
    let (Ok(home), Ok(rest)) = (Folder::at(own), place.strip_prefix(within)) else { return false };
    let names: Vec<_> = rest.components().collect();
    for nth in 1..=names.len() {
        let on_the_way: PathBuf = names[..nth].iter().collect();
        let last = nth == names.len();
        match home.look(&on_the_way).map(|(_, _, is)| is) {
            Some(Is::Folder) if !last => {}
            // A link is taken away before the start, and what is not there is made.
            Some(Is::Nothing | Is::Link) => return true,
            Some(Is::Left | Is::Other) => return last,
            _ => return false,
        }
    }
    false
}
