//! Where what is searched comes from: each kind of thing the index holds
//! is a [`Source`], registered with the search by the kinds it puts in.
//!
//! A source says which events it hears, what it holds of everything (for
//! a full pass), what an event it hears changes, and who may read what
//! is found of it. The search asks each in turn and knows none of them:
//! the files of projects and the documents of libraries ([`crate::files`]),
//! what was said in channels ([`crate::said`]), cards ([`crate::cards`]),
//! the rows of tables and the topics ([`crate::rows`]), and what a
//! blueprint or a package puts in of its own ([`crate::own`]) are five
//! sources of this crate; another is added with
//! [`crate::Search::add_source`].

use kernel::{Event, Principal};

use crate::index::{Entry, Gone};
use crate::{Asked, Hit};

/// Something to be in the index, perhaps not read yet: read (by its
/// source's [`Source::load`]) only where the index does not already hold
/// it at this stamp.
#[derive(Clone, Debug)]
pub struct Pending {
    pub reference: String,
    pub stamp: String,
    pub entry: Option<Entry>,
}

impl Pending {
    /// Something read already.
    pub fn ready(entry: Entry) -> Pending {
        Pending { reference: entry.reference.clone(), stamp: entry.stamp.clone(), entry: Some(entry) }
    }
}

/// What an event a source heard changes in the index.
#[derive(Debug, Default)]
pub struct Changes {
    pub put: Vec<Pending>,
    pub gone: Vec<Gone>,
    /// Whether what is put is held against the stamps the index has, to
    /// read again only what changed: for a whole project's files.
    pub against_kept: bool,
}

impl Changes {
    pub fn put(put: Vec<Pending>) -> Changes {
        Changes { put, ..Changes::default() }
    }

    pub fn gone(gone: Vec<Gone>) -> Changes {
        Changes { gone, ..Changes::default() }
    }
}

/// A kind of thing the index holds, and where it comes from.
pub trait Source: Send + Sync {
    /// What it is called, for what it says of itself.
    fn name(&self) -> &'static str;
    /// Whether what is found of `kind` is its.
    fn holds(&self, kind: &str) -> bool;
    /// How the references it makes begin: a full pass takes away only
    /// what began so and is not there any more.
    fn prefix(&self) -> &'static str;
    /// The events it hears, by topic (a family ends in `*`).
    fn hears(&self) -> &'static [&'static str];
    /// Everything it holds, for a full pass.
    fn everything(&self) -> Asked<'_, Vec<Pending>>;
    /// Reads something it said is pending, where it was not read then:
    /// nothing where it cannot be read, or is not to be held.
    fn load<'a>(&'a self, _pending: &'a Pending) -> Asked<'a, Option<Entry>> {
        Box::pin(async { Ok(None) })
    }
    /// What `event` changes.
    fn heard<'a>(&'a self, event: &'a Event) -> Asked<'a, Changes>;
    /// Of `hits` (all of kinds it holds), which `who` may be shown, in their order.
    fn readable<'a>(&'a self, who: &'a Principal, hits: &'a [Hit]) -> Asked<'a, Vec<bool>>;
    /// Done before a full pass: reading again what says which things are which.
    fn before_pass(&self) -> Asked<'_, ()> {
        Box::pin(async { Ok(()) })
    }
}

/// Every way somebody may be named as having written something, in small
/// letters: their actor, what follows its colon, their name and the
/// handle they are mentioned by.
pub fn by(actor: &str, name: &str) -> Vec<String> {
    let mut by: Vec<String> = Vec::new();
    let mut add = |one: String| {
        if !one.is_empty() && !by.contains(&one) {
            by.push(one);
        }
    };
    add(actor.to_lowercase());
    add(actor.split_once(':').map_or(String::new(), |(_, rest)| rest.to_lowercase()));
    add(name.trim().to_lowercase());
    let words = crate::query::words(&name.to_lowercase());
    add(words.join("-"));
    by
}

/// The text of an event's field.
pub(crate) fn text(event: &Event, key: &str) -> String {
    event.data[key].as_str().unwrap_or_default().to_string()
}
