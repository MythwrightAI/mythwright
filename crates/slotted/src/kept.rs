//! The turns in hand that are of a channel kept to its members, as they are held in memory (`Hand`, `Taking`), and why
//! a program that signs in as whoever runs the daemon goes by a place of theirs (`Theirs`, `theirs`).

use std::collections::{HashMap, HashSet};
use std::sync::RwLock;

/// The folder of an agent's own in which what is its own for each kept
/// channel is, a folder each, called by the channel's id.
pub const PLACES: &str = "kept";

/// The turns in hand that are of a kept channel: for each, whose it is
/// and which channel.
#[derive(Default)]
pub struct Hand {
    asked: RwLock<HashMap<String, (String, String)>>,
    /// The agents this factory does not start, each as an actor: of a
    /// kept channel it is in with no turn, as a person is.
    outside: RwLock<HashSet<String>>,
}

impl Hand {
    /// Whether the agent that is `actor` has a turn of `channel` in hand.
    pub fn has(&self, channel: &str, actor: &str) -> bool {
        let asked = self.asked.read().expect("agents lock");
        asked.values().any(|(whose, of)| whose == actor && of == channel)
    }

    /// Whether the agent that is `actor` is one this factory does not
    /// start.
    pub fn outside(&self, actor: &str) -> bool {
        self.outside.read().expect("agents lock").contains(actor)
    }

    /// The agent called `slot` is one this factory does not start, or is
    /// not, or is gone: said once its row says so.
    pub fn is_outside(&self, slot: &str, outside: bool) {
        let (actor, mut known) = (format!("agent:{slot}"), self.outside.write().expect("agents lock"));
        match outside {
            true => known.insert(actor),
            false => known.remove(&actor),
        };
    }

    /// The turn `id`, of the agent called `slot` and of `channel`, is in
    /// hand.
    pub fn takes(&self, id: &str, slot: &str, channel: &str) {
        let of = (format!("agent:{slot}"), channel.to_string());
        self.asked.write().expect("agents lock").insert(id.to_string(), of);
    }

    /// The turn `id` is in hand no longer: said before its row says so.
    pub fn gives_back(&self, id: &str) {
        self.asked.write().expect("agents lock").remove(id);
    }

    /// The turn `id` taken in hand as it is about to be written as
    /// begun, where it is of a kept channel: whoever hears that it began
    /// is told so in that write, and finds the channel open to its
    /// agent. It is given back unless the write came to say so.
    pub fn taking<'a>(&'a self, id: &'a str, slot: &str, kept: Option<&str>) -> Taking<'a> {
        if let Some(channel) = kept {
            self.takes(id, slot, channel);
        }
        Taking { hand: self, id, begun: false }
    }
}

/// A turn in hand whose row does not say so yet. Let go of before the
/// row does (the write was not made, or began nothing, or whoever asked
/// for it went away), it is in hand no longer: the memory may say less
/// than the rows for a moment, and never goes on saying more.
pub struct Taking<'a> {
    hand: &'a Hand,
    id: &'a str,
    begun: bool,
}

impl Taking<'_> {
    /// Its row says it began.
    pub fn begun(mut self) {
        self.begun = true;
    }
}

impl Drop for Taking<'_> {
    fn drop(&mut self) {
        if !self.begun {
            self.hand.gives_back(self.id);
        }
    }
}

/// Why a program that signs in as whoever runs the daemon goes by a place
/// of theirs that is not told apart as its usual one in a home of its own
/// is, where it does. Such an agent is in no channel kept to its members
/// (`Agents::unparted`), and is told what it is and how it stands ahead of
/// what it is asked. Any other is shown, in a home of its own, only what
/// its package says is its sign-in (`agent.wall.signin`), and what it only
/// reads (`agent.wall.reads`).
pub enum Theirs {
    /// The daemon was started with this variable naming a folder for the
    /// program, where it keeps everything. Where its package says its
    /// sign-in, a folder of the agent's own is shown there with that in it
    /// (`Agents::behind`); where it does not, the folder is shown whole.
    Named(String),
    /// Its package says what it keeps there and not which of it is its
    /// sign-in: it is shown all of it (`agent.wall.keeps`), as one place.
    Unsaid,
}

/// Why `package`'s program, signing in as whoever runs the daemon, goes by
/// a place of theirs, where it does ([`Theirs`]). Asked as things stand:
/// the daemon started another way may change it.
pub fn theirs(package: &extensions::Extension) -> Option<Theirs> {
    let named = package.signin.iter().flat_map(|by| by.variables()).find(|variable| {
        std::env::var_os(variable).is_some_and(|folder| std::path::Path::new(&folder).is_dir())
    });
    if let Some(variable) = named {
        return Some(Theirs::Named(variable));
    }
    let needs = &package.wall;
    (!needs.keeps.is_empty() && needs.signin.is_empty()).then_some(Theirs::Unsaid)
}
