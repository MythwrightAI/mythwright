//! The daemon.
//!
//! [`Node::start`] assembles everything (journal, conductor, hosting, studio,
//! agents) into one running node and puts one HTTP API in front of it. The
//! API is the only way in: the client, the command line and agents all use
//! it, with a credential, and none of them is trusted for where it connects
//! from.
//!
//! There is one way to find out what changed: the event stream at
//! `/api/events`. Nothing in the API is meant to be asked repeatedly; a
//! client reads a thing once and then follows the stream.

mod aliased;
mod coded;
pub mod commands;
pub mod documented;
mod documents;
pub mod doors;
pub mod events;
mod filed;
mod granted;
mod handed;
mod http;
mod letgo;
mod mockups;
mod moving;
pub mod opened;
mod removed;
mod routes;
mod state;
mod taken;
mod through;
mod trash;
mod whose;

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use agents::Agents;
use folders::{DATABASE_FILE, LOCK_PATIENCE, own_url};
use gateway::Gateway;
use hosting::Hosting;
use journal::{Db, Journal, Logs};
use kernel::{Clock, Error, Result, Source, SystemClock};
use runner::{Engine, Registry};
use serde_json::json;
use served::listening::{let_go_of, listen_at};
use studio::Studio;
use tokio::task::AbortHandle;

// What works on the data folder as files is `folders`', offered here
// under the names it always had.
pub use folders::{
    across, arrival, folder, moved, place, profile, project_folder, registry, renamed, repack, restarting,
    snapshot, startover,
};
pub use hosting::Walls;
// A caller that signs what it sends is a kind of credential, which is `people`'s.
/// How a refusal is answered, which `resources` answers alike (`resources::Refused`, held so by the API suite's `refused_alike.rs`).
pub use http::ApiError;
pub use people::callers;
/// The same HTTP routes the node serves, for callers that drive the response body in process.
pub use routes::router;
pub use setup::{byhand, examples, setups, usual};
pub use state::App;
// What is served beside the API's routes, and what every request is held
// to first, is `served`'s, offered here under the names it always had.
pub use pages::releases;
pub use served::client as ui;
pub use served::client::within as client_file;
pub use served::{drain, plain, resuming, sent, store};
// How a node is told to start came out of this crate when it was at its
// ceiling (`served::config`), and is offered here under the name it had.
pub use served::config::Config;

/// How long a node that stops waits for its databases' files to be free.
/// Each thread ends what it was in the middle of, and then the database
/// brings its log back and holds the file to the disk as it is closed:
/// on a machine with much else to write that alone was seen to take more
/// than two seconds, which is what was waited before, for each in turn
/// and saying nothing, and a node started next on the same data was told
/// the database was locked. A daemon is a process that ends, and loses
/// nothing by going on once this has run out; a node inside a process
/// that goes on (a test's) is told which were not free, and what the
/// thread of each was at.
const PUT_AWAY: Duration = Duration::from_secs(60);
/// How long a daemon that was asked to stop waits for what git is in the
/// middle of for a card's place: making a worktree, committing, merging.
const GIT_PATIENCE: Duration = Duration::from_secs(10);

/// A running node.
pub struct Node {
    pub app: App,
    pub addr: SocketAddr,
    /// What this factory was started from, when it was started from a copy
    /// of another and has not said so to anyone yet.
    pub arrived: Option<arrival::Arrived>,
    tasks: Vec<AbortHandle>,
    /// What answers at `addr`. Waited for when the node stops, so that the
    /// address is free by then: a factory with a profile is started
    /// again where it was.
    serving: Option<tokio::task::JoinHandle<()>>,
    /// The databases it opened, each a thread and a file, closed when it stops.
    opened: Vec<Db>,
    /// Its data folder, had for as long as the node runs, so a second one
    /// cannot start on the same data and is told where this one is.
    had: folder::Had,
    /// Asked by a step of its own to be started again (`factory.restart`).
    restarting: std::sync::Arc<restarting::Restarting>,
    /// The owner this start made, signed in for whoever started it: once,
    /// where the factory had nobody and was told to make its owner.
    pub made: Option<people::SignedIn>,
}

impl Node {
    pub async fn start(config: Config) -> Result<Node> {
        // Boxed whole: a start awaits a great deal one after another, and every start's future held on the
        // stack of whatever awaits it (a test's thread starting a factory again) took it past its stack as
        // more was taken up at a start (cards 859, and train 132).
        Box::pin(Self::started(config)).await
    }

