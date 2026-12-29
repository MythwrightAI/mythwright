//! Where an entry of a home leads, link by link, and what a wall refuses to
//! show through one.
//!
//! Somebody keeps their sign-in as a link into a folder of settings, and that
//! folder may be a project an agent changes. What stands at the end of the
//! link is then the agent's to say: it could put a link of its own there, to a
//! key of the person's, and the next start would show that. So of the links on
//! the way to an entry one is followed and no second ([`led`]): the first is
//! the person's, and what it leads to is a file or folder of its own.
//!
//! That covers any agent's start. Of the wall that is being made more is
//! known, and a sign-in, which is shown to be changed, is refused besides
//! where the link or what it leads to is in a folder this wall gives to
//! change, or where it leads to what this wall shows only to be read, or
//! hides.
//!
//! It is asked as the wall is made, right before what holds it is started,
//! whatever was found when the wall was planned ([`Shown::led_astray`]). What
//! holds it is told a path and follows it once more: the moment between the
//! two is left open, and `docs/working/security.md` says to whom.

use std::collections::VecDeque;
use std::ffi::OsString;
use std::fs::Metadata;
use std::io;
use std::path::{Path, PathBuf};

use super::{Access, Given, SYSTEM, Shared, Shown};

/// How many links are followed before a path is taken to lead in a circle,
/// as many as the system itself follows.
const MOST: usize = 40;

/// Where a path leads.
pub(super) struct Led {
    /// The file or folder itself, said with no link in it.
    pub(super) to: PathBuf,
    /// Each link on the way there that somebody of this device's may have
    /// made, in the order they are followed.
    pub(super) links: Vec<PathBuf>,
}

/// Follows `path`, which is written from the top, one name after another. An
/// error where it leads to nothing.
#[cfg(unix)]
pub(super) fn led(path: &Path) -> io::Result<Led> {
    let named = |path: &Path| -> Vec<OsString> {
        path.components().map(|part| part.as_os_str().to_os_string()).collect()
    };
    let mut ahead: VecDeque<OsString> = named(path).into();
    let (mut to, mut links, mut followed) = (PathBuf::from("/"), Vec::new(), 0);
    while let Some(name) = ahead.pop_front() {
        match name.to_str() {
            Some("/") => to = PathBuf::from("/"),
            Some(".") => {}
            Some("..") => {
                to.pop();
            }
            _ => {
                let next = to.join(&name);
                let meta = next.symlink_metadata()?;
                if !meta.is_symlink() {
                    to = next;
                    continue;
                }
                followed += 1;
                if followed > MOST {
                    return Err(io::Error::other("it leads in a circle"));
                }
                if !the_systems(&to, &meta) {
                    links.push(next.clone());
                }
                for name in named(&std::fs::read_link(&next)?).into_iter().rev() {
                    ahead.push_front(name);
                }
            }
        }
    }
    Ok(Led { to, links })
}

/// Nothing holds a wall there, and nothing asks which links there were.
#[cfg(not(unix))]
pub(super) fn led(path: &Path) -> io::Result<Led> {
    Ok(Led { to: kernel::whole::whole(path)?, links: Vec::new() })
}

/// Whether `link`, which is in `folder`, is one that only the system's owner
/// could have made: `/home` itself is one on some systems.
#[cfg(unix)]
fn the_systems(folder: &Path, link: &Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    let ours = rustix::process::getuid().as_raw();
    folder
        .symlink_metadata()
        .is_ok_and(|folder| only_the_systems(ours, link.uid(), (folder.uid(), folder.mode())))
}

/// Whether a link that is `link`'s, in a folder that is `folder`'s and of that
/// mode, is one nobody but the system's owner could have made, asked by
/// `ours`: both are the system's owner's, and nobody else may write in the
/// folder. Never where whoever asks is that owner: the programs they start
/// could have made it as well.
#[cfg(unix)]
pub fn only_the_systems(ours: u32, link: u32, (folder, mode): (u32, u32)) -> bool {
    // The owner, and how the owner looks from inside a wall, where a number
    // that is not known there is shown as this one.
    let owner = |of: u32| of != ours && matches!(of, 0 | 65534);
    owner(link) && owner(folder) && mode & 0o022 == 0
}

impl Given {
    /// Where on this device what is shown is, and what is covered with
    /// nothing.
    fn of_the_device(&self) -> &Path {
        match &self.from {
            Some(from) if from != Path::new("/dev/null") => from,
            _ => &self.at,
        }
    }
}

impl Shown {
    /// Why an entry of a home cannot be shown for the links on the way to it,
    /// or for where they lead, looked up as things stand now.
    pub(super) fn led_astray(&self) -> Option<String> {
        self.shared.iter().find_map(|shared| self.astray(shared))
    }

    fn astray(&self, shared: &Shared) -> Option<String> {
        let (at, from) = (shared.at.display(), shared.from.display());
        let refused = |why: String| Some(format!("`{at}` cannot be shown behind a wall: {why}"));
        let now = match led(&shared.at) {
            Ok(now) => now,
            // It went with what it led to, as a sign-in does that somebody
            // signs out of: what holds the wall finds nothing to show and
            // starts nothing, and the start is made again (`super::refused`).
            Err(_) if shared.from.symlink_metadata().is_err() => return None,
            Err(_) => return refused(since(&shared.from)),
        };
        if let [first, second, ..] = &now.links[..] {
            return refused(format!(
                "`{}` is a link, and on the way to where it leads is another, `{}`, by which it comes to `{}`. One \
                 link is followed and no second, which an agent that may change that place could have put there. \
                 Look at what the second is. Have `{}` lead to the file or folder itself, or put that in the link's \
                 place",
                first.display(),
                second.display(),
                now.to.display(),
                first.display(),
            ));
        }
        if now.to != shared.from {
            return refused(since(&shared.from));
        }
        let [link] = &now.links[..] else { return None };
        if shared.access != Access::Change {
            return None;
        }
        let shared_too = |given: &Given| {
            self.shared.iter().any(|one| one.at == given.at && given.from.as_ref() == Some(&one.from))
        };
        // A link in such a folder could be led anywhere, and so could a file.
        let changed = self
            .given
            .iter()
            .filter(|given| matches!(given.access, Access::Change | Access::LaneGit) && !shared_too(given));
        let mut changed = changed.map(Given::of_the_device);
        if let Some(folder) = changed.find(|folder| link.starts_with(folder) || now.to.starts_with(folder)) {
            return refused(format!(
                "`{}` is a link that leads to `{from}`, and `{}` is given to this program to change, where it could \
                 put another file in the place of that one. Have it lead to a file or folder kept where no agent \
                 may change anything, or put that in the link's place",
                link.display(),
                folder.display()
            ));
        }
        let read = self.given.iter().filter(|given| matches!(given.access, Access::Read | Access::Hidden));
        let mut read = read.map(Given::of_the_device).chain(SYSTEM.iter().map(Path::new));
        let over = read.find(|read| now.to.starts_with(read) || read.starts_with(&now.to))?;
        refused(format!(
            "`{}` is a link that leads to `{from}`, which would be shown there to be changed, and `{}` is shown to \
             this program only to be read, or not at all. Have it lead to a file or folder of its own, kept \
             anywhere else, or put that in the link's place",
            link.display(),
            over.display()
        ))
    }
}

/// What is said of an entry that led to `from` when the wall was planned, and
/// does not as it is made.
fn since(from: &Path) -> String {
    format!(
        "it led to `{}` a moment ago, and leads somewhere else now. If you changed it just then, ask again. If you \
         did not, look at what is there, and at who may change it",
        from.display()
    )
}
