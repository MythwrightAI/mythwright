//! What a wall left behind in an agent's own home, taken away before its
//! program is started there.
//!
//! To lay a file over a home, what holds the wall first makes an empty one
//! there that nobody may write (`hosting::wall::left_behind`), and leaves it.
//! While something is laid on it each time it is never seen. Once nothing is
//! (a package no longer names the file, the person took theirs away or signed
//! out), it is what the program finds at a name that should be its own, and
//! cannot write.
//!
//! **Only while no program of the agent is at work in that home.** Taking
//! away a file that something is laid on in another program's view takes what
//! is laid there out of that view: an agent at work would lose its sign-in.
//! So who is at work in each home is kept here ([`AtWork`]), the turns an
//! earlier daemon left in hand among them, whose programs may have gone on by
//! themselves. Whoever comes to a home that is empty clears it and is at work
//! there, in one step: of a turn and a try (`crate::tried`) that begin
//! together the first clears, and the other finds it cleared.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use hosting::Shown;
use hosting::wall::left_behind;

use crate::walled::{Behind, Needs};
use crate::{Agents, Slot};

/// One of an agent's homes: whose it is, and the channel kept to its members
/// that it is for, where it is for one (`Agents::home_for`).
type Home = (String, Option<String>);

/// Who is at work in each home: turns by their ids, and tries by one of
/// their own.
#[derive(Default)]
pub(crate) struct AtWork(Mutex<HashMap<Home, HashSet<String>>>);

impl AtWork {
    /// The turn `id` was left in hand by an earlier daemon, and its program
    /// may be at work.
    pub(crate) fn left(&self, slot: &str, kept: Option<&str>, id: &str) {
        let home = (slot.to_string(), kept.map(str::to_string));
        self.0.lock().expect("agents lock").entry(home).or_default().insert(id.to_string());
    }

    /// The turn `id` is in hand no longer, begun here or not.
    pub(crate) fn ended(&self, id: &str) {
        self.0.lock().expect("agents lock").retain(|_, there| {
            there.remove(id);
            !there.is_empty()
        });
    }

    /// `id` comes to be at work in `home`, until what is given back is let go
    /// of. `clears` is done first, where nobody else is there.
    fn enters(self: &Arc<Self>, home: Home, id: &str, clears: impl FnOnce()) -> There {
        let mut at_work = self.0.lock().expect("agents lock");
        let there = at_work.entry(home).or_default();
        if there.iter().all(|other| other == id) {
            clears();
        }
        there.insert(id.to_string());
        There { at_work: self.clone(), id: id.to_string() }
    }
}

/// Somebody at work in a home, for as long as this is held.
pub(crate) struct There {
    at_work: Arc<AtWork>,
    id: String,
}

impl Drop for There {
    fn drop(&mut self) {
        self.at_work.ended(&self.id);
    }
}

impl Agents {
    /// Says that a program of `slot`'s is about to be at work for `id` in the
    /// home it has for `kept`, or its ordinary one, and first takes away what
    /// a wall left there that is in the way of `behind`. Nothing is, for one
    /// `taken_up`, which is at work already.
    pub(crate) fn enters(
        &self,
        slot: &Slot,
        kept: Option<&str>,
        id: &str,
        behind: Option<&Behind>,
        taken_up: bool,
    ) -> There {
        let home = (slot.name.clone(), kept.map(str::to_string));
        self.inner.at_work.enters(home, id, || {
            if let Some(behind) = behind.filter(|_| !taken_up)
                && let Some(package) = self.extension(&slot.adapter)
            {
                clear(
                    &self.inner.config.home,
                    &self.home_for(&slot.name, kept),
                    &package.wall,
                    &behind.shown,
                );
            }
        })
    }
}

/// Takes away of the home `own`, which is under `top`, each file a wall left
/// there on which `shown` lays nothing: directly in a folder the package says
/// its program keeps, or that its sign-in or what it only reads is in, or one
/// it keeps that is a file. Never by way of a link: the home is the agent's to
/// change, and one there may lead into the person's. What cannot be taken
/// away is left.
fn clear(top: &Path, own: &Path, needs: &Needs, shown: &Shown) {
    let by_no_link = |path: &PathBuf| {
        path.strip_prefix(top).is_ok_and(|within| within.ancestors().all(|part| !top.join(part).is_symlink()))
    };
    let kept = needs.keeps.iter().map(|kept| own.join(kept));
    let of_those = needs.signin.iter().chain(&needs.reads).filter_map(|file| Path::new(file).parent());
    let folders: BTreeSet<PathBuf> = of_those
        .filter(|folder| !folder.as_os_str().is_empty())
        .map(|folder| own.join(folder))
        .chain(kept.clone())
        .collect();
    let within = folders
        .iter()
        .filter(|folder| by_no_link(folder))
        .flat_map(|folder| std::fs::read_dir(folder).into_iter().flatten().flatten())
        .map(|entry| entry.path());
    for file in kept.chain(within) {
        if by_no_link(&file) && left_behind(&file) && !shown.lays_on(&file) {
            let _ = std::fs::remove_file(&file);
        }
    }
}
