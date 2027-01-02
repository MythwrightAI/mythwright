//! An agent's own home made ready for a wall over it, right before a start.
//!
//! To lay a file or a folder there the wall's holder makes one of that name
//! where there is none ([`hosting::wall::laid`]). The home is the agent's to
//! change, so two things are seen to first ([`Laying::before_a_start`]):
//!
//! **No link is on the way to such a place.** The holder follows one, and
//! while it sets a wall up it has all of this device at a path of its own: a
//! link the agent wrote for that had an empty file made anywhere the person
//! may write, under a name of the agent's choosing. So each link on the way
//! is taken away, its own name included, also under another program of the
//! agent that is at work there: what was laid in that one's view is on what is
//! there and not on the link. A program at work can put one back in the moment
//! until the holder has come to it (`docs/working/security.md`).
//!
//! **What the holder will make is written down**, for each home apart: the
//! agent's ordinary one and each kept channel's. A folder shown in place of
//! one its program is pointed at is a folder of that home, and is in its
//! record. Before the holder is started, so that a daemon stopped in between
//! has written down too much and never too little; and out of the agent's
//! reach, since what is written there is what the daemon takes away. A file it
//! names is taken away once nothing is laid on it, where it is still as the
//! holder leaves one, and nothing else is: an empty file of the same mode may
//! be the program's own.
//!
//! A home from before there were records has none until its next start. What
//! may be the holder's there is then written down by the rule there was:
//! every such file in the folders its package names.
//!
//! **Nothing in a home is looked at or changed by its path.** A program at work
//! there could put a link in the place of a folder between the two, and have
//! the daemon do to a file of the person's what it meant for one of the
//! agent's. The home is held open, and everything goes on from there
//! ([`hosting::opened`]). And while another program of the agent is at work in
//! it, no more is done than a start cannot do without: a link on the way is
//! taken away and a folder made in its place. What would take more than that
//! is refused until that program has ended. An agent's standing instructions
//! are written there by the same rule (`crate::told`), and what says where is
//! kept beside the records here.

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};

use hosting::Shown;
use hosting::opened::{Folder, Is, Stopped};

use crate::kept::PLACES;
use crate::walled::Needs;
use crate::{Agents, Slot};

/// The folder of the records, beside the agents' own: no agent can be called
/// it (a name has no dot), and none is shown it.
const RECORDS: &str = ".laid";

/// One home, and what readying it goes by.
pub(crate) struct Laying {
    /// The folder that is the agent's, which its homes are in.
    top: PathBuf,
    /// The home, on this device.
    own: PathBuf,
    /// Where it is from `top`, for one that is a kept channel's.
    of_a_channel: Option<PathBuf>,
    /// Whether the agent works in `top` itself, and is not shown its homes
    /// for kept channels there.
    works_in_top: bool,
    /// Where what was made in it is written down.
    record: PathBuf,
    /// What the agent's package says, where it has one.
    needs: Option<Needs>,
}

impl Agents {
    /// The home `slot` has for `kept`, or its ordinary one, to be readied.
    pub(crate) fn laying(&self, slot: &Slot, kept: Option<&str>, needs: Option<Needs>) -> Laying {
        let (top, own) = (self.inner.config.home.join(&slot.name), self.home_for(&slot.name, kept));
        let of_a_channel = kept.and_then(|_| Some(own.strip_prefix(&top).ok()?.to_path_buf()));
        Laying {
            own: kernel::whole::whole(&own).unwrap_or(own),
            top,
            of_a_channel,
            works_in_top: slot.project.is_none() && kept.is_none(),
            record: self.record_of(&slot.name, kept),
            needs,
        }
    }

    /// The home `slot` has for `kept`, or its ordinary one, there from now on.
    /// The ordinary one is made and looked at by its path: it is bound in the
    /// view of every program of the agent, which then cannot put another there,
    /// and a person may have it on another disk, by a link.
    pub(crate) fn home_made(&self, slot: &str, kept: Option<&str>) -> Result<PathBuf, String> {
        let own = self.home_for(slot, kept);
        match kept {
            Some(kept) => self.place_made(slot, kept, "home")?,
            None => std::fs::create_dir_all(&own).map_err(|err| format!("{}: {err}", own.display()))?,
        }
        Ok(own)
    }

