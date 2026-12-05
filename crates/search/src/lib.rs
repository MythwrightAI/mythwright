//! Search across everything the factory knows: files, behaviours,
//! messages, cards, every table's rows, the topics and what was said on
//! them, the documents of every library and whatever a blueprint puts in
//! of its own, in an index; and projects, channels, people, agents and
//! runs by what they are called ([`named`]). All of it on this machine,
//! in a database of its own: nothing is sent anywhere to be searched.
//!
//! **Made of parts that can be swapped and added to.**
//!
//! - *The index* is what keeps entries and finds them ([`index::Index`]:
//!   put, drop, find with filters and a limit, the words it holds, how
//!   it splits them, clear). The one that ships is SQLite's FTS5
//!   ([`fts`]); the setting `index` chooses one of those offered
//!   ([`Search::offer_index`]), and the search's suite runs the same
//!   cases against FTS5 and an index kept in memory.
//! - *Sources* are where what is indexed comes from, one for each kind of
//!   thing ([`sources::Source`]): what events each hears, what it holds,
//!   who may read what is found of it. Five are this crate's (files and
//!   documents, messages, cards, rows and topics, and what blueprints put
//!   in through `search.put`); another is added with [`Search::add_source`].
//! - *What is asked* is read from what was typed by one pure function
//!   ([`query::read`]): words, the last a beginning, phrases, words left
//!   out and filters (`kind:`, `project:`, `by:`, `label:`, `before:`,
//!   `after:`, `field:value`).
//! - *Ranking* ([`ranked`]) and everything else that could be a choice
//!   (how words are split, weights, what changed lately counts, typos,
//!   how far it reads for a narrow reader) are settings with defaults
//!   ([`tuning::Tuning`]), kept as a row of the factory's journal.
//! - *A word typed wrong* that finds nothing is tried as the index's word
//!   nearest it ([`near`]), and the answer says what was searched instead.
//!
//! **Where search by meaning would go.** An index that keeps a vector of
//! what each entry says (made on this machine) is a second
//! [`index::Index`], kept beside the words one and fed by the same
//! sources: [`Search`] would hold both, ask each, and blend what they find
//! in [`ranked`] (by rank, each weighed by a setting), before the reader
//! is asked what they may read. Nothing of it is built.
//!
//! The index lives in its own database file with its own thread. That is the
//! whole answer to "indexing must not block anyone": whatever the indexer is
//! doing, a write to the journal or a request from the client never waits
//! behind it. It is kept current from events, not by rescanning; a full
//! pass runs at start-up to pick up what changed while the daemon was
//! down, skipping anything whose stamp has not changed, saying how far it
//! has got as it goes ([`indexing`]).
//!
//! It came out of `studio` whole when that crate was at its ceiling, and
//! is offered there under the names it always had (`studio::search`,
//! `studio::Search`). What it reads of the projects' files and of the
//! board, which are the studio's and stand above it, it asks back of
//! whoever opens it ([`Indexed`], which `studio` answers) as plain values;
//! the channels are `talk`'s, below it. What it reads of tables it asks of
//! whoever keeps them ([`Rows`], which the node answers).

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, RwLock};

use journal::{Db, Journal};
use kernel::walked::Entry as Walked;
use kernel::{Principal, Result};
use serde::Serialize;
use serde_json::{Map, Value, json};

use talk::Channels;

pub mod actions;
mod cards;
pub mod events;
mod files;
pub mod finding;
pub mod fts;
pub mod index;
mod indexing;
pub mod named;
pub mod near;
pub mod own;
pub mod query;
pub mod ranked;
pub mod rows;
mod said;
pub mod sources;
pub mod tuning;

pub use finding::{Finding, Seeking};
pub use index::{Asking, Entry, Filters, Found, Gone, Index, Word};
pub use named::{Named, found};
pub use rows::{Library, Reply, Row, Rows};
pub use sources::{Changes, Pending, Source};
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
    /// ([`Named`]): `project`, `channel`, `person`, `agent` or `run`.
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

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Progress {
    /// `idle`, `scanning` or `indexing`.
    pub phase: &'static str,
    pub done: usize,
    pub total: usize,
    /// Documents in the index.
    pub docs: usize,
}

/// What is asked of whoever keeps something the index reads, and of an index.
pub type Asked<'a, T> = Pin<Box<dyn Future<Output = Result<T>> + Send + 'a>>;

/// A card as the index takes it in.
#[derive(Clone, Debug, Default)]
pub struct Card {
    /// `<project>-<number>`.
    pub id: String,
    pub project: String,
    pub title: String,
    /// The column it is in.
    pub status: String,
    pub body: String,
    pub labels: Vec<String>,
    /// Who has it, as an actor.
    pub assignee: Option<String>,
    /// The day it is wanted by.
    pub due: Option<String>,
    /// Who made it, as an actor.
    pub created_by: String,
    /// When it was last changed: what tells the index it is to be read again.
    pub updated: i64,
}

