//! A run as it is handed to somebody.
//!
//! A run keeps the whole event that set its handler off, and what each
//! of its steps gave. The handler heard that event as whoever applied
//! its text, who may read more than whoever now reads the run: a record
//! of a table kept private is in the runs of a handler that heard it
//! change. So a run is handed out by the question an event is
//! ([`Inner::may_hear`]): whole to whoever may be told what set it off,
//! and to anybody else without what it kept of that: what the event
//! carried, what the run and each step gave and why any of them failed.
//! That it ran, when, for which handler, by which steps and how each
//! ended is still theirs to read, with a word that says the rest is
//! kept from them (`runs::handed::KEPT_FROM`): `runs::handed`.
//!
//! A packed run in a list is asked of by that event as its archive keeps
//! it, and never by its row's, from which packing takes what says whose it
//! was (`runs::handed::Places::whole_for`, card 1869). So it says the same
//! to the same reader whole or packed, listed or alone. The rounds of a
//! pipeline (`/api/fills`) are asked of the same way ([`ToldRounds`], card
//! 1909), those that are shown and no others.
//!
//! Every route that hands a run out hands it out through [`run`] or
//! [`runs`], and a step's log is read only where [`Inner::tells_of`]
//! says so; a test of the suite reads the routes for one that does not.
//!
//! What the runner says of such a run as it goes is held where it is
//! said: it takes what the event took (`RunCx::about` in the runner),
//! and is handed out as any event is.
//!
//! And a run of a pipeline that fills a table, or of a file connected,
//! keeps the rows it wrote (a round's diff, the row its key named, a
//! file's first rows): it is whole only to whoever may also read that
//! table (`settings::fills::reads_rounds`), or the file and who asked of
//! it (`sources::reads_whole`), however public what set it off was.
//!
//! And a run whose steps acted somewhere kept from anybody (card 1076):
//! said something or asked an agent in a channel kept to its members, or
//! wrote or read rows of a table kept private (`reads`), is whole only to
//! whoever reads each such channel and table, read from what its steps
//! were decided as and gave (`runs::handed::places`). A council's session
//! that writes its ballots, or asks a seat in a seat channel, is held so,
//! and so is any blueprint of anybody's own that does the same.
//!
//! And a run whose steps waited for something and heard it (`wait` with an
//! `event`, card 1845) keeps that event whole, heard as whoever applied it:
//! it is whole only to whoever may be told each, asked as what set a run
//! off is ([`Inner::may_hear`]). One that cannot be read keeps the run from
//! everybody, elevated or not, since nothing says whose words it holds.
//!
//! And a run whose steps cannot be read back from its project's archive
//! (`runs::handed::unread`, card 1855) says neither where it acted nor
//! what it heard: it is kept from everybody, and says why. What is left of
//! it (what it came to, why it failed, its steps' logs) is shown to one who
//! holds every scope there is and opens everything, elevated now: the
//! owner, who is told so while they are not.
//!
//! And each event a run keeps, what set it off and what it waited for, is
//! handed out as an event is read out of the journal: one kept by a
//! program from before that names a project's file, or a channel's
//! document, is handed without where it is (`runs::handed::retold`,
//! `studio::attachments::unnamed`), to everybody. The row is not written.
//!
//! What is not held here is what any other behaviour does with what it
//! heard: an instance's state, what it started and with which params,
//! and what its own events say (an `emit` step, an action's) are its
//! applier's to have said.

use std::collections::{HashMap, HashSet};

use kernel::{BoxFut, Error, Principal, PrincipalKind};
use runner::RunInfo;
use serde_json::{Value, json};
use talk::kept::EVERYTHING;

use crate::state::Inner;

use runs::handed::{ONCE_ELEVATED, Places, handed, retold, unread, whole_for};

