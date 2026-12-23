//! A page's blocks of code, run.
//!
//! A block on a topic's page or in a library's document, written in a
//! language a runner is said for, is run by the daemon as whoever asked:
//! written to a scratch folder of its own, built there where its runner
//! builds, and run, behind a wall that shows the system's programs, the
//! tool and what it says it needs beside it, the scratch folder and a home
//! of its own, and reaches no network (`hosting::wall`), held to a time, a
//! memory and an output limit ([`limited`]). Its last run is kept with the
//! page ([`kept`]) and said (`code.ran`).
//!
//! **Which languages, and with what**, is a package's: the runners its
//! manifest says (`extensions::runners`), one line each. The application
//! names no toolchain. Running blocks is on while a package that says
//! runners is installed, and there is nothing here while none is: no
//! route answers ([`Ran::on`]).
//!
//! **Who is asked what** before a run is [`asked`]: running with no wall,
//! the GPU, and a block of a page somebody else wrote in, each once.
//!
//! **A block's hidden tests** ([`tested`]) are kept beside its page and
//! run after it, as one program; only whoever may change the page reads
//! them ([`Ran::tests`]).

pub mod actions;
pub mod asked;
pub mod blocks;
pub mod events;
mod hidden;
pub mod kept;
pub mod limited;
mod pages;
mod running;
pub mod tested;

use std::path::PathBuf;
use std::sync::Arc;

use extensions::runners::Runners;
use hosting::Hosting;
use journal::Journal;
use kernel::{Error, Principal, Result};
use studio::Studio;
use tokio::sync::{OnceCell, Semaphore};

pub use kept::{Outcome, Row};
pub use running::{Asked, ready, stopped};

/// The runners of the installed package that says them, and its name.
#[derive(Clone, Debug)]
pub struct Runs {
    pub package: String,
    pub runners: Runners,
}

/// What finds the runners of the package installed now, asked each time:
/// packages come and go while the daemon runs.
pub type Finder = Arc<dyn Fn(Option<&str>) -> Result<Option<Runs>> + Send + Sync>;

/// The name the tables kept here are migrated under, with how many steps
/// this build knows of it: what a copy of a factory is held to.
pub const KNOWS: &[(&str, usize)] = &[("code", kept::SCHEMA.len())];

/// The tables kept here, each of which goes into a copy as it is: the last
/// run of each block, kept with its page; how each project keeps them;
/// what each person allowed once, which goes with their account; and the
/// hidden tests of pages' blocks.
pub const TABLES: &[&str] = &["code_runs", "code_allowed", "code_shown", "code_tests"];

/// How many blocks are run at once; one asked for while they run waits.
const AT_ONCE: usize = 4;

/// The keeper of what is run of pages' blocks.
#[derive(Clone)]
pub struct Ran {
    inner: Arc<Inner>,
}

struct Inner {
    journal: Journal,
    studio: Studio,
    topics: topics::Topics,
    hosting: Hosting,
    finder: Finder,
    /// Where each run's scratch folder is made, and taken away after it.
    scratch: PathBuf,
    /// What no wall shows whole: the factory's data, and the home of whoever runs the daemon.
    data: PathBuf,
    home: Option<PathBuf>,
    at_once: Semaphore,
    /// The name of the GPU, asked once of the system where a runner needs one.
    gpu: OnceCell<Option<String>>,
}

impl Ran {
    /// Opens its tables. `scratch` is where a run's folder is made: a
    /// folder of the daemon's that no copy of the factory carries.
    pub async fn open(
        journal: Journal,
        studio: Studio,
        hosting: Hosting,
        finder: Finder,
        scratch: PathBuf,
        data: PathBuf,
    ) -> Result<Ran> {
        journal.db().migrate("code", kept::SCHEMA).await?;
        // A run the daemon was stopped in the middle of left its folder.
        let _ = std::fs::remove_dir_all(&scratch);
        let topics = topics::Topics::new(journal.clone(), studio.clone(), None);
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from)
            .filter(|home| home.is_absolute());
        Ok(Ran {
            inner: Arc::new(Inner {
                journal,
                studio,
                topics,
                hosting,
                finder,
                scratch,
                data,
                home,
                at_once: Semaphore::new(AT_ONCE),
                gpu: OnceCell::new(),
            }),
        })
    }

    /// The runners of the package that says them, while one is installed;
    /// a sentence saying how running blocks is turned on while none is.
    pub fn on(&self) -> Result<Runs> {
        self.on_for(None)
    }

    fn on_for(&self, project: Option<&str>) -> Result<Runs> {
        (self.inner.finder)(project)?.ok_or_else(|| {
            Error::not_found(format!(
                "Running blocks of code is off in this factory. Whoever manages it turns it on in Settings, or \
                 with `{} code on`.",
                brand::CLI
            ))
        })
    }

    /// Refuses unless `by` may run blocks: what using the package's own
    /// actions takes (`extensions:<package>`).
    pub(crate) fn may_run(runs: &Runs, by: &Principal) -> Result<()> {
        by.require(&format!("extensions:{}", runs.package))
    }

    pub fn journal(&self) -> &Journal {
        &self.inner.journal
    }
}

/// What this crate says, among what the factory describes, and the action
/// an agent runs a page's block with, there while running blocks is on.
pub fn register(registry: &mut runner::Registry, ran: &Ran) {
    registry.emits(events::events());
    registry.also(Arc::new(actions::Offered { ran: ran.clone() }));
}