/// What the index reads of the projects and of the board, asked back of
/// whoever opens it, which keeps both (`studio`).
pub trait Indexed: Send + Sync {
    /// Every project there is, by its id.
    fn projects(&self) -> Asked<'_, Vec<String>>;
    /// The files of a project, its folder's and its own behaviours where
    /// the factory keeps them, each by its path with when it was last
    /// changed and how large it is.
    fn files<'a>(&'a self, project: &'a str) -> Asked<'a, BTreeMap<String, (i64, u64)>>;
    /// A file of a project as text.
    fn read<'a>(&'a self, project: &'a str, path: &'a str) -> Asked<'a, String>;
    /// What a file of a project is as it stands.
    fn stat<'a>(&'a self, project: &'a str, path: &'a str) -> Asked<'a, Walked>;
    /// Every card of every board.
    fn cards(&self) -> Asked<'_, Vec<Card>>;
    /// One card, by its id.
    fn card<'a>(&'a self, id: &'a str) -> Asked<'a, Card>;
    /// Whether `who` may read the file or folder at `path` of `project`:
    /// not where a table keeps it private from them.
    fn may_read_path<'a>(
        &'a self,
        project: &'a str,
        path: &'a str,
        who: &'a Principal,
    ) -> Pin<Box<dyn Future<Output = bool> + Send + 'a>>;
}

/// What every source of this crate reads from: the journal, the channels,
/// the studio and the tables.
pub(crate) struct Kept {
    pub(crate) journal: Journal,
    pub(crate) channels: Channels,
    pub(crate) studio: Arc<dyn Indexed>,
    /// What reads the tables, where the node has said what does.
    pub(crate) rows: Mutex<Option<Arc<dyn Rows>>>,
    /// The libraries as they were last read: which files are documents.
    pub(crate) libraries: Mutex<Vec<Library>>,
}

impl Kept {
    pub(crate) fn rows(&self) -> Option<Arc<dyn Rows>> {
        self.rows.lock().expect("search lock").clone()
    }
}

#[derive(Clone)]
pub struct Search {
    db: Db,
    kept: Arc<Kept>,
    index: Arc<RwLock<Arc<dyn Index>>>,
    indexes: Arc<Mutex<index::Indexes>>,
    sources: Arc<RwLock<Vec<Arc<dyn Source>>>>,
    /// The settings as they are kept (what was said of each, where
    /// anything was), and as they are read.
    tuned: Arc<RwLock<(Map<String, Value>, Tuning)>>,
    progress: Arc<Mutex<Progress>>,
}

/// Where the settings are kept, in the factory's journal's small durable state.
const SETTINGS: (&str, &str) = ("search", "settings");

impl Search {
    pub async fn open(
        db: Db,
        journal: Journal,
        channels: Channels,
        studio: Arc<dyn Indexed>,
    ) -> Result<Search> {
        let kept = Arc::new(Kept {
            journal: journal.clone(),
            channels,
            studio,
            rows: Mutex::default(),
            libraries: Mutex::default(),
        });
        let mut indexes = index::Indexes::default();
        let fts: index::Making = Arc::new(|db| Box::pin(fts::Fts::open(db)));
        indexes.makers.insert(fts::NAME.to_string(), fts.clone());
        // What a factory said of its search, as far as it is what this
        // program reads: anything it cannot is passed over for its default.
        let said = journal.kv_get(SETTINGS.0, SETTINGS.1).await?.and_then(|said| said.as_object().cloned());
        let said = said.unwrap_or_default();
        let tuning = Tuning::read(&said).unwrap_or_default();
        // The words index is always made, so that the search's own tables
        // are what this program reads whichever index is chosen.
        let index = fts(db.clone()).await?;
        let index = match indexes.makers.get(&tuning.index) {
            Some(making) if tuning.index != fts::NAME => making(db.clone()).await?,
            _ => index,
        };
        index.analyse(tuning.analysis.clone()).await?;
        let docs = index.count().await?;
        let progress = Progress { phase: "idle", docs, ..Progress::default() };
        let sources: Vec<Arc<dyn Source>> = vec![
            Arc::new(files::Files { kept: kept.clone() }),
            Arc::new(said::Said { kept: kept.clone() }),
            Arc::new(cards::Cards { kept: kept.clone() }),
            Arc::new(own::Own { kept: kept.clone() }),
        ];
        Ok(Search {
            db,
            kept,
            index: Arc::new(RwLock::new(index)),
            indexes: Arc::new(Mutex::new(indexes)),
            sources: Arc::new(RwLock::new(sources)),
            tuned: Arc::new(RwLock::new((said, tuning))),
            progress: Arc::new(Mutex::new(progress)),
        })
    }