    /// What [`Node::start`] does, boxed there.
    async fn started(config: Config) -> Result<Node> {
        // Where its time goes, phase by phase (`served::started`): each marked as it ends.
        let phases = Arc::new(served::started::Phases::begin());
        // The port is bound before anything slow happens, so "is it up?" has
        // an answer as early as possible and a second node fails at once.
        // What the data folder is comes first of all: a folder that is
        // another profile's is refused before anything is touched.
        let settled =
            profile::settle(&config.data_dir, config.profile.as_deref(), config.listen, config.keep_address)?;
        // And whether it may be started from a copy of another, if it was
        // asked to be: refused here, nothing has been written anywhere.
        let arriving = arrival::check(&config.data_dir, config.from.as_deref(), config.profile.as_deref())?;
        let listen = settled.listen;
        let listener = listen_at(listen, settled.remembered, &config.data_dir).await?;
        let addr = listener.local_addr()?;

        std::fs::create_dir_all(&config.data_dir)?;
        // Everything the factory keeps is here, every credential among it:
        // the folder is its owner's alone, whatever it was made as.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&config.data_dir, std::fs::Permissions::from_mode(0o700));
        }
        let lock = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(config.data_dir.join(folder::LOCK))?;
        // A lock outlives its holder for an instant in any child that was
        // being started as the holder exited, so a node taking over from one
        // that has just stopped waits briefly before concluding that another
        // really is running. What it concludes is read once it has waited:
        // a daemon that is stopping has said by then that it serves no more.
        let mut waited = Duration::ZERO;
        while lock.try_lock().is_err() {
            if waited >= LOCK_PATIENCE {
                return Err(match folder::served(&config.data_dir) {
                    Some(at) => folder::running(&config.data_dir, at),
                    None => folder::busy(&config.data_dir),
                });
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
            waited += Duration::from_millis(25);
        }
        // The folder is this node's alone from here, and says where it is
        // served: whoever comes to it meanwhile is told.
        let had = folder::Had::serves(&config.data_dir, lock, addr)?;
        phases.mark("listening");

        let clock: Arc<dyn Clock> = config.clock.clone().unwrap_or_else(|| Arc::new(SystemClock));
        // A copy of another factory is put into it now, before it is a factory: the copying
        // is files, and is done off the threads everything else runs on.
        // Every request is answered meanwhile, with how far it has come (`served::arriving`).
        if let Some(plan) = arriving.map(Arc::new) {
            let (data, projects, now) =
                (config.data_dir.clone(), config.projects_dir.clone(), clock.now_ms());
            let (asked, said) = (config.asked_to_stop.clone(), (plan.clone(), data.clone()));
            let said: served::arriving::Said = Arc::new(move || said.0.how_far(&said.1));
            let seeding = tokio::task::spawn_blocking(move || {
                plan.seed(&data, projects.as_deref(), now, &|| {
                    asked.load(std::sync::atomic::Ordering::SeqCst)
                })
            });
            let held = config.arriving_held.clone();
            let seeded = async move {
                if let Some(held) = held {
                    held.here(addr).await;
                }
                seeding.await
            };
            served::arriving::answering(&listener, said, seeded)
                .await?
                .map_err(|err| Error::internal(format!("putting the copy in place crashed: {err}")))??;
        }

        phases.mark("copy put in place");
        // What it is, and where it now listens, are written into it.
        let stamp = settled.stamp.map(|stamp| profile::Stamp { address: Some(addr), ..stamp });
        if let Some(stamp) = &stamp {
            stamp.write(&config.data_dir)?;
        }
        let name = stamp.as_ref().map(|stamp| stamp.profile.clone());

        let data = &config.data_dir;
        let device = config.device.clone().unwrap_or_else(|| {
            hosting::resources(data)
                .ok()
                .map(|found| found.host)
                .filter(|host| !host.is_empty())
                .unwrap_or_else(|| "device".into())
        });
        // What a `repack` that was cut off left beside the database goes
        // before the database is opened: the folder is held, as it was
        // while that was being written.
        let cleared = repack::clear(data);
        // And what a move of a project to a journal of its own left,
        // cut off before or after it was decided: a file that no
        // project's journal is kept in.
        let unnamed = moved::clear(data);
        // And each change of a project's id that was asked is carried, before anything holds the id in
        // memory (`folders::renamed`): a stop in the middle of one carries the rest now.
        renamed::carry(data, None)?;
        // Opened waiting for the disk or not, as was said: the journals
        // of its projects are then opened as this one was.
        let open = |file: &std::path::Path| match config.disk {
            journal::Disk::Waited => Db::open(file),
            journal::Disk::Unwaited => Db::open_made(file, config.made),
        };
        let journal = Journal::open(open(&data.join(DATABASE_FILE))?, clock, device).await?;
        phases.mark("factory's journal");
        if let Some(order) = &config.order {
            journal.orders_by(order.clone());
        }
        // The journals of its projects are opened with it, before
        // anything is said: each a file and a thread of its own.
        journal.keeps_projects_in(data.join(snapshot::JOURNALS)).await?;
        phases.mark("projects' journals");
        // A factory started from a copy of another says so first of all;
        // and one whose database was written out again while it was
        // stopped, that it was.
        let arrived = arrival::announce(&journal).await;
        repack::announce_cleared(&journal, cleared).await;
        repack::announce_reindexed(&journal).await;
        repack::announce(&journal).await;
        moved::announce_cleared(&journal, unnamed).await;
        moved::announce(&journal).await;
        if let Some(says) = &config.banner {
            // Told what to say across every page, it says it, though it was told it may stop.
            let kept = folders::across::Kept { quiet: false, says: Some(says.clone()) };
            folders::across::keep(&journal, &kept).await?;
        }
        if arrived.is_some() {
            // The note that a snapshot was arriving, if a start was killed
            // between putting the database in place and taking it away.
            let _ = std::fs::remove_file(data.join(arrival::MARKER));
        }
        let logs = Logs::new(data.join("logs"));
        logs.say_what_is_handed(config.handed);
        // Where the factory's owner said runs' steps write, and wrote before.
        journal.tell_logs(&logs).await;
        let projects_dir = config.projects_dir.clone().unwrap_or_else(|| data.join("projects"));
        // What is searched is kept in a database of its own, and measured the same way.
        let searched = open(&data.join("search.db"))?;
        journal.measures(&searched, "search");
        // The databases this node opened beside its journals', which it
        // asks for when it stops: closed again then.
        let opened = vec![searched.clone()];
        let studio =
            Studio::open(journal.clone(), searched, projects_dir.clone(), data.join(snapshot::ATTACHMENTS))
                .await?;
        studio.projects.keeps_out_of(data);
        if config.commits_first {
            studio.projects.commit_first();
        }
        studio.identity.hashes(config.hashing);
        // Every write of a topic writes what goes with it, from before anything is written.
        topics::Topics::open(&journal, &studio).await?;
        // Every factory keeps its Agent requests, from its first start (card 1245).
        requested::Requested::new(journal.clone(), studio.clone()).open().await?;
        phases.mark("studio");
        let hosting = Hosting::new(journal.clone(), logs.clone(), data.join("run")).await?;
        hosting.answers_at(own_url(addr));
        // Sealed with a key of this installation's, which no copy has.
        let own = gateway::own::Own::open(data).map_err(|err| Error::internal(err.message))?;
        hosting.keeps_secrets_in(data.join(snapshot::SECRETS), own.at_rest());
        hosting.in_profile(name.clone().unwrap_or_default());
        hosting.holds_walls(config.walls.clone().unwrap_or_else(hosting::Walls::system));
        hosting.runs_on(hosting::elsewhere::settle(&journal, config.runs).await?);
        // What anybody but the owner has run is run behind a wall (`hosting::fenced`).
        setup::fenced::wall_commands(&hosting, &studio, data, config.user_home.as_deref());
        if config.stands_between {
            hosting.stands_between();
        } else {
            // What the factory starts is held to a share of the machine's memory (`hosting::memory`).
            hosting.holds_memory().await;
        }
        let agent_config = agents::Config {
            api_url: own_url(addr),
            home: data.join(snapshot::SLOTS),
            bin: data.join("bin"),
            // Found as hosting began, before anything could replace it.
            program: hosting::program().map(std::path::Path::to_path_buf),
            default_adapter: config.default_adapter.clone(),
            extensions: data.join(snapshot::EXTENSIONS),
            offered: config.packages_dir.clone(),
            signins: data.join(snapshot::SIGNINS),
            seal: own.at_rest(),
            data: data.clone(),
            user_home: config.user_home.clone(),
        };
        let agents = Agents::open(journal.clone(), studio.clone(), hosting.clone(), agent_config).await?;
        for (name, argv) in &config.adapters {
            agents.add_adapter(name, Arc::new(agents::adapter::Command { argv: argv.clone() }));
        }

        let gateway = Gateway::new(journal.clone(), studio.identity.clone(), hosting.clone(), data.clone())?;
        phases.mark("hosting and agents");

        let mut registry = Registry::new();
        hosting.register(&mut registry);
        acting::register(&mut registry, &studio);
        // Only the program's own steps that go through a stage's list say they did, and pass that stage's guards.
        studio.board.lists_gone_through_by(&[behaviours::round::NAME, behaviours::reviewing::NAME]);
        agents.register(&mut registry);
        gateway.register(&mut registry);
        comparisons::register(&mut registry);
        blocks::register(&mut registry);
        let copied = snapshot::Source {
            data: data.clone(),
            projects: projects_dir,
            profile: name.clone(),
            copying: config.copying.clone(),
        };
        folders::register(&mut registry, copied, studio.projects.clone());
        told::register(&mut registry, &journal, &studio);
        outline::register(&mut registry, outline::Outlines::new(journal.clone(), studio.clone()));
        topics::register(&mut registry, &journal, &studio);
        // Its steps find the keeper of saved requests once the routes it sends through are there (below).
        let requests_later = requests::actions::Later::default();
        requests::register(&mut registry, requests_later.clone());
        automations::register(&mut registry, &studio);
        let conducting = conducting::Conducting::new(journal.clone(), &studio);
        conducting::register(&mut registry, &conducting);
        let moving = moving::register(&mut registry, &studio, &agents, &conducting);
        if let Some(version) = &config.conductor_at {
            conducting.at(version);
        }
        if let Some(version) = &config.runs_kept_at {
            conducting.keeps_at(version);
        }
        if config.greets {
            conducting.greets();
        }
        if let Some((reached, go)) = &config.conductor_held {
            conducting.holds_once(reached.clone(), go.clone());
        }
        // Boxed, as what the node's start awaits is held on whatever stack awaits the start.
        Box::pin(conducting.named()).await?;
        // One keeper of Analytics, for the routes and for what a blueprint reads of history (`board.activity`).
        let analytics = analytics::Analytics::new(journal.clone(), studio.clone());
        analytics::register(&mut registry, &analytics);
        registry
            .emits(modules::events::events())
            .emits(shaped::events::events())
            .emits(::trash::events::events())
            .emits(storage::events::events());
        let names = Arc::new(served::Names::open(journal.clone()).await);
        served::register(&mut registry, names.clone());
        let restarting = restarting::Restarting::new(data.clone(), config.kept);
        restarting::register(&mut registry, restarting.clone(), agents.clone());
        served::documented::register(&mut registry, studio.clone());
        setup::register(&mut registry, studio.clone());
        modules::simacted::register(&mut registry);
        settings::register(&mut registry, &studio, journal.now_ms());
        forms::register(&mut registry);
        sources::register(&mut registry, &studio, (&hosting, journal.now_ms()));
        design::actions::register(&mut registry, studio.projects.clone());
        // A page's blocks of code, run while a package that says runners is installed.
        let installed = agents.clone();
        let finder: ran::Finder = Arc::new(move |project| {
            let mut off = None;
            for ext in installed.extensions() {
                let Some(runners) = &ext.runs else { continue };
                match installed.check_extension(&ext.name, "runners", project) {
                    Ok(()) => {
                        return Ok(Some(ran::Runs { package: ext.name.clone(), runners: runners.clone() }));
                    }
                    Err(err) => off = Some(Error::not_found(err.message)),
                }
            }
            off.map_or(Ok(None), Err)
        });
        let scratch = data.join("run").join("code");
        let ran =
            ran::Ran::open(journal.clone(), studio.clone(), hosting.clone(), finder, scratch, data.clone())
                .await?;
        ran::register(&mut registry, &ran);
        // The JavaScript engine blueprints and a site's topics run on, had
        // before anything the node starts asks for it, and measured: the
        // engine the build compiled, or one compiled here (`modules::ahead`).
        phases.mark("actions");
        modules::ahead::ready(&journal).await;
        phases.mark("JavaScript engine");
        served::sites::register(
            &mut registry,
            studio.clone(),
            modules::drawn::topics(),
            config.ui_dir.clone(),
        );
        // After everything that is fixed: what the installed packages
        // declare, asked for each time, since packages come and go.
        registry.also(agents.actions(&hosting));
        // Every crate has said what it emits. From here a handler on a
        // topic of this program's that is not among them is a mistake,
        // and (where this is run to be tested) so is an event that is.
        registry.emits(behaviours::events::events());
        registry.emits(resources::events::events());
        registry.emits(paging::events::events());
        registry.emits(requested::events::events());
        registry.emits(events::events()).emits_no_more();
        // What comes and goes with a package is asked of the engine's
        // registry as it is then, held weakly. The journal holds what
        // events are held to, and a copy of the registry held there held
        // every action and, through them, the journal: nothing of a node
        // was given back, some two megabytes for every node the API
        // suite started, seven gigabytes by its end.
        let described: Arc<std::sync::OnceLock<runner::Downgraded>> = Arc::default();
        if cfg!(debug_assertions) {
            let own = behaviour::EventList::new(registry.own_events().to_vec());
            let engine = described.clone();
            // And an event of a project's slot or channel says which
            // project, which is what whose it is, is read from.
            let whose = behaviour::whose::Whose::default();
            journal.hold(Arc::new(move |topic, data| {
                let engine = engine.get().and_then(runner::Downgraded::upgrade);
                let described = match (own.get(topic), engine) {
                    // One that comes and goes with a package, or none at all: the package's, found alone, since
                    // every event there is copied and sorted for each one emitted was a hundredth of what the
                    // API's suite asked of its processors (card 1446).
                    (None, Some(engine)) => match engine.registry().brought_event(topic) {
                        Some(spec) => behaviour::EventList::new(vec![spec]).fault(topic, data),
                        None => own.fault(topic, data),
                    },
                    _ => own.fault(topic, data),
                };
                described.or_else(|| whose.fault(topic, data))
            }));
        }

        // What loads a behaviour, the WebAssembly host's: handed to the
        // keeper of the factory's behaviours.
        let loads: Arc<dyn behaviour::Loads> = Arc::new(modules::Loader::new());
        let behaviours = Arc::new(modules::Kept::open(journal.clone(), loads.clone()).await?);
        let engine = Engine::new(journal.clone(), logs.clone(), registry).await?;
        // What is told goes by who opens what (decision 0012, D6), from before anything is run or taken up.
        whose::install(&journal, &studio, &engine);
        if let Some(most) = config.most_decided {
            engine.set_most_decided(most);
        }
        let _ = described.set(engine.downgrade());
        engine.in_profile(name.clone().unwrap_or_default());
        let place = state::Place {
            registry: registry::join(
                config.registry.as_deref(),
                &config.data_dir,
                &studio,
                &journal,
                (name.as_deref().unwrap_or_default(), addr),
            )
            .await,
            profile: name,
            data: kernel::whole::whole(data).unwrap_or_else(|_| data.clone()),
            cookie: state::cookie_for(stamp.as_ref()),
        };
        hosting.attach(&engine);
        studio.attach(&engine);
        agents.attach(&engine);
        // The built-in assistant asked to set up a fleet gives the project
        // the one that ships, as `fleet init` does.
        agents.sets_up_fleets(setup::given::fleet_up(&engine, &studio));
        // What an agent asked on an article's words is given of it: the articles links' pages were read as (card 1272).
        agents.reads_articles(place.data.join(paging::articled::KIND));
        gateway.attach(&engine);
        let comparisons = comparisons::Comparisons::attach(&engine);
        let weak = engine.downgrade();
        studio.collections.check_contests_with(move |tables, project, test, by| {
            let weak = weak.clone();
            Box::pin(async move {
                let mut known = Vec::new();
                if !test.compared.is_empty() {
                    let engine = weak
                        .upgrade()
                        .ok_or_else(|| kernel::Error::unavailable("the factory is stopping"))?;
                    let comparisons = comparisons::Comparisons::of(&engine)?;
                    if let Ok(one) = comparisons.comparison(&test.compared).await
                        && one.project.as_deref() == Some(&project)
                    {
                        known = one.ways.into_iter().map(|way| way.name).collect();
                    }
                }
                deciding::contested::fleet::check(&tables, &project, test, known, &by).await
            })
        });
        // What the program has of its own to ask in place of a text's steps (Rust, then
        // JavaScript), what the packages installed bring, and then what the factory keeps,
        // loaded while it runs: found by the runner before it takes anything up.
        let brought = shaped::packaged::found_by(&engine, &journal, loads, &agents, &behaviours).await?;
        // And where the words they read are found: what ships, what each
        // was loaded or brought with, and a project's own.
        // The factory's own parts first (`shaped`), read from its application project.
        let handed = shaped::Handed {
            journal: journal.clone(),
            studio: studio.clone(),
            engine: engine.clone(),
            agents: agents.clone(),
            kept: behaviours.clone(),
            packages: config.packages_dir.clone(),
            gives: config.gives_workspace,
        };
        let shaped = shaped::Shaped::open(handed).await?;
        let _ = moving.set(shaped.reading());
        phases.mark("blueprints");
        let (projects, kept, from) = (studio.projects.clone(), behaviours.clone(), brought.clone());
        engine.set_words(Arc::new(shaped::words::Found {
            projects,
            kept,
            brought: from,
            shaped: shaped.reading(),
        }));

        // An owner before anybody is answered, where there is none and the
        // factory makes one; and so their workspace, below.
        let made = match config.makes_owner {
            true => studio.identity.make_owner().await?,
            false => None,
        };
        // A factory always has a workspace and every project is in one:
        // brought about here for a factory an earlier program made, and
        // for whatever a stop left undone, before anybody is answered.
        // Where that is so already nothing is written and nothing said.
        studio.settle().await?;
        // Everybody there was before membership is given their rows, once, now that every workspace and slot is
        // there (decision 0012): so a factory from before opens to each what it did.
        studio.identity.upgrade_members().await?;
        // And every topic is somewhere there is (`topics::Topics::settle`), the topics table's own columns first
        // called as it calls them: a column somebody added under one of their names, called something else.
        let pages = topics::Topics::new(journal.clone(), studio.clone(), None);
        pages.room_for_parts().await?;
        pages.settle(None).await?;
        // Whether a run holds a go-ahead to start something under an
        // environment, asked where it is started: before anything is taken up.
        engine.environments().answers(told::goes::GoAheads(journal.clone()));
        // What an ask owed when the daemon stopped: lines not yet told, what came of one not yet told back.
        told::Asks::new(&journal, &studio).settle().await?;
        phases.mark("settled");

        let app = App::new(
            journal.clone(),
            engine,
            comparisons,
            hosting,
            studio.clone(),
            agents,
            gateway,
            served::client::Client::open(&journal, config.ui_dir.clone()).await,
            addr,
            names,
            place,
            (behaviours, brought, shaped, ran, conducting.clone(), analytics, restarting.clone()),
        );
        app.ways.lasting(config.way_lasts_ms);
        app.resuming.keeps(phases.clone());
        // However the start ends from here short of up, by an error or by being dropped, what it holds is let go of
        // as failed, never left waiting (`resuming::Settling`).
        let settling = app.resuming.settling();
        // Held weakly: the keeper is held by the registry the app holds, and the app held back would keep both.
        let kept = app.weak();
        let keeper: requests::actions::Keeper =
            Arc::new(move || App::kept(&kept).map(|app| routes::saved::keeper(&app)));
        let _ = requests_later.set(keeper);
        // Answered from here, before what it was doing is taken up: what
        // is read is answered at once, and what changes anything waits
        // until that is done (`resuming`). Each request with where it came
        // from, which is what says whether the first account is being made
        // on this machine; what may change anything done whole, whether or not whoever asked stays for the
        // answer (`served::finished`).
        let router = routes::router(app.clone());
        let mut serving = Serving(Some(tokio::spawn(async move {
            let _ = served::finished::serve(listener, router).await;
        })));
        phases.mark("client");
        phases.answers();
        // Read before anything is taken up, and before a start held there is let go: what fails from here on
        // is the conductors' to read.
        let since = journal.now_ms();
        if let Some(held) = &config.held {
            app.resuming.tells(held.clone());
            held.here(addr).await;
        }
        // Boxed, as what conducting names and takes up above is: what a start takes up awaits a great deal one
        // after another, and held in this future it took a test's thread past its stack (card 859).
        let taken = Box::pin(take_up(&app)).await;
        let resumed = match taken {
            Ok(resumed) => resumed,
            Err(err) => {
                // What waited is told why, and nothing more is answered.
                app.resuming.ends(Err(err.message.clone()));
                return Err(err);
            }
        };
        commands::listen(&app);
        // A new factory given its workspace, one from before offered it, and its parts brought to what ships.
        shaped::offered::take_up(&app.shaped, made.as_ref().map(|made| made.account.id.as_str())).await;
        phases.mark("own parts");
        // Last before the door opens: the conductors, who look after what is applied at the top from here.
        let conducted =
            Box::pin(conducting::take_up::take_up(&conducting, &app.engine, &journal, made.is_some(), since))
                .await?;
        Box::pin(moving::install(&app, &conducting)).await?;
        phases.mark("conductors");
        // A test's start told to fail here fails as one whose last steps fail would (`resuming::Held::fails_late`).
        if let Some(why) = config.held.as_ref().and_then(|held| held.late()) {
            return Err(Error::internal(why));
        }
        // A take approved and not yet made as the daemon stopped, made now that what it applies over runs.
        told::Asks::new(&journal, &studio).reading(&app.engine).settle_taken().await?;
        // Each project's settings files and its rows brought together, for
        // whatever changed while the daemon was away, before it says it is
        // up; and what changes from here, heard from before that look.
        let settings_heard = settings::Settings::hear(&journal);
        app.settings.look_everywhere().await;
        phases.mark("settings files");
        // What reads the tables for the index, before it reads anything.
        served::indexed::install(&studio);
        let mut tasks =
            vec![studio.search.start().abort_handle(), studio.watch_runs(&app.engine).abort_handle()];
        tasks.push(conducted);
        tasks.push(tokio::spawn(journal::housekept::keep(journal.clone())).abort_handle());
        tasks.push(tokio::spawn(app.studio.identity.clone().expire_elevations()).abort_handle());
        tasks.push(tokio::spawn(hosting::sampled::sample(journal.clone(), data.clone())).abort_handle());
        tasks.push(tokio::spawn(letgo::keep(app.clone())).abort_handle());
        tasks.push(tokio::spawn(trash::keep(app.clone())).abort_handle());
        tasks.push(tokio::spawn(app.storage.clone().follow_runs(app.engine.clone())).abort_handle());
        tasks.push(
            tokio::spawn(setup::loaded::keep(app.engine.clone(), app.studio.clone(), app.journal.clone()))
                .abort_handle(),
        );
        let watching = app.clone();
        let watched = async move {
            served::client::watch(&watching.client, &watching.journal, watching.hosting.watch()).await
        };
        tasks.push(tokio::spawn(watched).abort_handle());
        tasks.push(tokio::spawn(documents::follow(app.clone())).abort_handle());
        tasks.push(tokio::spawn(mockups::follow(app.clone())).abort_handle());
        let followed = app.settings.clone().follow(settings_heard, app.hosting.watch().clone());
        tasks.push(tokio::spawn(followed).abort_handle());
        tasks.push(tokio::spawn(filed::follow(app.clone())).abort_handle());
        tasks.push(tokio::spawn(app.shaped.clone().follow(app.hosting.watch().clone())).abort_handle());
        tasks.push(tokio::spawn(routes::resourced::follow_types(app.clone())).abort_handle());
        tasks.push(tokio::spawn(routes::git::follow(app.clone())).abort_handle());
        tasks.push(tokio::spawn(paging::iconed::follow(routes::paging(&app))).abort_handle());
        tasks.push(tokio::spawn(paging::bookmarked::follow(routes::paging(&app))).abort_handle());
        let pages = topics::Topics::new(app.journal.clone(), app.studio.clone(), Some(app.engine.clone()));
        tasks.push(tokio::spawn(pages.clone().follow_places()).abort_handle());
        tasks.push(tokio::spawn(pages.clone().follow_writers()).abort_handle());
        tasks.push(tokio::spawn(pages.clone().follow_visuals()).abort_handle());
        let asks = requested::Requested::new(app.journal.clone(), app.studio.clone());
        tasks.push(tokio::spawn(asks.follow()).abort_handle());
        tasks.push(tokio::spawn(pages.clone().follow_parts()).abort_handle());
        tasks.push(tokio::spawn(pages.clone().follow_placing()).abort_handle());
        tasks.push(tokio::spawn(pages.follow_boards()).abort_handle());
        tasks.push(
            tokio::spawn(setup::fenced::follow_boards(app.journal.clone(), app.studio.clone()))
                .abort_handle(),
        );
        tasks.push(
            tokio::spawn(channelled::followers::told(&routes::channels(&app)).followers()).abort_handle(),
        );
        tasks.push(
            tokio::spawn(channelled::followers::told(&routes::channels(&app)).digests()).abort_handle(),
        );
        tasks.push(
            tokio::spawn(channelled::followers::told(&routes::channels(&app)).notices()).abort_handle(),
        );
        // A grant that ends when a card or a record reaches a value ends as it is reached, latched (decision 0029).
        tasks.push(tokio::spawn(granted::watch(app.clone())).abort_handle());
        let removed = served::removed::Removed::of(&app.journal, &studio, &app.agents, &app.engine);
        if config.removes {
            tasks.push(tokio::spawn(removed.keep()).abort_handle());
        }

        phases.mark("followers");
        phases.over();
        // Every table of its own databases is made: for a test's, the next of each kind is a copy (`journal::template`).
        for db in opened.iter().chain([journal.db()]) {
            db.made()?;
        }
        // Said once everything is taken up, and before what waited for
        // that is let through: whatever hears it hears it first.
        // Measured as two figures, with no label: what a label is, a blueprint says (each phase is in what is said).
        let (answered, over) = phases.took();
        for (name, took) in [("system.start.answered", answered), ("system.start.taken_up", over)] {
            journal.measure(name, &[], took.unwrap_or_default().as_secs_f64() * 1000.0, true);
        }
        let started = json!({
            "address": addr.to_string(), "version": place::version(), "resumed": resumed,
            "note": config.note, "profile": app.place.profile, "phases": phases.said(),
            // Whether this is somebody's installed copy or a program run
            // from the checkout it was built in, which reads that checkout.
            "runs_from": place::runs_from(),
        });
        let _ = journal.emit("system.started", Source::actor("system"), started).await;
        settling.up();
        let serving = serving.0.take();
        Ok(Node { app, addr, arrived, tasks, serving, opened, had, restarting, made })
    }

