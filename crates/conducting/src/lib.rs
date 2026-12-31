//! The conductors: what looks after what is applied at the top of each
//! project, and of nobody's, as processes of their own (`std/conductor`,
//! decided in `behaviours::conducts`).
//!
//! - [`answer`]: the answer the runner asks who looks after what it
//!   makes, and what is kept for the conductors alone (their key, their
//!   blueprint).
//! - [`actions`]: what a conductor does, which only an installed one may.
//! - [`take_up`]: what a start takes up, last before the door opens.
//! - [`greeted`]: the factory's conductor's own channel, and what it says
//!   there once ever.
//! - [`offered`]: what a conductor's message offers to begin, and taking it.
//! - [`kept`]: the process each starts that keeps its place's runs
//!   (`std/runs-kept`), and the packing only that process may ask.
//! - [`ready`]: what checks a card that went past a gate of its project
//!   (`std/ready`, or what a gate's row names), applied by its conductor.
//! - [`deleting`]: the deleting, through the Trash, that it asks after
//!   packing, and only it.
//! - [`owners`]: what the factory says to its owner by itself, and the
//!   lists an update leaves them, each told of once.
//! - [`stopped`]: the first of those: what names another project's version
//!   of a blueprint, and stops.
//! - [`unplaced`]: the second: the services outside that are of no project.
//! - [`routes`]: what is read of them.
//!
//! A conductor runs as a `Bot` of its own (`kernel::Principal::conductor`),
//! holding only running and reading blueprints and reading projects, so
//! nothing it begins can change anything; being looked after changes no
//! process's own authority.

pub mod actions;
pub mod answer;
pub mod deleting;
pub mod events;
mod fleets;
pub mod greeted;
pub mod kept;
pub mod offered;
pub mod owners;
pub mod quieting;
pub mod ready;
pub mod routes;
pub mod stopped;
pub mod stopping;
pub mod take_up;
pub mod told;
pub mod unplaced;
pub mod unsaid;

use std::sync::{Arc, Mutex, OnceLock};

use answer::Answer;
use runner::Registry;

/// What the conductors' actions and routes share: the answer, the
/// projects there are, and the channels each project's conductor speaks in.
#[derive(Clone)]
pub struct Conducting {
    pub answer: Arc<Answer>,
    pub(crate) projects: projects::Projects,
    /// The project's settings, how long its runs are kept among them, and the owner's zone.
    pub(crate) studio: studio::Studio,
    pub(crate) channels: talk::Channels,
    /// Who is in the factory: whoever applied what failed, and its owner.
    pub(crate) identity: people::Identity,
    /// When conductors first ran here: what failed with nothing looking
    /// after it before then is never read (`take_up::SINCE`).
    pub(crate) since: Arc<OnceLock<i64>>,
    /// Whether the factory was new when conductors first ran here
    /// (`take_up::BORN`), which says whether it is greeted or given a note.
    pub(crate) born: Arc<OnceLock<String>>,
    /// The factory's conductor's own channel, once it is made ([`greeted`]).
    pub(crate) own: Arc<OnceLock<String>>,
    /// The factory's journal: what is kept once ever, and what is said of an offer taken.
    pub(crate) journal: journal::Journal,
    /// The version every conductor is applied at, where it is not the
    /// newest: for racing one version against the one before.
    pub(crate) version: Arc<OnceLock<String>>,
    /// The version of `std/runs-kept` each project's conductor applies,
    /// where it is not the newest: for racing one against the one before.
    pub(crate) kept_at: Arc<OnceLock<String>>,
    /// Whether the factory's conductor has a channel of its own ([`greeted`]).
    pub(crate) greeting: Arc<OnceLock<()>>,
    /// Where a test holds the factory's conductor, once, as it has read
    /// what it owes ([`Conducting::holds_once`]).
    pub(crate) held: Arc<Mutex<Option<(kernel::Cancel, kernel::Cancel)>>>,
    /// Said once a start has taken up what the factory's conductor reads of
    /// what it owes saying once ever: whether the factory was new, and its
    /// own channel (`take_up`). A run of it taken up as the daemon starts,
    /// before that, waits for it to read that alone (card 953): read sooner,
    /// it owed no greeting, and the start's own `system.started` came before
    /// it listened. What else it owes is read at once, as it always was.
    pub(crate) taken: kernel::Cancel,
}

impl Conducting {
    pub fn new(journal: journal::Journal, studio: &studio::Studio) -> Conducting {
        let (projects, channels, identity) =
            (studio.projects.clone(), studio.channels.clone(), studio.identity.clone());
        let (answer, since) = (Arc::new(Answer::default()), Arc::default());
        let (born, own) = (Arc::default(), Arc::default());
        let (version, greeting) = (Arc::default(), Arc::default());
        let (held, taken) = (Arc::default(), kernel::Cancel::new());
        Conducting {
            answer,
            projects,
            studio: studio.clone(),
            channels,
            identity,
            since,
            born,
            own,
            journal,
            version,
            kept_at: Arc::default(),
            greeting,
            held,
            taken,
        }
    }

    /// Holds the factory's conductor the first time it has read what it
    /// owes (`process.owed`): `reached` is cancelled there, and it goes on
    /// once `go` is. For a factory that is its own test, which makes
    /// something between that reading and the conductor listening. Never
    /// said for a factory that is run.
    pub fn holds_once(&self, reached: kernel::Cancel, go: kernel::Cancel) {
        *self.held.lock().expect("held lock") = Some((reached, go));
    }

    /// Has the factory's conductor make a channel of its own as a start
    /// takes it up, and say there once what it offers: said by every
    /// program that runs a factory, and by no test's own node.
    pub fn greets(&self) {
        let _ = self.greeting.set(());
    }

    /// Has every conductor applied from here at `version` of `std/conductor`,
    /// and not the newest: said once, for a factory that races one version
    /// against the one before it.
    pub fn at(&self, version: &str) {
        let _ = self.version.set(version.to_string());
    }

    /// Has each project's conductor apply `std/runs-kept` at `version`, and
    /// not the newest: said once, for a factory that races one version
    /// against the one before it (`api`'s suite, `runskeptraced.rs`).
    pub fn keeps_at(&self, version: &str) {
        let _ = self.kept_at.set(version.to_string());
    }

    /// What a conductor is applied as: `std/conductor`, at the version said
    /// where one was ([`Conducting::at`]).
    pub(crate) fn blueprint(&self) -> String {
        match self.version.get() {
            Some(version) => format!("{}@{version}", behaviours::conducts::NAME),
            None => behaviours::conducts::NAME.to_string(),
        }
    }

    /// Whether `project` is there: not in the Trash, and not deleted.
    pub(crate) async fn there(&self, project: &str) -> bool {
        self.projects.get(project).await.is_ok()
    }

    /// Tells the factory's bot what each project is called, which each
    /// project's conductor is named after: before anything is taken up,
    /// so that what is said as a start takes work up says it so.
    pub async fn named(&self) -> kernel::Result<()> {
        for project in self.projects.list().await? {
            self.channels.speaker.project_called(&project.id, Some(&project.name));
        }
        Ok(())
    }
}

/// What this crate says, and the actions it adds.
pub fn register(registry: &mut Registry, conducting: &Conducting) {
    registry.emits(events::events());
    actions::register(registry, conducting);
    stopping::register(registry);
    quieting::register(registry);
    kept::register(registry, conducting);
    ready::register(registry, conducting);
    fleets::register(registry, conducting);
    deleting::register(registry, conducting);
    deleting::register_expire(registry, conducting);
    told::register(registry, conducting);
    unsaid::register(registry, conducting);
}
