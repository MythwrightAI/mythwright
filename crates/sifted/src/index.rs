//! What the search asks of an index, and what it hands one: the one seam
//! between what is searched and how words are kept.
//!
//! An index keeps [`Entry`]s by their reference, finds them for an
//! [`Asking`] (words, phrases, words left out, filters, a limit and where
//! to begin), and says which words it holds near a word (for what was
//! typed wrong). Everything else (which things there are, when each is
//! read again, who may read what is found, how the found are ranked
//! against each other and measured) is the search's, and the same for
//! every index.
//!
//! The one that ships is SQLite's FTS5 ([`crate::fts`]), chosen by the
//! factory's setting `index`; another is offered by name (the factory's
//! `Search::offer_index`) and taken when the setting names it, everything
//! it holds read into it again. The search's suite runs the same cases
//! against FTS5 and against a small index kept in memory.

use std::collections::HashMap;

use serde::Serialize;
use serde_json::{Map, Value};

use crate::Asked;

/// Something to be found, as an index takes it in.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Entry {
    /// What it is known by, which its source makes: `file:<project>/<path>`,
    /// `msg:<channel>/<id>`, `item:<id>`, `row:<id>`, `own:<project>/<kind>/<id>`.
    pub reference: String,
    /// Changes when what it says does; one whose stamp is what the index
    /// holds is not read again.
    pub stamp: String,
    pub kind: String,
    pub project: Option<String>,
    pub title: String,
    pub body: String,
    /// What the client needs to open it.
    pub link: Value,
    /// Who wrote it, each way they may be named, in small letters: an
    /// actor (`user:…`, `agent:…`), the part of it after the colon, a
    /// name and the handle it is mentioned by.
    pub by: Vec<String>,
    /// Its labels, in small letters.
    pub labels: Vec<String>,
    /// What else it says that a search may be held to (`status`, `path`, a
    /// row's choices and numbers), by name: each a value, or a list of them.
    pub fields: Map<String, Value>,
    /// When it last changed, in milliseconds since 1970: nought where
    /// nobody knows.
    pub updated: i64,
}

/// What is taken out of an index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gone {
    /// One entry, by its reference.
    One(String),
    /// Every entry whose reference begins so.
    Under(String),
}

/// A word to be found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Word {
    pub text: String,
    /// Whether it may be the beginning of a longer word: the last one
    /// typed, which may not be finished.
    pub prefix: bool,
}

/// What a search is held to, beside its words.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filters {
    /// Any of these kinds; any kind where none.
    pub kinds: Vec<String>,
    /// Of any of these projects; of any where none.
    pub projects: Vec<String>,
    /// Written by any of these, as [`Entry::by`] names them.
    pub by: Vec<String>,
    /// Carrying every one of these labels.
    pub labels: Vec<String>,
    /// Changed at or after this, in milliseconds since 1970.
    pub after: Option<i64>,
    /// Changed before this.
    pub before: Option<i64>,
    /// Each field saying this value (one ending in `*`, beginning with
    /// what comes before it), whatever the case.
    pub fields: Vec<(String, String)>,
}

/// One way words are split for an index to find them.
pub const WORDS: &str = "words";
/// Words split and each brought to its stem (`charging` finds `charge`): English.
pub const STEMS: &str = "stems";
/// Every run of three letters, which finds a part of a word and words
/// written with no spaces between them (Chinese, Japanese, Korean).
pub const PARTS: &str = "parts";
/// Every way an index may be asked to split what it holds.
pub const ANALYSES: &[&str] = &[WORDS, STEMS, PARTS];

/// What an index is asked.
#[derive(Clone, Debug, PartialEq)]
pub struct Asking {
    /// Every one must be there.
    pub words: Vec<Word>,
    /// Every one must be there, as written.
    pub phrases: Vec<String>,
    /// None of these may be there: words, or phrases.
    pub without: Vec<String>,
    pub filters: Filters,
    /// How much a word in what something is called counts against one in
    /// what it says.
    pub title: f64,
    pub body: f64,
    /// Whether parts of words are looked in too, where the index keeps them:
    /// FTS5 looks in them only where the words find fewer than are wanted,
    /// or where what is asked is written with no spaces (card 1302).
    pub parts: bool,
    /// What a match found only among parts of words counts for, against
    /// one found among words.
    pub parts_weight: f64,
    /// How many of those it finds are skipped, best first, and how many
    /// it gives at most.
    pub offset: usize,
    pub limit: usize,
}