    /// A link that signs the owner in once, for the program this node is in.
    pub async fn link_for_owner(&self) -> Result<people::opened::Link> {
        self.app.studio.identity.link_for_owner().await
    }

    /// Where its start's time went, in a sentence (`served::started`).
    pub fn took(&self) -> String {
        self.app.resuming.started()["says"].as_str().unwrap_or_default().to_string()
    }

    /// What this factory's profile is called, when it has one.
    pub fn profile(&self) -> Option<&str> {
        self.app.place.profile.as_deref()
    }

    /// `http://<address>` of this node.
    /// What this node emitted that is not as it says its events are.
    /// Looked for only in a build made to be tested, and empty in any
    /// other: a test's node is asked this as it is put away.
    pub fn undeclared(&self) -> Vec<String> {
        self.app.journal.faults()
    }

    /// Where this node is reached from the device it is on: what whoever
    /// started it is told to open. One that listens on every address is
    /// said at this device's own, and never at the address that means
    /// every one (`0.0.0.0`), which is nowhere to go: Linux takes it for
    /// the device itself, Windows refuses it, and a browser may.
    pub fn url(&self) -> String {
        own_url(self.addr)
    }

    /// Completes when the owner has asked, through the API, for the daemon
    /// to stop. Whoever runs the node decides what that means; `stop` below
    /// is the usual answer.
    pub async fn asked_to_stop(&self) {
        tokio::select! {
            () = self.app.stop.notified() => {}
            () = self.restarting.asked() => {}
        }
    }

