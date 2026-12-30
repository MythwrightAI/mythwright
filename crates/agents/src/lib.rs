//! Agent slots.
//!
//! A slot is the place an agent lives in the fleet: its name, the project it
//! works in, the channels it listens to, what it may do, and which adapter
//! runs it. The slot is long-lived; the agent's sessions are not. Each piece
//! of work is a *turn*: a prompt goes in, a reply comes out, and whatever the
//! turn started is stopped when it ends.
//!
//! Turns are queued per slot in the database and run one at a time, so a slot
//! never has two agents editing the same files, a turn that was in progress
//! when the conductor stopped is run again when it returns, and nothing about
//! the queue depends on the agent itself behaving.
//!
//! An agent acts on the fleet the way a person at a terminal does: with the
//! command-line client, signed in as its slot. Its credential is written to a
//! file only it is pointed at and carries only the slot's scopes.
//!
//! Its program signs in to its model's provider as whoever runs the daemon,
//! unless its slot says what it draws its sign-in from: then each turn is
//! handed one the factory holds, for the length of that turn ([`signins`]).

mod actions;
pub mod activefor;
mod again;
pub mod allowed;
mod answer;
pub mod launches;
mod switches;
pub use slotted::apart;
mod asked;
mod askedby;
mod assign;
mod athand;
mod away;
pub mod bare;
mod calledoff;
pub mod carded;
mod chosen;
mod cleared;
pub mod connected;
mod passing;
mod released;
/// What the package that came differs by from an installed copy, which
/// is `kernel::came`: a function of two manifests, with no agent in it.
pub use kernel::came;
pub use slotted::copy;
pub use slotted::hears;
mod council;
pub mod councilled;
mod credential;
pub use credential::measure_key_in;
mod discussing;
pub mod dispatch;
pub mod docs;
pub mod doing;
mod door;
pub mod drained;
mod drawing;
mod ensured;
pub mod events;
pub mod external;
mod filed;
pub mod forgotten;
mod found;
mod given;
mod goesby;
mod grace;
mod guides;
mod heard;
pub mod holding;
mod installed;
mod models;
pub mod paired;
pub use installed::Over;
mod kept;
pub mod keys;
mod laid;
pub mod lead;
mod letgo;
pub use slotted::moved;
mod moving;
mod named;
mod onarticle;
mod oncard;
use slotted::own;
mod path;
pub mod performed;
mod picking;
pub mod pins;
pub mod placed;
mod plans;
pub mod present;
mod projectheld;
pub mod prompts;
pub mod reacting;
pub mod real;
pub mod refusals;
pub mod removed;
pub mod repository;
pub mod rule;
mod seated;
mod seating;
pub mod seenon;
pub mod shown;
pub mod signins;
mod standing;
pub mod stopping;
pub mod timeline;
mod together;
mod told;
mod topical;
pub mod tried;
mod turns;
pub mod unheard;
mod vacated;
pub mod walled;
mod worksin;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use journal::{Journal, optional};
use kernel::{Cancel, Error, Opens, Principal, Result, Source};
use runner::{Engine, ProcessFilter, ProcessInfo, Registry};
use serde_json::{Value, json};
use studio::Studio;
use tokio::sync::{mpsc, oneshot};
use tokio::task::AbortHandle;

// What a fleet's behaviours ask that uses no agent (a function of plain
// values with its table of cases, and the action that asks it) is in
// `deciding`, the crate under this one, each in a file called what it is
// called here (`agents::work` is `deciding::work`), with its cases in that
// crate's suite. They are offered here under the names they always had.
pub use deciding::{
    begun, column, counted, decided, reviews, rounds, segments, spent, tally, turn, unkept, work,
};

pub use athand::{Hand, Held};
pub use deciding::picks::Order;
pub use extensions::builtin::FleetUp;
pub use external::{Invitation, Invite, Joined, Standing};
pub use filed::{TURN_LOOKED_UP, TURN_WAITED};
pub use heard::AskingIn;
pub use installed::{Asked, Taken};
pub use path::Boards;
pub use picking::Candidate;
pub use removed::{Brought, Removed};
pub use signins::{NewSignIn, SignIn};
pub use turns::{TurnInfo, TurnRequest};
// The agents' slots as plain values and as their rows are read, below this crate (`slotted`), offered under the
// names they always had.
pub use slotted::{Config, Provider, Slot, SlotSpec};
use slotted::{MODEL_REPORTED, MODELS_KEPT, SLOT, every_mode, read_slot};