impl Asking {
    /// Whether it asks for any word or phrase: one that asks only for
    /// filters lists what they hold, the latest first.
    pub fn has_words(&self) -> bool {
        !self.words.is_empty() || !self.phrases.is_empty()
    }
}

/// Something an index found, with how well it answers.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub hit: crate::Hit,
    /// The higher the better; how it is reached is the index's.
    pub score: f64,
    pub updated: i64,
    /// Of a document or a page of a wiki, all it says: to say which heading what matched is under.
    pub text: Option<String>,
}

/// Something an index found and ranked, its passage and its text not yet
/// read: what [`Index::rank`] gives and [`Index::read`] is handed back. Its
/// hit says everything a reader is asked of and ranking weighs (what it is,
/// whose, where it opens, when it changed); its snippet is empty.
#[derive(Clone, Debug, PartialEq)]
pub struct Unread {
    pub found: Found,
    /// How the index is to read it, in the index's own words: for FTS5,
    /// which of its indexes matched it, or that what it says is read for a
    /// passage.
    pub from: &'static str,
}

/// An index: what keeps entries and finds them.
///
/// A second index of another kind (one that finds by meaning, from
/// vectors made of what each entry says) meets this too: its `find`
/// gives its nearest with a score, and the search blends what each
/// finds where it ranks ([`crate::ranked`]).
pub trait Index: Send + Sync {
    /// What it is called, as the setting `index` names it.
    fn name(&self) -> &'static str;
    /// Puts entries in, each in place of what had its reference; one
    /// that says what the index holds of it already is left as it is but
    /// for its stamp.
    fn put(&self, entries: Vec<Entry>) -> Asked<'_, ()>;
    /// Takes entries out.
    fn take_out(&self, gone: Vec<Gone>) -> Asked<'_, ()>;
    /// What answers `asking`, the best first.
    fn find(&self, asking: Asking) -> Asked<'_, Vec<Found>>;
    /// What answers `asking`, the best first, as [`Index::find`] finds it
    /// but with no passage and no text read: what is ranked and held to
    /// what a reader may read first, so that only what is kept is read
    /// ([`Index::read`]). An index that has nothing cheaper finds.
    fn rank(&self, asking: Asking) -> Asked<'_, Vec<Unread>> {
        let finding = self.find(asking);
        Box::pin(
            async move { Ok(finding.await?.into_iter().map(|found| Unread { found, from: "" }).collect()) },
        )
    }
    /// Of `unread`, what [`Index::rank`] gave for `asking`, each with its
    /// passage and text read, in the order given: what [`Index::find`]
    /// would have said of it. One taken out of the index between the two
    /// is left out.
    fn read(&self, _asking: Asking, unread: Vec<Unread>) -> Asked<'_, Vec<Found>> {
        Box::pin(std::future::ready(Ok(unread.into_iter().map(|one| one.found).collect())))
    }
    /// Every reference it holds, with its stamp.
    fn stamps(&self) -> Asked<'_, HashMap<String, String>>;
    /// How many entries it holds.
    fn count(&self) -> Asked<'_, usize>;
    /// The words it holds that begin with `first`, each with how many
    /// entries say it: for a word typed wrong to be tried as one of them.
    /// At most `most`.
    fn words_from(&self, first: char, most: usize) -> Asked<'_, Vec<(String, u64)>>;
    /// Splits what it holds in these ways from now on ([`ANALYSES`]),
    /// reading everything it holds again where that changes.
    fn analyse(&self, analysis: Vec<String>) -> Asked<'_, ()>;
    /// Forgets everything it holds.
    fn clear(&self) -> Asked<'_, ()>;
}
