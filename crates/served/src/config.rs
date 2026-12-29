//! How a node is told to start (`api::Node::start`): where it keeps its
//! data, where it listens, what it is to run and what it is for when it
//! is its own test.
//!
//! It came out of `api` when that was at its ceiling. Its users are the
//! node and the command line that starts one, which offer and use it as
//! `api::Config`, as it always was.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use folders::snapshot;
use kernel::Clock;

use crate::resuming;

#[derive(Clone)]
pub struct Config {
    /// Everything this node keeps lives under here.
    pub data_dir: PathBuf,
    /// Where new projects are created. Defaults to `<data_dir>/projects`.
    pub projects_dir: Option<PathBuf>,
    /// The address to listen on. Port `0` picks a free one.
    pub listen: SocketAddr,
    /// This device's name. Defaults to its host name.
    pub device: Option<String>,
    /// The client's files, when they are not beside the binary.
    pub ui_dir: Option<PathBuf>,
    /// A folder of packages that can be installed from here by
    /// name; in a development checkout, the repository's own.
    pub packages_dir: Option<PathBuf>,
    /// The adapter new agents get. Left unset, that is the first installed
    /// extension whose program is here, else the built-in assistant.
    pub default_adapter: Option<String>,
    /// Other agent programs, as `(name, command line)`: anything that reads
    /// a prompt on standard input and prints a reply can be an agent.
    pub adapters: Vec<(String, Vec<String>)>,
    /// What whoever started the daemon has to say about why, kept with its
    /// start in the journal. A person at a terminal has nothing to say; a
    /// window that found no daemon and started one does.
    pub note: Option<String>,
    /// Whether every step writes down what it was handed, at the head of
    /// its log: for a factory to one side that somebody plays a behaviour
    /// in to see what its steps are given.
    pub handed: bool,
    /// What every page says across its top in place of what it would
    /// (`folders::across`), said as it was started and kept from then on.
    pub banner: Option<String>,
    /// Whether something keeps this daemon running that starts it again
    /// when it ends saying it is to come back (`up`, which says so as it
    /// starts it): what a step that has the factory started again asks
    /// (`factory.restart`).
    pub kept: bool,
    /// The clock to run on; a manual one in tests.
    pub clock: Option<Arc<dyn Clock>>,
    /// What this factory's profile is called (`prod`, `dev1`). The
    /// data folder keeps the first one it is given and refuses another;
    /// left unset, the factory is whatever its data folder says, which for
    /// a folder that was never given one is nothing.
    pub profile: Option<String>,
    /// For a factory with a profile: listen where its data folder says
    /// it last did, or on a free port of this device the first time, and
    /// not on `listen`. A named factory then has the same address every
    /// time without being told it, and never lands on another's.
    pub keep_address: bool,
    /// The file that lists the factories on this device, by which they are
    /// found by name and kept out of each other's directories. Left unset,
    /// this factory is in no list and asks none.
    pub registry: Option<PathBuf>,
    /// A snapshot of another factory to start this one from: a folder that
    /// factory wrote a copy of itself to. Only for a factory that does not
    /// exist yet, and that has a profile of its own; see `arrival`.
    pub from: Option<PathBuf>,
    /// Said by whoever started it once it is asked to stop (a terminal's
    /// signal). Heard while a copy is put in place (`from`), which then
    /// stops where it is (`served::arriving`); a start past that goes on
    /// to its end, and is stopped as any running daemon is.
    pub asked_to_stop: Arc<std::sync::atomic::AtomicBool>,
    /// How walls are held on this device: by the system's own program,
    /// if left unset. A factory told to hold none starts every agent's
    /// program seeing the device as whoever runs the daemon does.
    pub walls: Option<hosting::Walls>,
    /// Whether the factory runs programs on its own machine
    /// (`hosting::elsewhere`): unset, what its data folder kept of the last
    /// start that said, and otherwise here.
    pub runs: Option<hosting::Runs>,
    /// The factory is its own test: its program is a test's, and cannot
    /// be started again as the wrapper of a program the factory starts.
    /// A thread of the test's process then stands in for the wrapper
    /// (`hosting::wrapped::Wraps::Here`). A factory inside a program that
    /// is not its own which does not say this starts nothing, and says
    /// so at once. Never said for a factory that is run.
    pub stands_between: bool,
    /// Where the order in which events are written is written down,
    /// whichever journal keeps each (`journal::Order`): for a factory
    /// that is its own test, whose test has to tell what came after
    /// what across its journals. Never said for a factory that is run.
    pub order: Option<Arc<journal::Order>>,
    /// What is told, and waited for, as each project's journal is about
    /// to be written into a snapshot of this factory
    /// (`snapshot::Copying`): for a factory that is its own test, whose
    /// test holds a copy there while the factory goes on writing. Never
    /// said for a factory that is run.
    pub copying: Option<snapshot::Copying>,
    /// Whether what is owed of comments removed is done as it comes
    /// (`served::removed`): not for a factory that is its own test, whose
    /// test does it itself and stops it where it wants.
    pub removes: bool,
    /// Whether what its databases write is waited for on the disk
    /// (`journal::disk`): nowhere, for a factory that is its own test,
    /// which no loss of power is meant to outlive and whose tests are
    /// mostly that waiting otherwise. Never said for a factory that is
    /// run, which always waits.
    pub disk: journal::Disk,
    /// How a database it makes anew is made (`journal::template`): as a
    /// copy of one of its kind made by the same steps, for a factory that
    /// is its own test, one of many its program starts, and heard only
    /// where it does not wait for the disk either. Never said for a
    /// factory that is run, whose databases are made by their steps.
    pub made: journal::Made,
    /// How hard what is kept of a password is made to guess from
    /// (`people::Hashing`): the least the hash takes, for a factory that
    /// is its own test, whose passwords stand against nobody and which
    /// registers its owner as each test begins. Never said for a factory
    /// that is run, which hashes as hard as the hash makes it.
    pub hashing: people::Hashing,
    /// The home of whoever runs the daemon, where it is not the one
    /// their profile says: for a factory that is its own test and
    /// holds walls, whose agents' packages say what their programs keep
    /// there. Never said for a factory that is run.
    pub user_home: Option<PathBuf>,
    /// Whether the factory makes its owner as it first starts, before it
    /// answers anybody (`people::opened`): said by every program that runs
    /// one. Unsaid, a factory with no owner is given one by whoever first
    /// registers from this machine, which is how a test's own node is.
    pub makes_owner: bool,
    /// Whether the files a new project is started with are its first
    /// commit (`projects::first`): said by every program that runs one.
    /// Unsaid, a project the factory makes is a repository with no commit,
    /// which is how a test's own node is: its tests make what a
    /// repository holds themselves, and who git commits as there is
    /// whoever runs them.
    pub commits_first: bool,
    /// Whether a new factory is given its workspace of its own parts, and
    /// one from before offered it (`shaped`): said by every program that
    /// runs one unless told not to. Unsaid, nothing is given or offered,
    /// which is how a test's own node is.
    pub gives_workspace: bool,
    /// A start held as it is about to take up what it was doing, already
    /// answering (`resuming::Held`): for a test that asks it things
    /// meanwhile. Never said for a factory that is run.
    pub held: Option<Arc<resuming::Held>>,
    /// A start from a copy held while the copy is put in place, already
    /// answering (`served::arriving`): for a test. Never said for a
    /// factory that is run.
    pub arriving_held: Option<Arc<resuming::Held>>,
    /// How long a way in to a page or a mockup lasts, in milliseconds,
    /// where it is not an hour (`served::ways::LASTS_MS`): said by
    /// whoever starts the factory (`--way-lasts`), to see what a page
    /// left open past its way in does.
    pub way_lasts_ms: Option<i64>,
    /// The most decisions one run makes, where it is not
    /// `behaviour::MOST_DECIDED`: for a factory that is its own test, which
    /// looks at what is done past the limit without making hundreds of
    /// things to get there. Never said for a factory that is run.
    pub most_decided: Option<usize>,
    /// The version of `std/conductor` every conductor is applied at,
    /// where it is not the newest: for a factory that races one version
    /// against the one before it (`api`'s suite, `conductedraced.rs`).
    /// Never said for a factory that is run.
    pub conductor_at: Option<String>,
    /// The version of `std/runs-kept` each project's conductor applies,
    /// where it is not the newest: for a factory that races one version
    /// against the one before (`api`'s suite, `runskeptraced.rs`). Never
    /// said for a factory that is run.
    pub runs_kept_at: Option<String>,
    /// Whether the factory's conductor has a channel of its own, made as
    /// the owner, where it says once what it offers (`conducting::greeted`):
    /// said by every program that runs one. Unsaid, it has none, which is
    /// how a test's own node is, whose channels its tests count.
    pub greets: bool,
    /// The factory's conductor held, the first time it has read what it
    /// owes: the first cancelled there, and it goes on once the second
    /// is (`conducting::Conducting::holds_once`). For a factory that is
    /// its own test, which makes something between that reading and the
    /// conductor listening. Never said for a factory that is run.
    pub conductor_held: Option<(kernel::Cancel, kernel::Cancel)>,
}

