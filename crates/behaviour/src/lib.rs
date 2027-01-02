//! What a behaviour is, as plain values.
//!
//! A behaviour is one pure function, `next(view) -> answer`, and a little
//! about itself (its [`Meta`]). It is asked what is to be done next; the
//! runner does it, records it, and asks again when anything it waits for
//! has come back. It keeps nothing of its own: everything it knows is in
//! the [`View`], and the view is made from what the runner recorded. So
//! the same view always gives the same answer, and a restart is simply
//! asking again (`docs/working/behaviours.md`, section 1).
//!
//! Here are the interface every behaviour meets, whatever it is written
//! in (Rust that ships, or a script loaded while the daemon runs), and
//! [`read`], which turns what one answered into what the runner does, or
//! into the sentence that refuses it. Nothing here runs anything: the
//! runner is the conductor's (`runner::asked`), and what a run's rows
//! come to as a view is `runs::asked`.
//!
//! It names no piece of work: what a behaviour decides is actions by name
//! and their arguments.

pub mod around;
pub mod at;
pub mod catalog;
pub mod desired;
pub mod each;
pub mod events;
pub mod inside;
pub mod labels;
pub mod laidout;
mod meta;
pub mod naming;
pub mod outside;
pub mod passed;
mod read;
mod shipped;
pub mod taking;
pub mod topics;
pub mod types;
mod view;
pub mod whose;

use std::sync::Arc;

pub use meta::{
    BLUEPRINTS, Case, Hears, Meta, OFFERS, Poll, Setting, Stop, Use, not_here, requires_well, requires_wrong,
};
pub use read::{Answer, Decision, OWN, read, read_within};
pub use shipped::{Among, Shipped};
pub use view::{Done, DoneStatus, View};

pub use catalog::{
    ActionList, ActionSpec, ArgSpec, Catalog, Makes, Modelled, NoCatalog, intrinsic, intrinsics,
};
pub use events::{EventList, EventSpec, FieldSpec};
pub use inside::Within;
pub use labels::Labels;
pub use topics::{RESERVED_TOPICS, grants, is_topic};
pub use types::ValueType;

/// At most so many of a run's decisions are in hand at once.
pub const MOST_IN_HAND: usize = 16;
/// At most so many decisions are made in one run. What is done for each
/// of a list, however long, is one decision ([`each`]), so a column of
/// thousands of cards is one; this bounds what a run's view and what one
/// answer can grow to, so that a behaviour that decides without end fails
/// where it would otherwise flood the journal. A factory may be given
/// another (`api::Config::most_decided`), as a test is that looks at a
/// column just past it without laying a column of hundreds.
pub const MOST_DECIDED: usize = 256;
/// At most so many things are done by one decision over a list: its items,
/// or where each item is several decisions, all of those together. The
/// same guard for a list as [`MOST_DECIDED`] is for a run: far more than a
/// board, a column or an issue holds (a column of 1,000 cards is a
/// hundredth of it), and what an answer of a runaway behaviour would come
/// to long before its memory ran out.
pub const MOST_EACH: usize = 100_000;
/// A run taken up this many times with an asking in hand is not asked
/// again but failed: a behaviour that takes the daemon down with it
/// cannot loop the factory.
pub const ASKED_AGAIN: u32 = 3;

/// Why an asking failed, as a sentence for the person reading the run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failed(pub String);

impl std::fmt::Display for Failed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Every behaviour, Rust or loaded.
pub trait Behaviour: Send + Sync {
    /// What it says of itself, given once and checked when it is loaded.
    fn meta(&self) -> &Meta;

    /// What is to be done next, for what it is shown. The same view gives
    /// the same answer, whenever and however often it is asked.
    fn next(&self, view: &serde_json::Value) -> Result<serde_json::Value, Failed>;