/// What has been asked of one reader's reading the places runs acted in,
/// so that a list of runs asks of each place once.
#[derive(Default)]
struct Asked {
    /// The kept channels they do not read, once asked.
    kept_from: Option<HashSet<String>>,
    /// The channel each message was said in, or nothing where it is gone.
    messages: HashMap<String, Option<String>>,
    /// Whether they read each table, by its project and name.
    tables: HashMap<(String, String), bool>,
    /// Each instance's project, and whether they read the rows it wrote where it is a pipeline's.
    instances: HashMap<String, (bool, String)>,
}

/// Whether `who` is shown what is left of a run whose steps cannot be read back (`Places::why`): a person's own
/// session, elevated now, that holds every scope there is and opens everything, since which channels and tables it was
/// of cannot be asked. Being the owner is not enough, and a key, an agent or a request asked inside another is never
/// elevated.
fn reads_what_is_left(who: &Principal) -> bool {
    let session = who.kind == PrincipalKind::User && who.key.is_none();
    session && who.can(EVERYTHING) && who.holds_all()
}

/// The rounds of a pipeline as `.1` is told them ([`Inner::told_of`]).
pub struct ToldRounds<'a>(pub &'a Inner, pub &'a Principal);

impl settings::fills::Told for ToldRounds<'_> {
    fn whole<'a>(&'a self, rounds: &'a [&'a RunInfo]) -> BoxFut<'a, HashSet<String>> {
        Box::pin(self.0.told_of(self.1, rounds))
    }
}

impl Inner {
    /// Which of `runs`, the rounds of a pipeline as their rows, `who` may be
    /// told the event that set off, where one did: by that event as the row
    /// has it, and of a packed run, whose row does not say whose it was, as
    /// its archive keeps it (`Places::whole_for`, card 1909). A packed run
    /// that does not read back is told to nobody. Only the event is asked
    /// for here, not where the steps acted: that is [`Inner::tells_of`] and
    /// [`runs`], which judge each run that is handed out itself.
    async fn told_of(&self, who: &Principal, runs: &[&RunInfo]) -> HashSet<String> {
        let packed = runs.iter().copied().filter(|run| run.archived.is_some());
        let places = self.engine.places(packed).await.unwrap_or_default();
        let hears = |event: &kernel::Event| self.may_hear(who, event);
        let whole = runs.iter().filter(|run| match places.get(&run.id) {
            Some(places) => places.why.is_none() && places.whole_for(run, hears),
            None => run.archived.is_none() && whole_for(run, hears),
        });
        whole.map(|run| run.id.clone()).collect()
    }

    /// Whether `who` reads all of `run`: may be told the event that set it
    /// off, and reads the rows it wrote where it is of a pipeline that
    /// fills a table or a file connected (`settings::fills::reads_rounds`, `sources::reads_whole`),
    /// every kept channel and private table its steps acted in, and all
    /// they waited for and heard.
    pub async fn tells_of(&self, who: &Principal, run: &RunInfo) -> bool {
        let Ok(places) = self.engine.places(std::slice::from_ref(run)).await else { return false };
        let Some(places) = places.get(&run.id) else { return false };
        self.reads_all_of(who, run, places, &mut Asked::default()).await
    }

    /// What is said to `who`, whom `run` is kept from, where its steps cannot be read back and `who` is shown what is
    /// left of it once elevated: nothing to anybody else. `asked` is of `who` as they are once elevated.
    async fn once_elevated(&self, who: &Principal, run: &RunInfo, asked: &mut Asked) -> Option<String> {
        let why = unread(run).filter(|_| who.holds_back(EVERYTHING))?;
        let once = Principal {
            scopes: [who.scopes.clone(), who.held_back.clone()].concat(),
            held_back: Vec::new(),
            ..who.clone()
        };
        let left = Places { why: Some(why.to_string()), ..Places::default() };
        self.reads_all_of(&once, run, &left, asked).await.then(|| {
            format!(
                "What is left of this run is shown to you with elevated access (`{EVERYTHING}`). Confirm it's you \
                 (your password in the client, or the command line's `elevate` in a terminal on this machine) and \
                 ask again"
            )
        })
    }

