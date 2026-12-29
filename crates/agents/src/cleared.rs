//! Who is at work in each of an agent's own homes, and what a wall left there
//! taken away before a program is started in one.
//!
//! To lay a file over a home, what holds the wall first makes an empty one
//! there that nobody may write (`hosting::wall::left_behind`), and leaves it.
//! While something is laid on it each time it is never seen. Once nothing is
//! (a package no longer names the file, the person took theirs away or signed
//! out), it is what the program finds at a name that should be its own, and
//! cannot write. Which files those are is written down as they are made
//! ([`crate::laid`]).
//!
//! **Only while no program of the agent is at work in that home.** Taking
//! away a file that something is laid on in another program's view takes what
//! is laid there out of that view: an agent at work would lose its sign-in.
//! So who is at work in each home is kept here ([`AtWork`]), the turns an
//! earlier daemon left in hand among them, whose programs may have gone on by
//! themselves. A home is readied right before the start, and whoever does so
//! is at work there from then, in one step: of a turn and a try
//! (`crate::tried`) that begin together the first clears, and the other finds
//! it cleared.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use hosting::Shown;

use crate::walled::{Behind, Readies};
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
        let _ = self.begins((slot.to_string(), kept.map(str::to_string)), id, |_| Ok(()));
    }

    /// The turn `id` is in hand no longer, begun here or not.
    pub(crate) fn ended(&self, id: &str) {
        self.0.lock().expect("agents lock").retain(|_, there| {
            there.remove(id);
            !there.is_empty()
        });
    }

    /// `id` is at work in `home` from now, once `readies` has been done
    /// there, told whether nobody else is: not where that says why nothing
    /// may be started.
    fn begins(
        &self,
        home: Home,
        id: &str,
        readies: impl FnOnce(bool) -> Result<(), String>,
    ) -> Result<(), String> {
        let mut at_work = self.0.lock().expect("agents lock");
        readies(at_work.get(&home).is_none_or(|there| there.iter().all(|other| other == id)))?;
        at_work.entry(home).or_default().insert(id.to_string());
        Ok(())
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
    /// home it has for `kept`, or its ordinary one. Behind a wall it is from
    /// when it is started, and the home is readied then for what `behind` will
    /// show; nothing is readied for one `taken_up`, which is at work already.
    pub(crate) fn enters(
        &self,
        slot: &Slot,
        kept: Option<&str>,
        id: &str,
        behind: Option<&mut Behind>,
        taken_up: bool,
    ) -> There {
        let there = There { at_work: self.inner.at_work.clone(), id: id.to_string() };
        let Some(behind) = behind.filter(|_| !taken_up) else {
            self.inner.at_work.left(&slot.name, kept, id);
            return there;
        };
        let needs = self.extension(&slot.adapter).map(|package| package.wall.clone());
        let laying = self.laying(&slot.name, kept, needs);
        let home = (slot.name.clone(), kept.map(str::to_string));
        let (at_work, id) = (self.inner.at_work.clone(), id.to_string());
        behind.readies = Some(Readies(Arc::new(move |shown: &Shown| {
            at_work.begins(home.clone(), &id, |alone| laying.before_a_start(shown, alone))
        })));
        there
    }
}