// What a package says, and how a turn of its program is run, is in
// `extensions`, the crate under this one, which asks nothing of the
// agents. It is offered here under the names it always had; what of it
// needs the agents (`walled`, `shown`, `performed`) is here
// beside what it offers.
pub use extensions::{
    Adapter, EXTERNAL, Extension, Failure, MANIFEST, Model, PERMISSIONS, Reply, Turn, adapter, archived,
    brought, declared, extension, handed, origin, planned, program, running, staged,
};

/// Where it keeps, for each package, what of its manifest it has said is
/// no longer run (`package.retired`), so that it is said once: a name
/// in each factory's small durable state, which it keeps.
const RETIRED_SAID: &str = "extension.retired";

#[derive(Clone)]
pub struct Agents {
    inner: Arc<Inner>,
}

struct Inner {
    journal: Journal,
    studio: Studio,
    /// What everything started here is told about where it runs.
    hosting: hosting::Hosting,
    config: Config,
    /// The sign-ins the factory holds, and who has which.
    pool: signins::Pool,
    /// The conductor, held weakly, for a rule the factory keeps as a behaviour.
    engine: OnceLock<runner::Downgraded>,
    adapters: Mutex<HashMap<String, Arc<dyn Adapter>>>,
    /// What the built-in assistant gives a project its fleet by, once the
    /// daemon has handed it in.
    fleet_up: Arc<OnceLock<FleetUp>>,
    extensions: Mutex<BTreeMap<String, Arc<Extension>>>,
    /// What the factory keeps of its own of the manifests of the packages
    /// that came with it, by their folders, once handed in ([`Agents::came_with`]).
    came_over: OnceLock<installed::Over>,
    /// The names the application's own actions are under (`board` for
    /// `board.add`), once the conductor that has them is known. A package
    /// that brings actions cannot be called one of them.
    taken: OnceLock<BTreeSet<String>>,
    /// What each package's program said it offers, the last time it was asked.
    models: Mutex<HashMap<String, Vec<Model>>>,
    /// The model each agent's program last said it was using, by slot.
    reported: Mutex<HashMap<String, String>>,
    /// One worker per slot with work to do; sending wakes it.
    workers: Mutex<HashMap<String, mpsc::UnboundedSender<()>>>,
    waiters: Mutex<HashMap<String, Vec<oneshot::Sender<()>>>>,
    /// Turns in progress, so a caller that gives up can stop one.
    running: Mutex<HashMap<String, Cancel>>,
    /// Told as one in progress is so no longer.
    put_back: tokio::sync::Notify,
    /// The projects whose work is held (`crate::projectheld`).
    held_projects: Mutex<std::collections::BTreeSet<String>>,
    /// The projects whose work is turned down, each with how many of its turns that work asked for run at once.
    quiet_projects: Mutex<std::collections::BTreeMap<String, u32>>,
    /// The turns an earlier daemon left in hand, as found when this one
    /// began, and whether anybody has asked for each since: whoever asks
    /// the same of the same agent again is given that turn, once, and not
    /// a second asking ([`Agents::claim`]). With them those it left
    /// waiting that a step asked for in a word of its own, which only
    /// that word finds again; and either may be let go of
    /// ([`Agents::let_go_under`]).
    left_in_hand: Mutex<HashMap<String, asked::Left>>,
    /// The daemon is draining to stop (`crate::drained`): a turn nobody's
    /// run asked for is not begun.
    draining: std::sync::atomic::AtomicBool,
    /// The turns in hand that are of a channel kept to its members.
    hand: Arc<kept::Hand>,
    /// Whose program is at work in each agent's homes (`cleared`).
    at_work: Arc<cleared::AtWork>,
    /// The agents whose programs go on without the daemon, as their
    /// slots say now (`running::Outliving`).
    outliving: Arc<running::Outliving>,
    /// Each agent's queue as its slot says: its order, and whether it is stopped.
    queues: kernel::queues::Held,
    /// The turns in hand whose programs are on pipes (`crate::running`),
    /// which end with the daemon whatever their slots say.
    piped: Mutex<std::collections::HashSet<String>>,
    /// How many turns each agent was given, and its last (`picking`).
    given: Mutex<filed::Given>,
    /// Where turns are kept, and the count their numbers are given from.
    filed: filed::Filed,
    /// Held from choosing who work goes to until it is in their queue, so
    /// that two choices made together do not both find the same agent free.
    choosing: tokio::sync::Mutex<()>,
    /// Held while packages are checked and put in place, so that what a step
    /// checks is what is there when it puts its copies in place.
    switches: Mutex<BTreeMap<String, switches::Switches>>,
    installing: tokio::sync::Mutex<()>,
    /// Cards a board's rule gave an agent that has no turn on them yet,
    /// each with whom and when (`assign`).
    promised: Mutex<HashMap<String, (String, i64)>>,
    /// What is being asked of git for places, and whether more may be:
    /// the actions of `places`, which are added with these.
    places: places::Places,
    /// A project's environments as the runner holds them, once the
    /// conductor is known: what an agent under one is handed of it.
    environs: OnceLock<Arc<environments::held::Held>>,
    tasks: Mutex<Vec<AbortHandle>>,
    /// Which external agents are connected, and when each last was (`connected`).
    presence: Arc<connected::Presence>,
    /// The seats waiting for an external agent's answer whose time is being kept, by turn (`seated`).
    timed: Mutex<std::collections::HashSet<String>>,
    /// Where the factory keeps the articles it read of links' pages, once handed in ([`Agents::reads_articles`]):
    /// what an agent asked on an article's words is given of it (card 1272).
    articles: OnceLock<PathBuf>,
}