    /// Whether the stop was asked for by a step that wants the daemon back
    /// (`factory.restart`): whoever runs the node has what keeps it running
    /// start it again ([`restarting::AGAIN`]).
    pub fn again(&self) -> bool {
        self.restarting.again()
    }

    /// Completes when a step has asked for the daemon to be started again:
    /// for whoever stands in for what keeps it running (a test).
    pub async fn asked_again(&self) {
        self.restarting.asked().await;
    }

    /// Stops the node without stopping what it runs: services and commands
    /// carry on, and the next node picks them up.
    ///
    /// It has stopped when the files of its databases are free, every one
    /// of them, and nothing answers at its address any more (where a
    /// program it was starting has a copy of what it listened with, for
    /// two seconds at most: `let_go_of`). It gives what it could not put
    /// away, which is nothing as a rule: each database whose file was not
    /// free when the wait for them ran out ([`PUT_AWAY`]), with what its
    /// thread was at.
    pub async fn stop(self) -> Vec<String> {
        self.stop_within(PUT_AWAY).await
    }

    /// Like [`Node::stop`], waiting only so long for the databases' files
    /// to be free: for whoever has to be told at once what holds one.
    pub async fn stop_within(self, patience: Duration) -> Vec<String> {
        self.stop_telling(patience, |_| {}, &served::started::Phases::begin()).await
    }