    /// Says what reads the tables for the index, before it is started:
    /// until then it holds no rows and no file as a document.
    pub fn rows_with(&self, rows: Arc<dyn Rows>) {
        *self.kept.rows.lock().expect("search lock") = Some(rows);
        self.add_source(Arc::new(rows::Tables { kept: self.kept.clone() }));
    }

    /// Adds a source of things to be found, before the index is started.
    pub fn add_source(&self, source: Arc<dyn Source>) {
        self.sources.write().expect("search lock").push(source);
    }

    /// Every source, in the order they were added.
    pub fn sources(&self) -> Vec<Arc<dyn Source>> {
        self.sources.read().expect("search lock").clone()
    }

    /// Offers an index of another kind, taken where the setting `index` names it.
    pub fn offer_index(&self, name: &str, making: index::Making) {
        self.indexes.lock().expect("search lock").makers.insert(name.to_string(), making);
    }

    /// The index kept now.
    pub fn index(&self) -> Arc<dyn Index> {
        self.index.read().expect("search lock").clone()
    }

    /// The settings as they are now.
    pub fn tuning(&self) -> Tuning {
        self.tuned.read().expect("search lock").1.clone()
    }

    pub(crate) fn journal(&self) -> &Journal {
        &self.kept.journal
    }

    /// Changes the settings (each by its name; one given nothing goes back
    /// to its default), as `by`: checked, kept and said (`search.tuned`) in
    /// one write, and in effect from then on. Another index chosen is made
    /// and everything read into it again, in the background; another way
    /// of splitting has the index split all it holds again.
    pub async fn tune(&self, changes: Map<String, Value>, by: &Principal) -> Result<Tuning> {
        let kept = self.tuned.read().expect("search lock").0.clone();
        let now = tuning::changed(&kept, &changes).map_err(kernel::Error::invalid)?;
        let tuning = Tuning::read(&now).map_err(kernel::Error::invalid)?;
        if !self.indexes.lock().expect("search lock").makers.contains_key(&tuning.index) {
            let offered = self.indexes.lock().expect("search lock").names().join("`, `");
            return Err(kernel::Error::invalid(format!(
                "there is no index called `{}` here: there is `{offered}`",
                tuning.index
            )));
        }
        let was = self.tuning();
        let (value, source) = (Value::Object(now.clone()).to_string(), kernel::Source::actor(by.actor()));
        let data = json!({ "changed": changes, "by": by.actor() });
        self.journal()
            .write(move |writing| {
                writing.transaction().execute(
                    "INSERT INTO kv (namespace, key, value) VALUES (?1, ?2, ?3)
                     ON CONFLICT (namespace, key) DO UPDATE SET value = excluded.value",
                    rusqlite::params![SETTINGS.0, SETTINGS.1, value],
                )?;
                writing.say("search.tuned", source, data)
            })
            .await?;
        *self.tuned.write().expect("search lock") = (now, tuning.clone());
        if tuning.index != was.index {
            let making = self.indexes.lock().expect("search lock").makers.get(&tuning.index).cloned();
            if let Some(making) = making {
                let index = making(self.db.clone()).await?;
                index.analyse(tuning.analysis.clone()).await?;
                *self.index.write().expect("search lock") = index;
                let search = self.clone();
                tokio::spawn(async move { search.reindex().await });
            }
        } else if tuning.analysis != was.analysis {
            self.index().analyse(tuning.analysis.clone()).await?;
        }
        Ok(tuning)
    }

    pub fn progress(&self) -> Progress {
        self.progress.lock().expect("search lock").clone()
    }

    /// How the index stands, with a fresh count of what is in it: documents
    /// are added as things happen, not only by a full pass.
    pub async fn status(&self) -> Progress {
        let mut progress = self.progress();
        if let Ok(docs) = self.index().count().await {
            progress.docs = docs;
        }
        progress
    }

    /// How the index stands as `who` is told it. Its counts take in
    /// everything there is, whoever may read it, and move as something is
    /// written where `who` may not look (a kept channel they are not in),
    /// so they are said only to whoever manages the factory; anybody else
    /// is told the phase alone, which is what says the index is still being
    /// built. A count of what `who` may read would ask every entry of the
    /// index whether they may, at every search (card 781).
    pub async fn status_to(&self, who: &Principal) -> Value {
        let progress = self.status().await;
        match who.can("admin") {
            true => json!(progress),
            false => json!({ "phase": progress.phase }),
        }
    }
}