    /// Why what a step of `run` printed is not read by `who`, whom the run is kept from: in the words for a run that
    /// is not there, or, where its steps cannot be read back, why, as the run itself says to whoever reads it.
    pub async fn keeps_logs(&self, who: &Principal, run: &RunInfo) -> Error {
        let Some(why) = unread(run) else {
            return Error::not_found(format!("there is no run `{}`", run.id));
        };
        let said = format!("what the steps of run `{}` printed is kept from everybody: {why}", run.id);
        match self.once_elevated(who, run, &mut Asked::default()).await {
            Some(once) => Error::elevate(format!("{said}. {once}")),
            None => Error::not_found(said),
        }
    }

    /// Whether `who` may be told what set `run` off, asked of that event as it was (`Places::whole_for`), and reads
    /// what `run` did: the rows its instance wrote where it is a pipeline's, each place its steps acted in (`places`)
    /// that is kept from anybody, and what they heard there.
    async fn reads_all_of(&self, who: &Principal, run: &RunInfo, places: &Places, asked: &mut Asked) -> bool {
        if !places.whole_for(run, |event| self.may_hear(who, event)) {
            return false;
        }
        if !asked.instances.contains_key(&run.instance) {
            let read = match self.engine.process(&run.instance).await {
                Ok(one) => {
                    let rows = settings::fills::reads_rounds(&self.studio, &one, who).await
                        && sources::reads_whole(&self.studio, &one, who).await;
                    (rows, one.project.unwrap_or_default())
                }
                Err(_) => (false, String::new()),
            };
            asked.instances.insert(run.instance.clone(), read);
        }
        let (rows, project) = asked.instances[&run.instance].clone();
        rows && self.reads_places_of(who, places, &project, asked).await
    }

    /// Whether `who` may be told all that a run's steps waited for and heard, and reads every channel kept to its
    /// members and every table kept private that they acted in (`places`), `project` being its instance's. What
    /// cannot be read is not taken for a place open to all, nor for nothing heard. An event that cannot be read keeps
    /// the run from everybody, whoever asks: its words are in the steps, and may be of somebody's own inbox. Steps
    /// that cannot be read back keep it from whoever is not shown what is left ([`reads_what_is_left`]).
    async fn reads_places_of(
        &self,
        who: &Principal,
        places: &Places,
        project: &str,
        asked: &mut Asked,
    ) -> bool {
        if places.unread || !places.heard.iter().all(|event| self.may_hear(who, event)) {
            return false;
        }
        if places.why.is_some() && !reads_what_is_left(who) {
            return false;
        }
        let channels = &self.studio.channels;
        if channels.keeps_any() && !(places.channels.is_empty() && places.messages.is_empty()) {
            let mut named: Vec<String> = places.channels.iter().cloned().collect();
            for message in &places.messages {
                if !asked.messages.contains_key(message) {
                    let own = studio::Channels::daemon(
                        "which channel a run's step went on with a conversation of, so that a run that acted in a \
                         kept channel is handed whole only to who reads it",
                    );
                    let said = channels.message(&own, message).await.ok().map(|said| said.channel);
                    asked.messages.insert(message.clone(), said);
                }
                named.extend(asked.messages[message].clone());
            }
            let kept: Vec<String> = named.into_iter().filter(|one| channels.is_kept(one)).collect();
            if !kept.is_empty() {
                if asked.kept_from.is_none() {
                    let Ok(from) = channels.kept_from(Some(who)).await else { return false };
                    asked.kept_from = Some(from);
                }
                let from = asked.kept_from.as_ref().expect("asked just now");
                if kept.iter().any(|one| from.contains(one)) {
                    return false;
                }
            }
        }
        for (at, table) in &places.tables {
            let at = if at.is_empty() { project } else { at };
            let key = (at.to_string(), kernel::text::slug(table));
            if !asked.tables.contains_key(&key) {
                let reads = match self.studio.collections.find(&key.0, &key.1).await {
                    Ok(Some(found)) if found.reads.is_some() => found.may_read(who).is_ok(),
                    Ok(_) => true,
                    Err(_) => false,
                };
                asked.tables.insert(key.clone(), reads);
            }
            if !asked.tables[&key] {
                return false;
            }
        }
        true
    }
}