    /// Makes `within`, in the folder that is `slot`'s own for the kept channel
    /// `kept`, where it is not there. By no link: an agent of no project works
    /// in the folder all of it is in, and may have left one before what is
    /// kept there was held from it (`Agents::behind`).
    pub(crate) fn place_made(&self, slot: &str, kept: &str, within: &str) -> Result<(), String> {
        let top = self.inner.config.home.join(slot);
        let made = std::fs::create_dir_all(&top).and_then(|()| Folder::at(&top));
        let made = made.map_err(|err| format!("{}: {err}", top.display()))?;
        let place = Path::new(PLACES).join(kept).join(within);
        made.folder(&place, false).map(|_| ()).map_err(|stopped| match stopped {
            Stopped::Shut(at) => format!(
                "`{}` is shut against writing, and what the agent is to have for that channel is in it. Let it be \
                 written again (`chmod u+rwx`)",
                at.display()
            ),
            other => why(other),
        })
    }

    fn record_of(&self, slot: &str, kept: Option<&str>) -> PathBuf {
        self.kept_of_a_home(slot, kept, "json")
    }

    /// Where what the factory keeps of the home `slot` has for `kept`, or of
    /// its ordinary one, is: out of the reach of every agent.
    pub(crate) fn kept_of_a_home(&self, slot: &str, kept: Option<&str>, what: &str) -> PathBuf {
        let of = self.records_of(slot);
        match kept {
            Some(kept) => of.join(PLACES).join(format!("{kept}.{what}")),
            None => of.join(format!("home.{what}")),
        }
    }

    /// The folder of every record of `slot`'s homes.
    pub(crate) fn records_of(&self, slot: &str) -> PathBuf {
        self.inner.config.home.join(RECORDS).join(slot)
    }

    /// Forgets what is written down of the home `slot` had for `kept`, which
    /// is gone, or of every home it had.
    pub(crate) fn forget_laid(&self, slot: &str, kept: Option<&str>) {
        if kept.is_none() {
            let _ = std::fs::remove_dir_all(self.records_of(slot));
            return;
        }
        for record in [self.record_of(slot, kept), self.kept_of_a_home(slot, kept, crate::told::BRIEFED)] {
            let _ = std::fs::remove_file(record);
        }
    }
}

impl Laying {
    /// Readies the home for a wall that shows `shown`, where `alone` says
    /// whether no other program of the agent is at work in it: only then is a
    /// file taken away, since what is laid on it in another's view goes from
    /// that view with it, and a folder the agent shut opened. The sentence
    /// says why nothing may be started.
    pub(crate) fn before_a_start(&self, shown: &Shown, alone: bool) -> Result<(), String> {
        if self.works_in_top {
            self.held(&self.top)?.folder(Path::new(PLACES), alone).map_err(why)?;
        }
        let home = self.home(alone)?;
        for folder in shown.put_from(&self.own).into_iter().chain(shown.held_in(&self.own)) {
            home.folder(&folder, alone).map_err(why)?;
        }
        // What the holder is about to make is what is not there yet.
        let (mut over, mut keeps) = (BTreeSet::new(), BTreeSet::new());
        for place in shown.laid_in(&self.own) {
            let is = home.without_links(&place.within, alone).map_err(why)?;
            // The holder would say so in words of the system's own.
            if is != Is::Nothing && place.file == (is == Is::Folder) {
                let (found, needed) = if place.file { ("folder", "file") } else { ("file", "folder") };
                return Err(format!(
                    "`{}`, in the agent's own home, is a {found}, and its wall lays a {needed} there. Move what is \
                     there out of the way",
                    self.own.join(&place.within).display()
                ));
            }
            if place.file && is == Is::Nothing {
                keeps.insert(place.within.clone());
            }
            if place.file {
                over.insert(place.within);
            }
        }
        let was = self.written()?;
        for file in was.clone().unwrap_or_else(|| self.by_the_rule_before(&home)) {
            let left = home.look(&file).filter(|(_, _, is)| *is == Is::Left);
            // One that is no longer as the holder left it is the program's own
            // now, and one that is gone is nobody's.
            let stays = match over.contains(&file) {
                _ if !alone => true,
                true => left.is_some(),
                false => left.is_some_and(|(folder, name, _)| folder.take_away(&name).is_err()),
            };
            if stays {
                keeps.insert(file);
            }
        }
        if was.as_ref() == Some(&keeps) {
            return Ok(());
        }
        let text = serde_json::to_vec(&keeps).map_err(io::Error::from);
        text.and_then(|text| hosting::owned::write(&self.record, &text)).map_err(|err| {
            format!(
                "what its wall lays in the agent's home could not be written down in `{}` ({err}), and without that \
                 it could not be told later from what the agent made there",
                self.record.display()
            )
        })
    }