    /// Like [`Node::stop`], telling `told` what the stop waits for that
    /// is not its own: a daemon says it where it is run. It gives besides
    /// where the stop's time went, in a sentence (`served::started::stopped`).
    pub async fn stop_saying(self, told: impl Fn(&str)) -> (Vec<String>, String) {
        let phases = served::started::Phases::begin();
        let left = self.stop_telling(PUT_AWAY, told, &phases).await;
        (left, served::started::stopped(&phases))
    }

    async fn stop_telling(
        mut self,
        patience: Duration,
        told: impl Fn(&str),
        phases: &served::started::Phases,
    ) -> Vec<String> {
        for task in &self.tasks {
            task.abort();
        }
        // A count walking the disk ends where it is and keeps nothing.
        self.app.storage.cut();
        // Stopped is when nothing listens here any more, not a moment before.
        // The folder says so first: it is this node's until its files are
        // put away, and whoever comes to it meanwhile waits for that and
        // is not told that it is being served.
        self.had.serves_no_more();
        if let Some(serving) = self.serving.take() {
            serving.abort();
            let _ = serving.await;
        }
        phases.mark("serving ended");
        self.app.terminals.stop().await;
        // Every external agent still connected is said away, once, before
        // anything else of the stop: what serving dropped as it stopped is
        // written first, and a stream that ends after writes nothing.
        self.app.agents.away_as_it_stops().await;
        phases.mark("agents said away");
        // What git is in the middle of is let come to its end first, and
        // nothing more is asked of it: stopped half way it leaves a
        // worktree half made or a lock that the next daemon meets.
        self.app.agents.settle(GIT_PATIENCE).await;
        phases.mark("git settled");
        self.app.engine.halt();
        self.app.gateway.halt();
        self.app.agents.halt();
        self.app.hosting.halt();
        phases.mark("halted");
        // A journal that shut at a place it was told keeps one thing more,
        // that the daemon stopped, and nothing else: not what was measured
        // since, which a daemon that went at that place would not have
        // written, and nothing of what may still be about of this one.
        // Nor where it shuts while that is being written: a journal that
        // has shut answers nothing, and a stop that looked a moment before
        // it shut, and then asked, waited for ever.
        let _ = self.app.journal.unless_shut(self.app.journal.flush_metrics()).await;
        let _ = self.app.journal.emit_last("system.stopped", Source::actor("system"), json!({})).await;
        phases.mark("last written");
        // Nothing of this node asks its databases anything again. Their
        // threads and files are given back now, and not when the last thing
        // that still holds the node lets go of it, which may be never.
        let opened = self.databases();
        for db in &opened {
            db.close();
        }
        // And stopped is when their files are free: a daemon started on
        // this data the moment this one has stopped opens them at once.
        // Every one of them is waited for, under one bound for them all,
        // each having been asked first: a project's whose thread waits on
        // the factory's for a run of numbers is answered by the factory's
        // ending. One that is not free when the bound runs out is said,
        // with what its thread was at.
        let put_away = async {
            for db in &opened {
                db.closed().await;
            }
        };
        let left = match tokio::time::timeout(patience, put_away).await {
            Ok(()) => Vec::new(),
            Err(_) => opened.iter().filter(|db| !db.is_closed()).map(Db::standing).collect(),
        };
        phases.mark("databases put away");
        // And stopped is when its address is free, with the folder still
        // its own meanwhile (`had` goes with this): whoever comes to it
        // then waits, as a starting node waits for the lock.
        let_go_of(self.addr, &told).await;
        phases.mark("address let go of");
        left
    }