impl Config {
    /// Children start in their own working folders. Resolve paths before
    /// handing any on, even when the folder has yet to be made.
    pub fn absolute_paths(&mut self) -> kernel::Result<()> {
        for path in [
            Some(&mut self.data_dir),
            self.projects_dir.as_mut(),
            self.ui_dir.as_mut(),
            self.packages_dir.as_mut(),
            self.registry.as_mut(),
            self.from.as_mut(),
            self.user_home.as_mut(),
        ]
        .into_iter()
        .flatten()
        {
            *path = std::path::absolute(&*path)
                .map_err(|err| kernel::Error::from(err).context(path.display()))?;
        }
        Ok(())
    }

    pub fn new(data_dir: impl Into<PathBuf>) -> Self {
        Self {
            data_dir: data_dir.into(),
            projects_dir: None,
            listen: SocketAddr::from(([127, 0, 0, 1], 7700)),
            device: None,
            ui_dir: None,
            packages_dir: None,
            default_adapter: None,
            adapters: Vec::new(),
            note: None,
            handed: false,
            banner: None,
            kept: false,
            clock: None,
            profile: None,
            keep_address: false,
            registry: None,
            from: None,
            asked_to_stop: Arc::default(),
            walls: None,
            runs: None,
            stands_between: false,
            order: None,
            copying: None,
            removes: true,
            disk: journal::Disk::Waited,
            made: journal::Made::Migrated,
            hashing: people::Hashing::Hard,
            user_home: None,
            makes_owner: false,
            commits_first: false,
            gives_workspace: false,
            held: None,
            arriving_held: None,
            way_lasts_ms: None,
            most_decided: None,
            conductor_at: None,
            runs_kept_at: None,
            greets: false,
            conductor_held: None,
        }
    }
}