/// `run` as `who` is handed it.
pub async fn run(app: &Inner, who: &Principal, run: RunInfo) -> Value {
    let all = app.tells_of(who, &run).await;
    let once = match all {
        true => None,
        false => app.once_elevated(who, &run, &mut Asked::default()).await,
    };
    // Judged before anything is taken away, and set after (card 904).
    let tracks = app.engine.tracks(&run, app.journal.now_ms()).await;
    let mut handed = hand(app, run, all, once);
    logged(app, &mut handed);
    runs::track::set(&mut handed, tracks);
    handed
}

/// Says of each step of a run handed alone whether it wrote anything to
/// its log (`logged`), so that a page offers to open a step's log only
/// where there is one, and reads none to learn so. A run kept from its
/// reader refuses its logs, and says nothing of them.
fn logged(app: &Inner, handed: &mut Value) {
    if handed.get("kept_from").is_some() {
        return;
    }
    let Some(run) = handed["id"].as_str().map(str::to_string) else { return };
    let Some(steps) = handed.get_mut("steps").and_then(Value::as_array_mut) else { return };
    for step in steps {
        let Some(name) = step["step"].as_str() else { continue };
        // A step's log is the runner's, kept as `<run>.<step>`, as the route that reads it says.
        let holds = app.engine.logs().holds(journal::logs::RUNS, &format!("{run}.{name}"));
        step["logged"] = json!(holds);
    }
}

/// `run` handed whole, or not, as it was judged ([`Inner::reads_all_of`]). Never judged here: a packed run of a list
/// is its row, which cannot say who may read it.
fn hand(app: &Inner, mut run: RunInfo, whole: bool, once: Option<String>) -> Value {
    let finished = run.finished;
    if whole {
        // As the event routes read an event out, for every reader: what a program from before kept of it is not told.
        retold(&mut run, |event| studio::attachments::unnamed(&event.topic, &event.data));
    }
    let mut handed = handed(run, whole);
    if let Some(once) = once.filter(|_| !whole) {
        handed[ONCE_ELEVATED] = json!(once);
    }
    // What its steps printed may have been let go after so many days.
    if let Some(said) = app.engine.let_go_said(finished) {
        handed["let_go"] = json!(said);
    }
    handed
}

/// Each of `runs` as `who` is handed it, each instance and each place asked of once.
pub async fn runs(app: &Inner, who: &Principal, runs: Vec<RunInfo>) -> Vec<Value> {
    // What is asked of them as they are, and as they are once elevated.
    let (mut asked, mut asked_once) = (Asked::default(), Asked::default());
    // Where each acted, read for all of them at once: what cannot be read is kept from them all.
    let places = app.engine.places(&runs).await.unwrap_or_default();
    let mut handed = Vec::with_capacity(runs.len());
    for mut one in runs {
        let acted = places.get(&one.id);
        // A run listed is its row alone: that its steps do not read back was found just now, and is said of it.
        let why = acted.and_then(|acted| acted.why.clone());
        if let (Some(why), Some(archived)) = (why, one.archived.as_mut()) {
            archived.unread = Some(why);
        }
        let all = match acted {
            Some(acted) => app.reads_all_of(who, &one, acted, &mut asked).await,
            None => false,
        };
        let once = match all {
            true => None,
            false => app.once_elevated(who, &one, &mut asked_once).await,
        };
        handed.push(hand(app, one, all, once));
    }
    handed
}