impl Agents {
    pub async fn open(
        journal: Journal,
        studio: Studio,
        hosting: hosting::Hosting,
        config: Config,
    ) -> Result<Agents> {
        apart::make(journal.db()).await?;
        let pool = signins::open(&journal).await?;
        std::fs::create_dir_all(&config.home)?;
        std::fs::create_dir_all(&config.extensions)?;
        // A project's journal that keeps its agents' turns has the same
        // tables. Then, before anything asks for work again: what was
        // in hand, what each was given, and where turns are kept.
        apart::makes(&journal).await?;
        let (left, waiting, given, filed) = filed::read(&journal).await?;
        // Of those left in hand, the ones of a kept channel are what an
        // agent's key opens that channel for, from here: asked by the
        // channels each time an agent reads one (`kept`).
        let hand = Arc::new(kept::Hand::default());
        let at_work = Arc::new(cleared::AtWork::default());
        for (turn, slot, kept) in &left {
            at_work.left(slot, kept.as_deref(), turn);
            if let Some(kept) = kept {
                hand.takes(turn, slot, kept);
            }
        }
        let asked = hand.clone();
        studio.channels.asked_with(Arc::new(move |channel, actor| asked.has(channel, actor)));
        studio::assigned::install(&journal, &studio);
        found::install(&studio);
        // And which agents are started by nobody here, each of a kept
        // channel it is in as a person is: asked the same way.
        let outside = journal.db().call(|connection| {
            let mut statement = connection.prepare("SELECT name FROM slots WHERE adapter = ?1")?;
            let names = statement.query_map([external::EXTERNAL], |row| row.get::<_, String>(0))?;
            names.collect::<rusqlite::Result<Vec<String>>>()
        });
        for name in outside.await? {
            hand.is_outside(&name, true);
        }
        let asked = hand.clone();
        studio.channels.outside_with(Arc::new(move |actor| asked.outside(actor)));
        // And whose programs go on without the daemon, asked as it stops.
        let outliving = Arc::new(running::Outliving::default());
        let outlive = journal.db().call(|connection| {
            let mut statement = connection.prepare("SELECT name FROM slots WHERE outlives = 1")?;
            let names = statement.query_map([], |row| row.get::<_, String>(0))?;
            names.collect::<rusqlite::Result<Vec<String>>>()
        });
        for name in outlive.await? {
            outliving.is(&name, true);
        }
        let with_settings: Vec<(String, String)> =
            left.iter().map(|(turn, slot, _)| (turn.clone(), slot.clone())).collect();
        let queues = kernel::queues::Held::default();
        let said = journal.db().call(|connection| {
            let mut statement = connection.prepare(
                "SELECT name, queue_order, active FROM slots WHERE queue_order != 'oldest' OR NOT active",
            )?;
            let rows = statement
                .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get(2)?)));
            rows?.collect::<rusqlite::Result<Vec<(String, String, bool)>>>()
        });
        for (name, order, active) in said.await? {
            queues.is(&name, kernel::queues::Order::kept(&order), active);
        }
        let in_hand = left.into_iter().map(|(turn, ..)| (turn, asked::Left::Open));
        let left_in_hand =
            in_hand.chain(waiting.into_iter().map(|turn| (turn, asked::Left::Waiting))).collect();
        // The client its programs call, leading to the program this daemon is.
        if let Some(program) = &config.program {
            hosting::placed::place(&config.bin, program);
        }
        // A step of packages cut off part-way is finished, or undone, before any is read.
        let finished = match staged::finish(&config.extensions) {
            Ok(finished) => finished,
            Err(err) => {
                let problem = format!(
                    "packages installed together were cut off part-way, and could not be put in place: {err}"
                );
                let _ = journal
                    .emit(
                        "package.broken",
                        Source::actor("system"),
                        json!({ "problem": problem, "package":"installation" }),
                    )
                    .await;
                None
            }
        };
        let mut problems = Vec::new();
        let extensions =
            extensions::brought::load_reporting(&config.extensions, &|_| None, |package, problem| {
                problems.push((package, problem))
            });
        for (package, problem) in problems {
            let data = json!({ "problem": problem,"package":package });
            let _ = journal.emit("package.broken", Source::actor("system"), data).await;
        }
        let active_for = activefor::kept(&journal).await;
        let presence = Arc::new(connected::Presence::new(journal.clone(), active_for));
        let mut switches = BTreeMap::new();
        for (name, value) in journal.kv_list(switches::SWITCHES).await? {
            switches.insert(
                name,
                serde_json::from_value(value)
                    .map_err(|e| Error::internal(format!("Cannot read extension settings: {e}")))?,
            );
        }
        let agents = Agents {
            inner: Arc::new(Inner {
                journal,
                studio: studio.clone(),
                hosting: hosting.clone(),
                config,
                pool,
                engine: OnceLock::new(),
                environs: OnceLock::new(),
                adapters: Mutex::default(),
                fleet_up: Arc::default(),
                extensions: Mutex::new(extensions.clone()),
                came_over: OnceLock::new(),
                taken: OnceLock::new(),
                models: Mutex::default(),
                reported: Mutex::default(),
                workers: Mutex::default(),
                waiters: Mutex::default(),
                running: Mutex::default(),
                put_back: Default::default(),
                held_projects: Mutex::default(),
                quiet_projects: Mutex::default(),
                left_in_hand: Mutex::new(left_in_hand),
                draining: Default::default(),
                hand,
                at_work,
                outliving,
                queues,
                piped: Mutex::default(),
                given: Mutex::new(given),
                filed,
                choosing: tokio::sync::Mutex::default(),
                switches: Mutex::new(switches),
                installing: tokio::sync::Mutex::default(),
                promised: Mutex::default(),
                places: places::Places::new(hosting.clone()),
                tasks: Mutex::default(),
                presence,
                timed: Mutex::default(),
                articles: OnceLock::new(),
            }),
        };
        agents.settings_swept(&with_settings);
        // The studio is itself kept by Agents. Look up the package on
        // each write so installing or replacing it takes effect at once.
        let weak = Arc::downgrade(&agents.inner);
        studio.collections.resolve_models_with(move |adapter| {
            let inner = weak.upgrade();
            Box::pin(async move {
                let agents =
                    Agents { inner: inner.ok_or_else(|| Error::unavailable("agents are stopping"))? };
                let program = if adapter.is_empty() { agents.default_adapter() } else { adapter };
                agents.default_model(&program).await
            })
        });
        let weak = Arc::downgrade(&agents.inner);
        studio.collections.check_modes_with(move |adapter, asked| {
            let Some(inner) = weak.upgrade() else { return Ok(()) };
            let agents = Agents { inner };
            let usual;
            let adapter = if adapter.is_empty() {
                usual = agents.default_adapter();
                &usual
            } else {
                adapter
            };
            let Some(package) = agents.extension(adapter) else { return Ok(()) };
            let modes = package.modes();
            if extensions::modes::word_of(&modes, asked).is_none() {
                let title = if package.title.is_empty() { adapter } else { &package.title };
                return Err(Error::invalid(extensions::modes::unsupported(title, &modes, asked)));
            }
            Ok(())
        });
        let fleet_up = agents.inner.fleet_up.clone();
        agents.add_adapter(
            "builtin",
            Arc::new(extensions::builtin::Builtin::new(studio, fleet_up, deciding::chosen::DECISION)),
        );
        if let Some(decided) = &finished {
            agents.said_finished(decided).await;
        }
        for extension in extensions.values() {
            agents.say_retired(extension, Source::actor("system")).await;
        }
        // A package that brings only behaviours runs no agent.
        for (name, extension) in extensions.into_iter().filter(|(_, extension)| extension.agent) {
            // What its program said it offers the last time it was asked is
            // still the best there is to go on, until it is asked again.
            if let Ok(Some(known)) = agents.inner.journal.kv_get(MODELS_KEPT, &name).await
                && let Ok(known) = serde_json::from_value::<Vec<Model>>(known)
            {
                agents.inner.models.lock().expect("agents lock").insert(name.clone(), known);
            }
            agents.add_adapter(&name, Arc::new(extension::Packaged(extension)));
        }
        for slot in agents.slots().await.unwrap_or_default() {
            if let Ok(Some(Value::String(model))) =
                agents.inner.journal.kv_get(MODEL_REPORTED, &slot.name).await
            {
                agents.inner.reported.lock().expect("agents lock").insert(slot.name, model);
            }
        }
        Ok(agents)
    }

    /// Hands the built-in assistant what gives a project the fleet that
    /// ships, which it asks when it is asked to set one up. Only the first
    /// is kept.
    pub fn sets_up_fleets(&self, how: FleetUp) {
        let _ = self.inner.fleet_up.set(how);
    }

    /// Hands in the folder the factory keeps the articles of links' pages in, an article a file by its key, which an
    /// agent asked on an article's words is given that article from. Only the first is kept.
    pub fn reads_articles(&self, folder: PathBuf) {
        let _ = self.inner.articles.set(folder);
    }

    /// Makes an adapter available to slots under `name`.
    ///
    /// Never under the word for an agent this factory does not start
    /// ([`EXTERNAL`]): nothing runs one, and whatever makes an adapter
    /// says so before it comes here (a package's name is refused as it
    /// is read, a program set up on this device as the daemon starts).
    pub fn add_adapter(&self, name: &str, adapter: Arc<dyn Adapter>) {
        if name == EXTERNAL {
            return;
        }
        self.inner.adapters.lock().expect("agents lock").insert(name.to_string(), adapter);
    }

    pub fn adapters(&self) -> Vec<String> {
        let mut names: Vec<String> =
            self.inner.adapters.lock().expect("agents lock").keys().cloned().collect();
        names.sort();
        names
    }

    pub fn default_adapter(&self) -> String {
        if let Some(configured) = &self.inner.config.default_adapter {
            return configured.clone();
        }
        let extensions = self.inner.extensions.lock().expect("agents lock");
        let usable = extensions.values().find(|extension| {
            extension.agent
                && extension.available()
                && self.check_extension(&extension.name, "agent", None).is_ok()
        });
        usable.map_or_else(|| "builtin".to_string(), |extension| extension.name.clone())
    }

    /// Everything that can run an agent on this device.
    pub fn providers(&self) -> Vec<Provider> {
        let extensions = self.inner.extensions.lock().expect("agents lock").clone();
        let mut providers: Vec<Provider> = self
            .adapters()
            .into_iter()
            .map(|name| match extensions.get(&name) {
                Some(extension) => Provider {
                    title: if extension.title.is_empty() { name.clone() } else { extension.title.clone() },
                    description: extension.description.clone(),
                    kind: "extension",
                    available: extension.available() && self.check_extension(&name,"agent",None).is_ok(),
                    models: extension.models_kind(),
                    permissions: extension.permissions(),
                    modes: extension.modes(),
                    commands: extension.commands(),
                    name,
                },
                None if name == "builtin" => Provider {
                    title: "Built-in assistant".into(),
                    description: "Needs no model and no network. It understands a few requests; it is for trying things out.".into(),
                    kind: "builtin",
                    available: true,
                    models: "none",
                    permissions: every_mode(),
                    modes: extensions::modes::plain(&every_mode()),
                    commands: extensions::commands::Held::not("The built-in assistant"),
                    name,
                },
                None => Provider {
                    title: name.clone(),
                    description: "A program configured on this device.".into(),
                    kind: "command",
                    available: true,
                    models: "none",
                    permissions: every_mode(),
                    modes: extensions::modes::plain(&every_mode()),
                    commands: extensions::commands::Held::not(&name),
                    name,
                },
            })
            .collect();
        providers.sort_by(|a, b| (a.kind == "builtin", &a.name).cmp(&(b.kind == "builtin", &b.name)));
        providers
    }

    /// The installed packages.
    pub fn extensions(&self) -> Vec<Arc<Extension>> {
        self.inner.extensions.lock().expect("agents lock").values().cloned().collect()
    }

    /// The installed package of this name.
    pub fn extension(&self, name: &str) -> Option<Arc<Extension>> {
        self.inner.extensions.lock().expect("agents lock").get(name).cloned()
    }

    /// The actions the installed packages declare, for the conductor to ask
    /// for each time one is done: there while a package is installed, gone
    /// when it is removed. `hosting` says what a program started here is
    /// told about where it runs.
    pub fn actions(&self, hosting: &hosting::Hosting) -> Arc<dyn runner::Brought> {
        Arc::new(performed::Offered::new(self.clone(), hosting.clone()))
    }

    /// Whether the application's own actions are under this name.
    pub(crate) fn is_taken(&self, name: &str) -> bool {
        self.inner.taken.get().is_some_and(|taken| taken.contains(name))
    }

    /// Whether asking for `provider`'s models now would run no program:
    /// it has been asked, or it is nothing that is asked.
    pub fn knows_models(&self, provider: &str) -> bool {
        !self.inner.extensions.lock().expect("agents lock").contains_key(provider)
            || self.inner.models.lock().expect("agents lock").contains_key(provider)
    }

    /// The models something that runs agents offers. A package that asks its
    /// program is asked once and remembered; `fresh` asks again.
    pub async fn models(&self, provider: &str, fresh: bool) -> Result<Vec<Model>> {
        let extension = self.inner.extensions.lock().expect("agents lock").get(provider).cloned();
        let Some(extension) = extension else {
            return if self.inner.adapters.lock().expect("agents lock").contains_key(provider) {
                Ok(Vec::new())
            } else {
                Err(Error::not_found(format!("nothing called `{provider}` runs agents here")))
            };
        };
        self.check_extension(provider, "agent", None)?;
        if !fresh && let Some(known) = self.inner.models.lock().expect("agents lock").get(provider) {
            return Ok(known.clone());
        }
        let started = std::time::Instant::now();
        let asked = extension.ask_models(Some(&self.inner.hosting)).await;
        let labels = [("extension", provider)];
        self.inner.journal.measure(
            "agent.models",
            &labels,
            started.elapsed().as_secs_f64() * 1000.0,
            asked.is_ok(),
        );
        let models = asked.map_err(Error::unavailable)?;
        self.inner.models.lock().expect("agents lock").insert(provider.to_string(), models.clone());
        let _ = self.inner.journal.kv_set(MODELS_KEPT, provider, &json!(models)).await;
        Ok(models)
    }

    /// What to call the model an agent runs on, as far as is known without
    /// asking anything: the one chosen for it, by the name its provider
    /// gives it, or else the one its provider uses when none is chosen.
    /// `None` when its provider has not said, or has only said "the usual".
    pub fn model_name(&self, slot: &Slot) -> Option<String> {
        let known = self.inner.models.lock().expect("agents lock").get(&slot.adapter).cloned();
        match &slot.model {
            Some(chosen) => Some(
                known
                    .into_iter()
                    .flatten()
                    .find(|model| &model.id == chosen)
                    .map(|model| model.label)
                    .filter(|label| !label.is_empty())
                    .unwrap_or_else(|| chosen.clone()),
            ),
            // Left to its provider's choice: what its program last said it
            // was using, which is the fact of the matter; failing that, the
            // one its provider says it uses. A provider's "default" is a
            // choice, not the name of a model.
            None => self.inner.reported.lock().expect("agents lock").get(&slot.name).cloned().or_else(|| {
                known
                    .into_iter()
                    .flatten()
                    .find(|model| model.default && model.id != "default")
                    .map(|model| if model.label.is_empty() { model.id } else { model.label })
            }),
        }
    }

    /// Notes which model an agent's program said it used for a turn.
    pub(crate) async fn note_model(&self, slot: &str, model: &str) {
        let known =
            self.inner.reported.lock().expect("agents lock").insert(slot.to_string(), model.to_string());
        if known.as_deref() != Some(model) {
            let _ = self.inner.journal.kv_set(MODEL_REPORTED, slot, &json!(model)).await;
            // Whoever is showing the agent now has something better to show.
            let data = self.of_slot(slot, json!({ "slot": slot, "model": model })).await;
            let _ = self.inner.journal.emit("agent.slot.updated", Source::actor("system"), data).await;
        }
    }

    /// What is said of a slot, with the project the slot is in where it
    /// is in one: an event of an agent's names no instance, so this is
    /// what says whose it is to whatever hears events by project
    /// (`runner::whose`). Without it an agent's turn in one project
    /// was nobody's, and so everybody's to hear.
    pub(crate) async fn of_slot(&self, slot: &str, mut data: Value) -> Value {
        if let Ok(Some(Slot { project: Some(project), .. })) = self.find(slot).await {
            data["project"] = json!(project);
        }
        data
    }

    pub async fn find(&self, name: &str) -> Result<Option<Slot>> {
        let name = name.to_string();
        self.inner
            .journal
            .db()
            .call(move |c| {
                optional(c.query_row(
                    &format!("SELECT {SLOT} FROM slots WHERE name = ?1"),
                    [&name],
                    read_slot,
                ))
            })
            .await
    }

    /// The principal `slot`'s agent acts as, opening what its rows say now (decision 0012), its own project always.
    pub fn principal_of(&self, slot: &Slot) -> Principal {
        let mut opens = self.inner.studio.identity.opens_of(&format!("agent:{}", slot.name), false);
        if let (Opens::Only { projects, .. }, Some(project)) = (&mut opens, slot.project.as_deref())
            && !project.is_empty()
            && !slot.placed
        {
            projects.insert(project.to_string());
        }
        slot.principal_opening(opens)
    }

    pub async fn slot(&self, name: &str) -> Result<Slot> {
        self.find(name).await?.ok_or_else(|| found::no_agent(name))
    }

    pub async fn slots(&self) -> Result<Vec<Slot>> {
        self.inner
            .journal
            .db()
            .call(|connection| {
                let mut statement =
                    connection.prepare(&format!("SELECT {SLOT} FROM slots ORDER BY created, name"))?;
                let rows = statement.query_map([], read_slot)?;
                rows.collect()
            })
            .await
    }

    /// Where the daemon is asked from this machine, as an agent's program is told it.
    pub fn api_url(&self) -> &str {
        &self.inner.config.api_url
    }

    /// The environment an agent's process is given: where the daemon is, who
    /// it is, and the command-line client on its PATH. The credential itself
    /// is in a file, never in the environment or on a command line.
    pub(crate) fn environment(&self, slot: &Slot) -> BTreeMap<String, String> {
        let config = &self.inner.config;
        let mut env = BTreeMap::new();
        env.insert(brand::env_var("URL"), config.api_url.clone());
        env.insert(brand::env_var("TOKEN_FILE"), self.token_path(&slot.name).to_string_lossy().into_owned());
        env.insert(brand::env_var("SLOT"), slot.name.clone());
        if let Some(project) = &slot.project {
            env.insert(brand::env_var("PROJECT"), project.clone());
            // Its project's measuring key, where insights are on: a file, as its own credential is, holding saying
            // the project's measurements and nothing else (`measure`). Never one placed there: it is not its project's.
            let measuring = self.measure_key_path(project);
            if measuring.is_file() && !slot.placed {
                env.insert(brand::env_var("MEASURE_KEY_FILE"), measuring.to_string_lossy().into_owned());
            }
        }
        let path = std::env::var("PATH").unwrap_or_default();
        let separator = if cfg!(windows) { ';' } else { ':' };
        env.insert("PATH".to_string(), format!("{}{separator}{path}", config.bin.display()));
        env
    }

    /// Where the command-line client is for an agent's program: under its
    /// name in the folder that is first on the program's `PATH`
    /// ([`Agents::environment`]), which is shown where it is behind a wall.
    pub(crate) fn client(&self) -> PathBuf {
        let link = self.inner.config.bin.join(brand::CLI);
        if cfg!(windows) { link.with_extension("exe") } else { link }
    }

    /// Adds this crate's actions to `registry`, and those of `deciding`
    /// each where it always was among them: what is written out of the
    /// language for editors lists the actions in the order they are added.
    pub fn register(&self, registry: &mut Registry) {
        actions::register(registry, self);
        timeline::register(registry, self);
        answer::register(registry, self);
        assign::register(registry, self);
        released::register(registry, self);
        passing::register(registry, self);
        letgo::register(registry, self);
        councilled::register(registry, self);
        lead::register(registry, self);
        reacting::register(registry, self);
        seating::register(registry, self);
        drawing::register(registry, self);
        places::register(registry, &self.inner.places);
        deciding::register(registry, &self.inner.studio, |registry| present::register(registry, self));
        deciding::timed::register_reading(registry, &self.inner.studio);
        registry.emits(events::events());
    }

    /// Ties slots to the instances that hold them: when a fleet stops, the
    /// agents it brought in stop taking work.
    pub fn attach(&self, engine: &Engine) {
        // What this device's own actions are called is settled by now.
        let own = engine.registry().specs().specs().iter().map(|spec| spec.name.clone());
        let intrinsic = behaviour::intrinsics().into_iter().map(|spec| spec.name);
        let _ = self.inner.taken.set(
            own.chain(intrinsic).map(|name| name.split('.').next().unwrap_or_default().to_string()).collect(),
        );
        let _ = self.inner.engine.set(engine.downgrade());
        let _ = self.inner.environs.set(engine.environments().clone());
        own::install(&self.inner.studio, engine.downgrade());
        // A project whose work is held has its agents' turns wait, from before any is looked at.
        let held = engine.holds().into_iter().filter(|(_, hold)| hold.stands != runner::Stands::GoingOn);
        self.hold_turns_of(held.map(|(project, _)| project));
        engine.on_hold(Arc::new(projectheld::Holds(self.clone())));
        let (agents, weak) = (self.clone(), engine.downgrade());
        engine.on_stop(Arc::new(move |info: ProcessInfo| {
            let (agents, engine) = (agents.clone(), weak.upgrade());
            Box::pin(async move {
                if let Some(engine) = &engine {
                    agents.let_go_of_stopped(engine, &info).await;
                }
                if !info.holds.iter().any(|hold| hold.starts_with("agent:")) {
                    return;
                }
                // A partial list cannot establish that this was the last holder.
                let Some(engine) = engine else { return };
                let filter =
                    ProcessFilter { live_only: true, limit: i64::MAX as usize, ..Default::default() };
                let Ok(live) = engine.processes(filter).await else { return };
                for hold in &info.holds {
                    // An agent goes with the last thing that holds it: its
                    // text moved to another project holds it before the
                    // one it had is stopped, and a role from before each
                    // agent had a text of its own holds it beside that.
                    let others = live.iter().any(|one| one.id != info.id && one.holds.contains(hold));
                    if let Some(name) = hold.strip_prefix("agent:")
                        && !others
                        && agents.find(name).await.ok().flatten().is_some_and(|slot| slot.active)
                    {
                        let _ = agents.deactivate(name).await;
                    }
                }
            })
        }));
    }

    /// Stops running turns and listening, without recording anything: turns
    /// in progress are run again by the next conductor.
    pub fn halt(&self) {
        for task in self.inner.tasks.lock().expect("agents lock").drain(..) {
            task.abort();
        }
        self.inner.workers.lock().expect("agents lock").clear();
    }

    fn spawn(&self, work: impl Future<Output = ()> + Send + 'static) {
        let handle = tokio::spawn(work).abort_handle();
        let mut tasks = self.inner.tasks.lock().expect("agents lock");
        tasks.retain(|task| !task.is_finished());
        tasks.push(handle);
    }
}

impl Agents {
    /// For a daemon that was asked to stop, before it stops what runs:
    /// nothing more is asked of git for a place, and what is being asked
    /// is waited for, `most` at the longest (`places::Places::settle`).
    pub async fn settle(&self, most: std::time::Duration) {
        self.inner.places.settle(most).await;
    }

    /// Where work is given places of its own, for whoever asks which git is
    /// here (`places::Places::git_version`).
    pub fn worked_in(&self) -> &places::Places {
        &self.inner.places
    }

    /// Whose repository somebody has looked at, which is followed whole
    /// (`places::seen::Looked`).
    pub fn looked(&self) -> Arc<places::seen::Looked> {
        self.inner.places.looked()
    }

    /// Whose branches something asked to follow (`branches.follow`), for
    /// whoever follows them (`places::branches`).
    pub fn branches(&self) -> std::sync::Arc<places::branches::Followed> {
        self.inner.places.branches()
    }
}
