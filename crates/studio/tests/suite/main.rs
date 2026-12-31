//! One test binary for the crate; add modules here.

mod added;
mod apart;
mod arranging;
mod attaching;
mod automated;
mod begins;
mod bounded;
mod byplace;
mod cards;
mod caughtup;
mod change;
mod closing;
mod collab;
mod connects;
mod contracts;
mod counted;
mod dated;
mod depends;
mod described;
mod documents;
mod earlier;
mod first;
mod forms;
mod hidden;
mod hiddenrows;
mod hues;
mod inbox;
mod inside;
mod laid;
mod looked;
mod members;
mod models;
mod ordered;
mod ownchannels;
mod pageparts;
mod pages;
mod parts;
mod passed;
mod picked;
#[path = "../../../runs/tests/suite/plan.rs"]
pub mod plan;
mod pressed;
mod projects;
mod putback;
mod queried;
mod records;
mod redeclared;
mod references;
mod retaining;
mod reworded;
mod rows;
mod search;
mod sentviews;
mod shown;
mod shownon;
mod stamped;
mod steered;
mod stepped;
mod stood;
mod stores;
mod synced;
mod takes;
mod trashed;
mod tried;
mod unopened;
mod whereto;
mod whose;
mod windowed;
mod workspaces;

use std::path::PathBuf;
use std::sync::Arc;

use journal::{Db, EventQuery, Journal};
use kernel::{Event, ManualClock, Principal, PrincipalKind};
use studio::Studio;

pub struct Rig {
    pub studio: Studio,
    pub journal: Journal,
    pub clock: ManualClock,
    /// Where new projects are created.
    pub dir: PathBuf,
}

impl Drop for Rig {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Whether the suite is played with every project kept in the factory's
/// own journal (`PROJECT_JOURNALS=one`, `journal::apart`), as a factory
/// from before keeps them. A test of a project's own journal holds
/// nothing then, and is not played: it asks first, and says so.
pub fn one_journal() -> bool {
    let one = journal::apart() == Some(false);
    if one {
        println!("not played: it is of a project's own journal, and the suite is played with one journal");
    }
    one
}

/// Leave to read and write any channel, for what a test here does to
/// the channels its own rig holds.
pub fn own() -> studio::Reader {
    studio::Channels::daemon("a test reads and writes what its own rig holds")
}

pub fn ada() -> Principal {
    Principal {
        kind: PrincipalKind::User,
        id: "ada".into(),
        name: "Ada".into(),
        scopes: vec!["*".into()],
        key: None,
        held_back: Vec::new(),
        opens: kernel::Opens::Every,
    }
}

pub fn agent(name: &str, scopes: &[&str]) -> Principal {
    Principal {
        kind: PrincipalKind::Agent,
        id: name.into(),
        name: name.into(),
        scopes: scopes.iter().map(|scope| scope.to_string()).collect(),
        key: None,
        held_back: Vec::new(),
        opens: kernel::Opens::Every,
    }
}

impl Rig {
    pub async fn new() -> Rig {
        let clock = ManualClock::new();
        let journal = Journal::memory(Arc::new(clock.clone())).await.unwrap();
        Rig::on(journal, clock).await
    }

    /// The same, with each project's journal its own, as a daemon keeps
    /// them. A test of that asks [`one_journal`] first.
    pub async fn with_journals_apart() -> Rig {
        let clock = ManualClock::new();
        let journal = Journal::memory(Arc::new(clock.clone())).await.unwrap();
        journal.keeps_projects_in_memory().await.unwrap();
        Rig::on(journal, clock).await
    }

    async fn on(journal: Journal, clock: ManualClock) -> Rig {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("studio-{}", &kernel::id::secret()[..12]));
        std::fs::create_dir_all(&dir).unwrap();
        let studio = Studio::open(
            journal.clone(),
            Db::memory().unwrap(),
            dir.join("projects"),
            dir.join("attachments"),
        )
        .await
        .unwrap();
        Rig { studio, journal, clock, dir }
    }

    /// A project with a board of the usual columns, kept where `store`
    /// says: what applying `std/board` to it makes.
    pub async fn board_in(&self, project: &str, store: studio::Store) {
        if self.studio.projects.dir_of(&kernel::text::slug(project)).is_none() {
            self.studio.projects.create(project, None, &ada()).await.unwrap();
        }
        let columns = studio::board::DEFAULT_COLUMNS.iter().map(|column| column.to_string()).collect();
        self.studio.board.make(&kernel::text::slug(project), columns, store, None, &ada()).await.unwrap();
    }

    pub async fn board(&self, project: &str) {
        self.board_in(project, studio::Store::Local).await;
    }

    pub async fn events(&self, topics: &str) -> Vec<Event> {
        let query = EventQuery { topics: topics.to_string(), limit: 10_000, ..Default::default() };
        self.journal.read(query).await.unwrap()
    }

    pub async fn topics(&self, topics: &str) -> Vec<String> {
        self.events(topics).await.into_iter().map(|event| event.topic).collect()
    }
}