    /// The home held open, come to by no link the agent made. A folder on the
    /// way that is shut against writing is opened where `may_open`.
    pub(crate) fn home(&self, may_open: bool) -> Result<Folder, String> {
        match &self.of_a_channel {
            Some(within) => self.held(&self.top)?.folder(within, may_open).map_err(why),
            None => self.held(&self.own),
        }
    }

    /// The folder at `path` held open, which is one no program of the agent
    /// can put another in the place of ([`Agents::home_made`]).
    fn held(&self, path: &Path) -> Result<Folder, String> {
        Folder::at(path)
            .map_err(|err| format!("`{}`, the agent's own, could not be opened ({err})", path.display()))
    }

    /// What is written down; `None` where nothing is yet. One that cannot be
    /// made out is as none: it is written whole, so nobody here wrote that.
    fn written(&self) -> Result<Option<BTreeSet<PathBuf>>, String> {
        match std::fs::read(&self.record) {
            Ok(text) => Ok(serde_json::from_slice(&text).ok().filter(only_within)),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(format!(
                "what its wall laid in the agent's home before is written down in `{}`, which cannot be read ({err})",
                self.record.display()
            )),
        }
    }

    /// What may be a holder's in a home there is no record of: directly in a
    /// folder the package says its program keeps, or that its sign-in or what
    /// it only reads is in, or one it keeps that is a file.
    fn by_the_rule_before(&self, home: &Folder) -> BTreeSet<PathBuf> {
        let Some(needs) = &self.needs else { return BTreeSet::new() };
        let kept = needs.keeps.iter().map(PathBuf::from);
        let of_those = needs.signin.iter().chain(&needs.reads).filter_map(|file| Path::new(file).parent());
        let folders: BTreeSet<PathBuf> = of_those
            .filter(|folder| !folder.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .chain(kept.clone())
            .collect();
        let within = folders.iter().flat_map(|folder| {
            let there = home.look(folder).and_then(|(around, name, _)| around.within(&name).ok()?);
            let names = there.and_then(|there| there.names().ok()).unwrap_or_default();
            names.into_iter().map(|name| folder.join(name))
        });
        let is_left = |file: &PathBuf| home.look(file).is_some_and(|(_, _, is)| is == Is::Left);
        kept.chain(within).filter(is_left).collect()
    }
}

/// Whether each of these is in the home, whoever wrote it down.
fn only_within(files: &BTreeSet<PathBuf>) -> bool {
    let down = |part| matches!(part, std::path::Component::Normal(_));
    files.iter().all(|file| !file.as_os_str().is_empty() && file.components().all(down))
}

/// Why nothing is started, where something in what is the agent's own could
/// not be seen to.
fn why(stopped: Stopped) -> String {
    match stopped {
        Stopped::Turned(at) => format!(
            "`{}`, in the agent's own home, was a link again each time the link there was taken away. A program of the \
             agent is at work there and puts it back. Ask again once that one has ended",
            at.display()
        ),
        Stopped::Shut(at) => format!(
            "`{}`, in the agent's own home, is shut against writing, and something is to be laid there. It is not \
             opened while another program of the agent is at work there. Ask again once that one has ended",
            at.display()
        ),
        Stopped::Not(at, err) => format!(
            "`{}`, in the agent's own home, could not be made ready for what is to be shown there ({err}). Look at \
             what is there",
            at.display()
        ),
    }
}