    /// Every database this node has open, in the order they are closed
    /// in: each project's journal, the factory's own, which keeps the
    /// giver the others draw from, and then what else it opened.
    fn databases(&self) -> Vec<Db> {
        let mut all = self.app.journal.dbs();
        all.extend(self.opened.iter().cloned());
        all
    }
}

/// What answers at a node's address while it starts: ended if the start
/// fails after it began to answer, so that nothing answers there for a
/// node that never was.
struct Serving(Option<tokio::task::JoinHandle<()>>);

impl Drop for Serving {
    fn drop(&mut self) {
        if let Some(serving) = &self.0 {
            serving.abort();
        }
    }
}

/// Takes up what the daemon was doing when it stopped, saying how far it
/// has come as it goes (`resuming`): how many instances it took up.
async fn take_up(app: &App) -> Result<usize> {
    use resuming::Doing;
    // A project's folder a stop cut off in the middle of moving is where
    // it is going before anything that works in it is begun.
    folders::project_folder::take_up(&app.studio).await;
    // And a project's id that was carried as it started answers by its old id too, said in its channel.
    renamed::take_up(&app.studio).await;
    app.resuming.mark("project folders");
    // What was running is found before anything is resumed, so resumed
    // steps find their services where they left them.
    app.resuming.now(Doing::Services);
    app.hosting.resume().await?;
    app.resuming.mark("services");
    app.resuming.now(Doing::Processes);
    // A visual whose blueprint is over and never said how it came out is said failed, before anything runs again.
    let topics = topics::Topics::new(app.journal.clone(), app.studio.clone(), Some(app.engine.clone()));
    let _ = topics.left_making().await;
    app.resuming.mark("visuals");
    // A card given to an external agent is told in its box (`agents::given`), from before anything resumed gives one.
    app.agents.follow_given().await;
    let resumed = app.engine.resume().await?;
    app.resuming.mark("instances");
    // A turn left in hand whose asker was over before the daemon stopped
    // is asked for again by nobody: it is let go of before it is begun.
    app.agents.let_go_of_the_gone(&app.engine).await;
    app.resuming.now(Doing::Agents);
    app.agents.start();
    app.resuming.mark("agents");
    // A project whose work was being stopped, or started again, as the daemon went down is brought to where it was going.
    app.engine.finish_holds().await;
    // An agent added by hand before agents had a text of their own
    // is given its text, once ([`byhand::take_up`]).
    byhand::take_up(&app.engine, &app.agents).await;
    app.resuming.mark("agents added by hand");
    // A slot that has come to say otherwise of what its program may do
    // than what brings it up is set again by that ([`setup::followed`]).
    setup::followed::take_up(&app.engine, &app.agents, &app.journal, &app.studio).await;
    app.resuming.mark("agents set again");
    // An agent from before agents activated blueprints is given those its slot activates (decision 0026).
    app.agents.activate_owed(&app.engine).await;
    app.resuming.mark("what agents activate");
    setup::retired::take_up(&app.engine, &app.studio, &app.journal).await;
    app.resuming.mark("retired blueprints");
    // A project added and never set up, the daemon having stopped between the two, is set up now ([`setup::owed`]).
    setup::owed::take_up(&app.engine, &app.studio, &app.journal).await;
    app.resuming.mark("projects owed their setting up");
    // A board made by an earlier version is given the table of its
    // kinds ([`setup::kinds`]) and of its releases, empty
    // ([`setup::released`]), and a project's features become cards of
    // its board ([`setup::featured`]), before the board is grown: a card's
    // kind names a row of that table, and the cards a feature made name
    // the card it became. Kinds from before a kind had a description are
    // given one, said as such ([`setup::kinds::described`]).
    setup::kinds::take_up(&app.engine, &app.studio).await;
    setup::released::take_up(&app.engine, &app.studio).await;
    setup::featured::take_up(&app.engine, &app.studio).await;
    setup::kinds::described(&app.engine, &app.studio).await;
    // A project's fleet and board made by an earlier version are given
    // the fields they now declare, once ([`setup::grown`]).
    setup::grown::take_up(&app.engine, &app.studio, &app.journal).await;
    setup::featured::kinded(&app.engine, &app.studio).await;
    app.resuming.mark("boards");
    // Last: resumed steps for other devices are waiting by the time the
    // links come back, and this device's own hub finds it ready.
    app.gateway.start().await?;
    app.resuming.mark("devices");
    Ok(resumed)
}

/// A node that is let go of gives back what it held, stopped or not: what
/// it started is ended, and its logs, its databases and what it followed
/// are closed. A daemon that ends is a process that ends, and the system
/// takes all of it back. A node inside a process that goes on (a test's)
/// is held for ever by what it started, which holds it in turn, and with
/// it a file for each of its databases and logs and what its tasks were
/// run by. Nothing is said or written here: stopping in order is
/// [`Node::stop`], which comes here last.
impl Drop for Node {
    fn drop(&mut self) {
        self.app.terminals.halt();
        for task in &self.tasks {
            task.abort();
        }
        if let Some(serving) = &self.serving {
            serving.abort();
        }
        self.app.engine.halt();
        self.app.gateway.halt();
        self.app.agents.halt();
        self.app.hosting.halt();
        self.app.studio.halt();
        self.app.engine.logs().close();
        for db in self.databases() {
            db.close();
        }
    }
}