    /// [`Behaviour::next`], with the fuel the call spent where it is held
    /// to fuel (one loaded, run by the engine); nothing for one of the
    /// program's own. What the runner asks, so that what a call cost is
    /// measured beside how long it took.
    fn next_spending(&self, view: &serde_json::Value) -> (Result<serde_json::Value, Failed>, Option<u64>) {
        (self.next(view), None)
    }
}

/// What the conductor is handed to find a behaviour by its name and,
/// where it is named with one, its version (`Engine::set_behaviours`).
pub trait Behaviours: Send + Sync {
    fn find(&self, name: &str, version: Option<&str>) -> Result<Arc<dyn Behaviour>, String>;

    /// The behaviour `name` for what begins in `project` (none: anywhere):
    /// where no version is said, the project's own of that name first,
    /// then the factory's, then what ships. Where these are not told apart,
    /// as [`Behaviours::find`].
    fn find_for(
        &self,
        project: Option<&str>,
        name: &str,
        version: Option<&str>,
    ) -> Result<Arc<dyn Behaviour>, String> {
        let _ = project;
        self.find(name, version)
    }

    /// Whether `version` of `name` is one somebody loaded (the factory's
    /// own, or a project's), and not what ships with the program or a
    /// package: what a running tree is not moved onto or off by anything
    /// but being applied again by hand.
    fn loaded(&self, name: &str, version: &str) -> bool {
        let _ = (name, version);
        false
    }

    /// Whether what `version` of `name` finds here is the program's own:
    /// neither one somebody loaded, under whatever name, nor one a package
    /// brings. Said of what is found and not of the name, and never unless
    /// it is known: what ships may say what it declares whoever applied it
    /// ([`Meta::says`]).
    fn ships(&self, name: &str, version: &str) -> bool {
        let _ = (name, version);
        false
    }

    /// Whether `version` of `name` is one somebody loaded that is not there
    /// for `who` (decision 0012): kept for projects they do not open, and by
    /// the factory for nobody else. Asked where somebody names a version;
    /// what the factory finds for itself asks nothing of it.
    fn hidden_from(&self, name: &str, version: &str, who: &kernel::Principal) -> bool {
        let _ = (name, version, who);
        false
    }
}

/// What a kept text is loaded as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Script,
    TypeScript,
    Module,
}

/// What loads a kept text as a behaviour (the WebAssembly host implements
/// it; whatever below it needs one is handed it).
pub trait Loads: Send + Sync {
    fn load(&self, kind: Kind, source: &str) -> Result<Arc<dyn Behaviour>, String>;
}

/// How a behaviour is named where a text would be: `name@version`, which
/// is what a cell names to have the behaviour and not a text of the same
/// name, and what an instance of one keeps as its source
/// (`behaviour:name@version`).
pub fn named(name: &str, version: &str) -> String {
    format!("{name}@{version}")
}

/// What an instance of a behaviour keeps as its source.
pub const SOURCE: &str = "behaviour:";

/// The name and version a kept source names, where it names a behaviour.
pub fn of_source(source: &str) -> Option<(&str, &str)> {
    split(source.strip_prefix(SOURCE)?)
}

/// A name and its version, where it is written `name@version`.
pub fn split(named: &str) -> Option<(&str, &str)> {
    let (name, version) = named.rsplit_once('@')?;
    (!name.is_empty() && !version.is_empty()).then_some((name, version))
}

/// The names a cell or a setting that names blueprints says: each of a
/// list, or of one line with commas between, trimmed. Read in one place,
/// so that what is asked of whoever says them is what is begun.
pub fn names_in(value: &serde_json::Value) -> Vec<String> {
    let words = match value {
        serde_json::Value::Null => Vec::new(),
        serde_json::Value::Array(each) => each.iter().map(kernel::text::display).collect(),
        one => kernel::text::display(one).split(',').map(str::to_string).collect(),
    };
    words.into_iter().map(|word| word.trim().to_string()).filter(|word| !word.is_empty()).collect()
}
