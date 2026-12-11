//! Search's engine: what keeps entries and finds them, with nothing of the
//! factory in it. The factory's search (`search`) feeds it and asks it;
//! this crate is everything between an entry put in and a hit handed back.
//!
//! - *The index* ([`index::Index`]): put, take out, find with filters and
//!   a limit, the words it holds, how it splits them, clear; with what it
//!   takes in ([`index::Entry`]) and is asked ([`index::Asking`]). The one
//!   that ships is SQLite's FTS5 ([`fts`]): its tables, and each thing
//!   asked of it as a function of a connection, which the factory runs on
//!   its database's thread and [`held::Held`] runs on a connection of its
//!   own.
//! - *What is asked* ([`query::read`]): what was typed, read as words,
//!   phrases, words left out and filters.
//! - *Ranking* ([`ranked`]) as the settings ([`tuning::Tuning`]) say.
//! - *A word typed wrong* ([`near`]), tried as the index's word nearest it.
//! - *Finding* ([`finding::find`]): all of it put together, a page of the
//!   index at a time, each held to what whoever asks may read (which the
//!   one who asks answers, [`finding::Reader`]).
//! - *What is found by its name* ([`named`]): ranked against what was typed.
//!
//! It depends on `kernel` (how long `7d` is, how far two words are, where
//! a heading is) and on nothing else of the workspace, so that it is
//! driven from a test with entries put in and queries asked in
//! milliseconds, no daemon and no journal; and so that another engine can
//! be raced behind the same interface.

use std::future::Future;
use std::pin::Pin;

use serde::Serialize;
use serde_json::Value;

pub mod finding;
pub mod fts;
pub mod held;
pub mod index;
pub mod named;
pub mod near;
pub mod query;
pub mod ranked;
pub mod tuning;

pub use finding::{Finding, Reader, Seeking};
pub use index::{Asking, Entry, Filters, Found, Gone, Index, Unread, Word};
pub use named::{Named, found};
pub use tuning::Tuning;

/// Marks the start and end of a matched word in a snippet. Private-use
/// characters, so they cannot collide with anything in the text; the client
/// turns them into highlights.
pub const MARK_START: char = '\u{e000}';
pub const MARK_END: char = '\u{e001}';

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Hit {
    /// `file:<project>/<path>`, `msg:<channel>/<id>`, `item:<id>`,
    /// `row:<id>` (and `row:<id>/r<seq>` for something said on a topic),
    /// `own:<project>/<kind>/<id>`, or what a thing found by its name is
    /// known by.
    pub reference: String,
    /// `file`, `message`, `card`, `document`, `record`, `topic`, a kind
    /// a blueprint put in of its own, or of what is found by its name
    /// ([`named::Named`]): `project`, `channel`, `person`, `agent` or `run`.
    pub kind: String,
    pub project: Option<String>,
    pub title: String,
    /// A passage with the matched words between [`MARK_START`] and [`MARK_END`].
    pub snippet: String,
    /// Where it is, in words, where that says more than its project: a
    /// row's table, a page's wiki, a document's library and folders.
    pub place: Option<String>,
    /// What the client needs to open it: `{path}` (of a document with the
    /// `line` of the heading nearest what matched), `{channel, id}`, `{id}`,
    /// or of a row `{id, at, table}` (and `reply` of something said on a
    /// topic, by the number it was said at); of what a blueprint put in,
    /// what it said with its `id` and `kind`.
    pub link: Value,
}

/// What is asked of whoever keeps something the index reads, and of an index.
pub type Asked<'a, T> = Pin<Box<dyn Future<Output = kernel::Result<T>> + Send + 'a>>;
