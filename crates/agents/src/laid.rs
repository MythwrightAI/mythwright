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

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};

use hosting::Shown;
use hosting::wall::left_behind;

use crate::Agents;
use crate::walled::Needs;

/// The folder of the records, beside the agents' own: no agent can be called
/// it (a name has no dot), and none is shown it.
const RECORDS: &str = ".laid";

/// One home, and what readying it goes by.
pub(crate) struct Laying {
    /// The home, on this device.
    own: PathBuf,
    /// Where what was made in it is written down.
    record: PathBuf,
    /// What the agent's package says, where it has one.
    needs: Option<Needs>,
}

impl Agents {
    /// The home `slot` has for `kept`, or its ordinary one, to be readied.
    pub(crate) fn laying(&self, slot: &str, kept: Option<&str>, needs: Option<Needs>) -> Laying {
        let own = self.home_for(slot, kept);
        Laying { own: kernel::whole::whole(&own).unwrap_or(own), record: self.record_of(slot, kept), needs }
    }

    fn record_of(&self, slot: &str, kept: Option<&str>) -> PathBuf {
        let of = self.records_of(slot);
        match kept {
            Some(kept) => of.join(crate::kept::PLACES).join(format!("{kept}.json")),
            None => of.join("home.json"),
        }
    }

    /// The folder of every record of `slot`'s homes.
    fn records_of(&self, slot: &str) -> PathBuf {
        self.inner.config.home.join(RECORDS).join(slot)
    }

    /// Forgets what is written down of the home `slot` had for `kept`, which
    /// is gone, or of every home it had.
    pub(crate) fn forget_laid(&self, slot: &str, kept: Option<&str>) {
        let _ = match kept {
            Some(_) => std::fs::remove_file(self.record_of(slot, kept)),
            None => std::fs::remove_dir_all(self.records_of(slot)),
        };
    }
}

impl Laying {
    /// Readies the home for a wall that shows `shown`, where `alone` says
    /// whether no other program of the agent is at work in it: only then is a
    /// file taken away, since what is laid on it in another's view goes from
    /// that view with it. The sentence says why nothing may be started.
    pub(crate) fn before_a_start(&self, shown: &Shown, alone: bool) -> Result<(), String> {
        let laid = shown.laid_in(&self.own);
        for place in &laid {
            without_links(&self.own, &place.within)?;
        }
        let over: BTreeSet<PathBuf> =
            laid.into_iter().filter(|place| place.file).map(|place| place.within).collect();
        let was = self.written()?;
        // What the holder is about to make.
        let mut keeps: BTreeSet<PathBuf> =
            over.iter().filter(|file| self.own.join(file).symlink_metadata().is_err()).cloned().collect();
        for file in was.clone().unwrap_or_else(|| self.by_the_rule_before()) {
            let is_left = self.is_left(&file);
            // One that is no longer as the holder left it is the program's own
            // now, and one that is gone is nobody's.
            let stays = match over.contains(&file) {
                _ if !alone => true,
                true => is_left,
                false => is_left && std::fs::remove_file(self.own.join(&file)).is_err(),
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

    /// Whether `file` of the home is as the holder leaves one, and is come to
    /// by no link, which may lead into the person's home.
    fn is_left(&self, file: &Path) -> bool {
        let by_a_link = file.ancestors().any(|part| self.own.join(part).is_symlink());
        !by_a_link && left_behind(&self.own.join(file))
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
    fn by_the_rule_before(&self) -> BTreeSet<PathBuf> {
        let Some(needs) = &self.needs else { return BTreeSet::new() };
        let kept = needs.keeps.iter().map(PathBuf::from);
        let of_those = needs.signin.iter().chain(&needs.reads).filter_map(|file| Path::new(file).parent());
        let folders: BTreeSet<PathBuf> = of_those
            .filter(|folder| !folder.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .chain(kept.clone())
            .collect();
        let within = folders.iter().flat_map(|folder| {
            let there = std::fs::read_dir(self.own.join(folder)).into_iter().flatten().flatten();
            there.map(|entry| folder.join(entry.file_name()))
        });
        kept.chain(within).filter(|file| self.is_left(file)).collect()
    }
}

/// Whether each of these is in the home, whoever wrote it down.
fn only_within(files: &BTreeSet<PathBuf>) -> bool {
    let down = |part| matches!(part, std::path::Component::Normal(_));
    files.iter().all(|file| !file.as_os_str().is_empty() && file.components().all(down))
}

/// Takes away each link on the way from `own`, which is an agent's to change,
/// to `within` in it, that name included.
pub(crate) fn without_links(own: &Path, within: &Path) -> Result<(), String> {
    let mut place = own.to_path_buf();
    for part in within.components() {
        place.push(part);
        if !place.is_symlink() {
            continue;
        }
        let taken = std::fs::remove_file(&place).or_else(|err| {
            // The agent may have shut the folder the link is in.
            let folder = place.parent().filter(|_| err.kind() == io::ErrorKind::PermissionDenied);
            open_to_us(folder.ok_or(err)?)?;
            std::fs::remove_file(&place)
        });
        taken.map_err(|err| {
            format!(
                "`{}` is a link the agent made in its own home, where something is to be shown to it, and could not \
                 be taken away ({err}). Take it away by hand",
                place.display()
            )
        })?;
    }
    Ok(())
}

/// Lets whoever owns `folder` write in it, as they may say of what is theirs.
#[cfg(unix)]
fn open_to_us(folder: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mode = folder.metadata()?.permissions().mode();
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(mode | 0o700))
}

#[cfg(not(unix))]
fn open_to_us(_: &Path) -> io::Result<()> {
    Ok(())
}
