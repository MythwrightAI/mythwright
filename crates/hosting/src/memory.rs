//! The memory of what the factory starts, held to a limit by the system
//! (card 1519): everything it starts together, and each thing it starts (an
//! agent's turn, a step, a service, a page's block of code) with all that
//! starts in turn. A wall says what a program may read and write, and nothing
//! of how much it may use: one agent running many copies of a test took a
//! machine's whole memory, and the machine went down with the daemon on it.
//!
//! **What holds it.** On Linux a control group, which counts everything a
//! program and its children use, shared memory too. The factory has one unit
//! of the user's own service manager, handed over to it (`Delegate`), and in it
//! a group for what it starts (`work`) and one for each thing there. The daemon
//! is in none of them, so it is never what is ended. Past a limit the system
//! ends what uses the most of what is in that group, and nothing outside it.
//! Nothing is swapped out to get round a limit.
//!
//! **Where there is no such thing** (macOS, Windows, a Linux with no such
//! service manager or one that hands no memory over) nothing is held, and
//! that is said in a sentence wherever the limits are shown
//! ([`Standing::why`]).
//!
//! **It is against accident.** A program behind a wall cannot reach its group.
//! One with no wall runs as whoever runs the daemon, and could leave it.
//!
//! The unit is made as the first program is started, and is there for as long
//! as anything is in it: a process of the factory's own that waits
//! ([`holds`]) for as long as the daemon lives, and whatever outlives the
//! daemon, which the next one finds there and holds to the same limits.

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::ffi::OsStr;
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use journal::Journal;
use kernel::memory::{Held, OnFailure, Past, Said, held, sentence, size};
use kernel::spent::{Owner, Part};
use kernel::{Error, Result, Source};
use serde::Serialize;
use serde_json::{Value, json};
use tokio::task::AbortHandle;

use crate::watch::Watch;

/// The word this program is started with to keep the factory's unit there.
pub const HOLDS: &str = "holds";

/// Where what somebody said is kept.
const KEPT_AS: (&str, &str) = ("factory", "memory");

/// Says, to a daemon started by a test, that it holds nobody to a limit.
const SAYS: &str = "MEMORY_LIMITS";

/// The service manager's programs, by where they are: never along `PATH`.
const RUN: &str = "/usr/bin/systemd-run";
const BUS: &str = "/usr/bin/busctl";

/// How long the service manager is waited for before nothing is held.
const PATIENCE: Duration = Duration::from_secs(5);

/// What is made free beyond what is needed as a limit is made less, so that what a program still gives back as it ends
/// does not count.
const ROOM: u64 = 16 * 1024 * 1024;

/// How many of the programs ended last are kept to be shown.
const SHOWN: usize = 20;

/// Is the process that keeps the factory's unit there: says that it is in
/// it, and waits until the daemon lets go of its input, or is gone.
pub fn holds() -> i32 {
    println!("{HOLDS}");
    let _ = std::io::stdin().lock().read_to_end(&mut Vec::new());
    0
}

/// A program ended for lack of memory.
#[derive(Clone, Debug, Serialize)]
pub struct Ended {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn: Option<String>,
    pub at: i64,
    pub part: &'static str,
    pub name: String,
    pub project: Option<String>,
    pub said: String,
}

/// How the limits stand.
#[derive(Clone, Debug, Serialize)]
pub struct Standing {
    /// What somebody said: `usual`, `none` or an amount, of each.
    pub all: String,
    pub each: String,
    pub on_failure: &'static str,
    /// What is held, in bytes, and as a person reads it; nothing where none is.
    pub held: Amounts,
    /// What the usual comes to here.
    pub usual: Amounts,
    /// The machine's memory, in bytes.
    pub machine: u64,
    /// What everything the factory started uses now, in bytes.
    pub used: Option<u64>,
    /// Why nothing is held, where nothing can be.
    pub why: Option<String>,
    /// What was ended for lack of memory since the daemon started, the last first.
    pub ended: Vec<Ended>,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Amounts {
    pub all: Option<u64>,
    pub each: Option<u64>,
}

impl From<Held> for Amounts {
    fn from(held: Held) -> Amounts {
        Amounts { all: held.all, each: held.each }
    }
}

/// The limits of one factory. What is not told to hold any ([`Memory::begin`])
/// holds none: a factory that is its own test.
#[derive(Clone, Default)]
pub struct Memory {
    inner: Arc<Mutex<State>>,
}

#[derive(Default)]
struct State {
    /// What is needed to hold anything, once the factory has said to.
    on: Option<On>,
    said: Said,
    /// Why nothing is held.
    why: Option<String>,
    failures: BTreeSet<String>,
    unit: Option<Unit>,
    preparing: HashSet<PathBuf>,
    placed: HashMap<u32, Placed>,
    ended: VecDeque<Ended>,
    tasks: Vec<AbortHandle>,
}

#[derive(Clone)]
struct On {
    journal: Journal,
    watch: Watch,
    /// What the factory's unit is called.
    name: String,
    machine: u64,
    /// What whoever started the daemon holds it to, where they do.
    outer: Option<u64>,
}

/// The factory's unit.
struct Unit {
    /// Its group's folder.
    at: PathBuf,
    /// The process that keeps it there; it ends as this is let go of.
    _holder: Option<Child>,
    make: fn(&Path) -> std::io::Result<()>,
}

/// A program that was placed.
struct Placed {
    turn: Option<String>,
    /// Its group's folder.
    at: PathBuf,
    owner: Option<Owner>,
    /// How many programs of it were ended for lack of memory, and how often it went past its own limit.
    killed: u64,
    past: u64,
    /// It was held to less than its own limit, to bring everything under the one for all ([`State::hold`]).
    for_all: bool,
    said: Option<String>,
}

impl Memory {
    /// Holds what is started from here on, as was said and kept, for the
    /// factory whose running programs' files are in `run_dir`; and what an
    /// earlier daemon started and left running, which is found where it was.
    pub async fn begin(&self, journal: &Journal, watch: &Watch, run_dir: &Path) {
        let kept = journal.kv_get(KEPT_AS.0, KEPT_AS.1).await.ok().flatten().unwrap_or(Value::Null);
        let found = {
            let mut state = self.inner.lock().expect("memory lock");
            state.said = Said::read(&kept);
            let on = On {
                journal: journal.clone(),
                watch: watch.clone(),
                name: format!("{}-{}.scope", brand::CLI, kernel::text::revision(&run_dir.to_string_lossy())),
                machine: machine(),
                outer: outer(),
            };
            let at = groups().map(|at| at.join("app.slice").join(&on.name));
            state.why = refused();
            state.on = Some(on);
            state.why.is_none() && at.is_some_and(|at| at.is_dir())
        };
        if found {
            self.take_up();
        }
    }

    /// Use a group already delegated to the caller, with its own way to
    /// create child groups. The suite supplies ordinary directories here.
    pub fn delegated(journal: &Journal, at: PathBuf, make: fn(&Path) -> std::io::Result<()>) -> Self {
        let on = On {
            journal: journal.clone(),
            watch: Watch::new(),
            name: String::new(),
            machine: machine(),
            outer: None,
        };
        let unit = Unit { at, _holder: None, make };
        let state = State { on: Some(on), unit: Some(unit), ..State::default() };
        Self { inner: Arc::new(Mutex::new(state)) }
    }

    /// How the limits stand.
    pub fn standing(&self) -> Standing {
        let state = self.inner.lock().expect("memory lock");
        let (machine, outer) = state.on.as_ref().map_or((machine(), None), |on| (on.machine, on.outer));
        Standing {
            all: state.said.all.said(),
            each: state.said.each.said(),
            on_failure: state.said.on_failure.said(),
            held: if state.failures.is_empty() { state.held() } else { Held::default() }.into(),
            usual: held(Said::default(), machine, outer).into(),
            machine,
            used: state.unit.as_ref().and_then(|unit| number(&unit.at.join("work/memory.current"))),
            why: state.failure().or_else(|| state.why.clone()),
            ended: state.ended.iter().rev().cloned().collect(),
        }
    }

    /// What `asked` says of the limits (`{ "all": "12 GB", "each": "usual" }`),
    /// held at once for what runs already, and kept for the next start.
    pub async fn change(&self, asked: &Value, by: Source) -> Result<Standing> {
        let (journal, said) = {
            let state = self.inner.lock().expect("memory lock");
            let on = state
                .on
                .as_ref()
                .ok_or_else(|| Error::unavailable("this factory holds no limit on memory"))?;
            (on.journal.clone(), state.said.changed(asked).map_err(Error::invalid)?)
        };
        let kept = said.kept();
        let data = kept.clone();
        journal
            .write(move |writing| {
                writing.keep(KEPT_AS.0, KEPT_AS.1, &kept)?;
                writing.say("system.memory", by, data)
            })
            .await?;
        {
            let mut state = self.inner.lock().expect("memory lock");
            state.said = said;
            // Asked again, in case what kept them from being held was passing.
            if state.unit.is_none() {
                state.why = refused();
            }
            state.hold();
        }
        Ok(self.standing())
    }

    /// Verify both limits before the caller starts the program.
    pub fn prepare(&self) -> std::result::Result<Prepared, String> {
        self.reserve(None)
    }

    /// A kept wrapper waits for permission to start and already has a pid.
    pub(crate) fn reserve(&self, wrapper: Option<u32>) -> std::result::Result<Prepared, String> {
        let mut state = self.inner.lock().expect("memory lock");
        let group = state.prepare(wrapper)?;
        if let Some(group) = &group {
            state.preparing.insert(group.at.clone());
        }
        Ok(Prepared { memory: self.clone(), group })
    }

    /// Says whose the program numbered `pid` is.
    pub fn owns(&self, pid: u32, owner: &Owner) {
        self.owned(pid, owner, None);
    }

    pub(crate) fn owned(&self, pid: u32, owner: &Owner, turn: Option<&str>) {
        if let Some(placed) = self.inner.lock().expect("memory lock").placed.get_mut(&pid) {
            placed.turn = turn.map(str::to_owned);
            placed.owner = Some(owner.clone());
        }
    }

    /// Why something of the program numbered `pid` was ended, where it was
    /// for lack of memory: for whoever says how the program ended.
    pub fn ended(&self, pid: u32) -> Option<String> {
        let mut state = self.inner.lock().expect("memory lock");
        let news = state.look(pid);
        let said = state.placed.get(&pid)?.said.clone();
        let on = state.on.clone();
        drop(state);
        say(on, news);
        said
    }

    /// What one thing the factory starts may use, as a person reads it (`10 GB`): what an agent is told of. Nothing
    /// where no limit is held.
    pub fn most(&self) -> Option<String> {
        let state = self.inner.lock().expect("memory lock");
        if state.on.is_none() || state.why.is_some() || !state.failures.is_empty() {
            return None;
        }
        let held = state.held();
        held.each.or(held.all).map(size)
    }

    /// Stops following, without ending anything: what outlives the daemon is
    /// held to the same limits without it.
    pub(crate) fn halt(&self) {
        let mut state = self.inner.lock().expect("memory lock");
        for task in state.tasks.drain(..) {
            task.abort();
        }
        state.unit = None;
        state.on = None;
    }

    /// Takes up what an earlier daemon left in the factory's unit.
    fn take_up(&self) {
        let mut found = Vec::new();
        {
            let mut state = self.inner.lock().expect("memory lock");
            let Some(on) = state.on.clone() else { return };
            let Some(work) = state.unit().map(|unit| unit.at.join("work")) else { return };
            for group in fs::read_dir(&work).into_iter().flatten().flatten() {
                let at = group.path();
                let name = group.file_name().to_string_lossy().into_owned();
                // New groups exist before the process has a number. Older
                // daemons put the number in the name.
                let pid = if name.starts_with("start_") {
                    let members = fs::read_to_string(at.join("cgroup.procs")).unwrap_or_default();
                    let leader = members
                        .lines()
                        .filter_map(|line| line.parse::<u32>().ok())
                        .min_by_key(|pid| crate::proc::identity(*pid).unwrap_or(u64::MAX));
                    if leader.is_none() {
                        let _ = fs::remove_dir(&at);
                    }
                    leader
                } else {
                    name.strip_prefix('p').and_then(|rest| rest.split('-').next()?.parse::<u32>().ok())
                };
                let Some(pid) = pid.filter(|_| at.is_dir()) else { continue };
                // What it came to under the daemon before is that one's to have said.
                let (killed, past) = (count(&at, "oom_kill"), count(&at, "oom"));
                state.placed.insert(
                    pid,
                    Placed {
                        at: at.clone(),
                        owner: None,
                        turn: None,
                        killed,
                        past,
                        for_all: false,
                        said: None,
                    },
                );
                found.push((on.clone(), pid, at));
            }
            state.hold();
        }
        for (on, pid, at) in found {
            self.follow(on, pid, at);
        }
    }

    /// Follows one group until nothing is in it: told by the system as
    /// something in it is ended for lack of memory, and as the last goes.
    fn follow(&self, on: On, pid: u32, at: PathBuf) {
        let memory = self.clone();
        let task = tokio::spawn(async move {
            let (events, populated) = (at.join("memory.events"), at.join("cgroup.events"));
            let mut changes = on.watch.files(&[&events, &populated]).or_looking_slowly();
            loop {
                // Read the kill count after observing an empty group. Otherwise
                // the last process could die between the two reads, unseen.
                let empty = counted(&populated, "populated") != Some(1);
                let news = memory.inner.lock().expect("memory lock").look(pid);
                say(Some(on.clone()), news);
                if empty {
                    break;
                }
                changes.next().await;
            }
            // The most it used, read before its group goes.
            let most = number(&at.join("memory.peak"));
            let owner = memory.inner.lock().expect("memory lock").over(pid, &at);
            on.watch.leave(&at);
            let part = owner.as_ref().map_or("program", |owner| word(owner.part));
            if let Some(most) = most {
                on.journal.measure("memory.most_bytes", &[("part", part)], most as f64, true);
            }
        });
        let mut state = self.inner.lock().expect("memory lock");
        state.tasks.retain(|task| !task.is_finished());
        state.tasks.push(task.abort_handle());
    }
}

/// Says each program that was ended, as an event the owner may be told of.
fn say(on: Option<On>, news: Option<Ended>) {
    let (Some(on), Some(news)) = (on, news) else { return };
    tokio::spawn(async move {
        let mut data = json!({ "part": news.part, "name": news.name, "said": news.said });
        if let Some(turn) = news.turn {
            data["turn"] = json!(turn);
        }
        if let Some(project) = &news.project {
            data["project"] = json!(project);
        }
        let _ = on.journal.emit("memory.ended", Source::actor("system"), data).await;
    });
}

impl State {
    fn held(&self) -> Held {
        match &self.on {
            Some(on) if self.why.is_none() => held(self.said, on.machine, on.outer),
            _ => Held::default(),
        }
    }

    /// The factory's unit, made now where it is not there.
    fn unit(&mut self) -> Option<&Unit> {
        if self.unit.is_none() && self.why.is_none() {
            let on = self.on.as_ref()?;
            match Unit::made(&on.name) {
                Ok(unit) => self.unit = Some(unit),
                Err(why) => {
                    self.why = Some(format!("the system's service manager would not hold them: {why}"));
                    let data = json!({
                        "what": "limits on memory", "reason": why,
                        "effect": "what the factory starts may use all of the machine's memory",
                    });
                    let journal = on.journal.clone();
                    tokio::spawn(async move {
                        let _ = journal.emit("system.degraded", Source::actor("system"), data).await;
                    });
                }
            }
        }
        self.unit.as_ref()
    }

    /// Writes down the limits for everything there is now.
    ///
    /// A limit for all made less than is used is come to by the one thing that uses the most, held to what is left for
    /// it, and then the next: written at once, the system ends one program after another of anything there until it is
    /// under, and looks again before what the first held is given back. One that uses next to nothing is let be, as
    /// ending it gives nothing back: what is left then is in files kept in memory by what has ended, and the limit is
    /// what is used until they are gone.
    fn hold(&mut self) {
        let mut failures = BTreeSet::new();
        self.apply_limits(&mut failures);
        self.report(failures);
    }

    fn apply_limits(&mut self, failures: &mut BTreeSet<String>) {
        let held = self.held();
        let Some(unit) = &self.unit else { return };
        let work = unit.at.join("work");
        let mut apply = |at: &Path, bytes| {
            if let Err(why) = limit(at, bytes) {
                failures.insert(why);
            }
        };
        let used = |at: &Path| number(&at.join("memory.current")).unwrap_or(0);
        if let Some(all) = held.all {
            let mut most: Vec<(u64, &mut Placed)> =
                self.placed.values_mut().map(|placed| (used(&placed.at), placed)).collect();
            most.sort_by_key(|(used, _)| std::cmp::Reverse(*used));
            for (uses, placed) in most {
                let now = used(&work);
                if now <= all || uses < ROOM {
                    break;
                }
                placed.for_all = true;
                apply(&placed.at, Some(uses.saturating_sub(now - all + ROOM)));
            }
        }
        apply(&work, held.all.map(|all| all.max(used(&work))));
        for placed in self.placed.values() {
            // Ended programs can still be asked why they ended.
            if !matches!(placed.at.try_exists(), Ok(false)) {
                apply(&placed.at, held.each);
            }
        }
        for at in &self.preparing {
            apply(at, held.each);
        }
    }

    fn failure(&self) -> Option<String> {
        let reason = self.failures.first()?;
        let effect = match self.said.on_failure {
            OnFailure::Refuse => "New work is refused",
            OnFailure::Warn => "Work may run without a verified limit",
        };
        Some(format!("The memory limit could not be verified because {reason}. {effect}."))
    }

    // Compare complete attempts. A successful retry of the shared limit
    // alone says nothing about whether the new program's limit recovered.
    fn report(&mut self, failures: BTreeSet<String>) {
        let Some(on) = &self.on else { return };
        let policy = self.said.on_failure.said();
        for reason in failures.difference(&self.failures) {
            let journal = on.journal.clone();
            journal.measure("memory.unheld", &[("on_failure", policy)], 1.0, false);
            let data = json!({"reason": reason, "on_failure": policy});
            tokio::spawn(async move {
                let _ = journal.emit("memory.unheld", Source::actor("system"), data).await;
            });
        }
        self.failures = failures;
    }

    fn prepare(&mut self, wrapper: Option<u32>) -> std::result::Result<Option<Group>, String> {
        let Some(on) = self.on.clone() else { return Ok(None) };
        let first = self.unit.is_none();
        let Some(unit) = self.unit() else { return Ok(None) };
        let (root, make) = (unit.at.clone(), unit.make);
        let work = root.join("work");
        let held = self.held();
        let mut failures = BTreeSet::new();
        if first || !self.failures.is_empty() {
            self.apply_limits(&mut failures);
        } else if let Some(all) = held.all {
            // Reapply the requested ceiling as memory is released.
            let now = number(&work.join("memory.current")).unwrap_or(0);
            if let Err(why) = limit(&work, Some(all.max(now))) {
                failures.insert(why);
            }
        }
        if !failures.is_empty() && self.said.on_failure == OnFailure::Refuse {
            self.report(failures);
            return Err(self.failure().expect("failed shared limit"));
        }
        let name = match wrapper {
            Some(pid) => format!("p{pid}-{}", crate::proc::identity(pid).unwrap_or(0)),
            None => kernel::id::new("start", on.journal.now_ms()),
        };
        let at = work.join(&name);
        if let Err(err) = make(&at) {
            failures.insert(format!("the program's group could not be made ({err})"));
            self.report(failures);
            self.allowed()?;
            return Ok(None);
        }
        let group = Group { root, name, at };
        if let Err(why) = limit(&group.at, held.each) {
            failures.insert(why);
        }
        self.report(failures);
        if let Err(why) = self.allowed() {
            let _ = fs::remove_dir(&group.at);
            return Err(why);
        }
        Ok(Some(group))
    }

    fn allowed(&self) -> std::result::Result<(), String> {
        match (self.failure(), self.said.on_failure) {
            (Some(why), OnFailure::Refuse) => Err(why),
            _ => Ok(()),
        }
    }

    fn place(&mut self, pid: u32, group: &Group) -> Option<(On, PathBuf)> {
        let on = self.on.clone()?;
        let Group { root, name, at } = group;
        let within = format!("/work/{name}");
        if attached(root, &on.name, &within, &[pid]).is_err() {
            // It ended before it was placed, or may not be moved: it goes on as it is.
            return None;
        }
        // What it started in the moment before: it is moved until nothing of it is left outside. What something in
        // the group starts is in the group.
        for _ in 0..16 {
            let outside: Vec<u32> =
                below(pid).into_iter().filter(|one| group_of(*one).is_some_and(|its| its != *at)).collect();
            if outside.is_empty() || attached(root, &on.name, &within, &outside).is_err() {
                break;
            }
        }
        self.placed.insert(
            pid,
            Placed {
                at: at.clone(),
                owner: None,
                turn: None,
                killed: 0,
                past: 0,
                for_all: false,
                said: None,
            },
        );
        Some((on, at.clone()))
    }

    /// Whether more of `pid`'s programs were ended since this was last asked:
    /// what is to be said of it, where they were.
    fn look(&mut self, pid: u32) -> Option<Ended> {
        let held = self.held();
        let at = self.on.as_ref()?.journal.now_ms();
        let placed = self.placed.get_mut(&pid)?;
        let (killed, past) = (count(&placed.at, "oom_kill"), count(&placed.at, "oom"));
        if killed <= placed.killed {
            return None;
        }
        let which = if past > placed.past && !placed.for_all { Past::Each } else { Past::All };
        (placed.killed, placed.past, placed.for_all) = (killed, past, false);
        let limit = if which == Past::Each { held.each } else { held.all };
        let owner = placed.owner.clone();
        let (part, name, project) = match owner {
            Some(owner) => (word(owner.part), owner.name, owner.project),
            None => ("program", "a program the factory started".to_string(), None),
        };
        let whose = match part {
            "turn" => format!("{name}'s turn"),
            "program" => name.clone(),
            part => format!("the {part} {name}"),
        };
        let mut said = sentence(&whose, which, limit);
        // Read the peak while the group still exists, even if only a child died.
        if let Some(peak) = number(&placed.at.join("memory.peak")) {
            said.push_str(&format!(". The peak for {whose} was {}", size(peak)));
        }
        placed.said = Some(said.clone());
        let ended = Ended { turn: placed.turn.clone(), at, part, name, project, said };
        self.ended.push_back(ended.clone());
        while self.ended.len() > SHOWN {
            self.ended.pop_front();
        }
        Some(ended)
    }

    /// Nothing is left of `pid`'s: its group goes. What was said of it is kept
    /// for whoever asks how it ended.
    fn over(&mut self, pid: u32, at: &Path) -> Option<Owner> {
        let _ = fs::remove_dir(at);
        let placed = self.placed.get(&pid).filter(|placed| placed.at == at)?;
        let owner = placed.owner.clone();
        if placed.said.is_none() {
            self.placed.remove(&pid);
        }
        // One whose programs were ended stays to be asked of, and no more than are shown.
        let gone: Vec<u32> =
            self.placed.iter().filter(|(_, one)| !one.at.exists()).map(|(pid, _)| *pid).collect();
        for pid in gone.iter().take(gone.len().saturating_sub(SHOWN)) {
            self.placed.remove(pid);
        }
        owner
    }
}

impl Unit {
    /// The factory's unit, with a process of the factory's own in it: made,
    /// or, where something of an earlier daemon is in it still, joined.
    fn made(name: &str) -> std::result::Result<Unit, String> {
        let own = crate::wrapped::own()?;
        let slice = "--slice=app.slice";
        let unit = format!("--unit={name}");
        let asked = |more: &[&str]| {
            let words =
                ["--user", "--scope", "--quiet", "--collect", slice, &unit, "--property=Delegate=yes"];
            let words = words.iter().chain(more).map(OsStr::new).chain([own.as_os_str(), OsStr::new(HOLDS)]);
            waiting(asking(RUN).args(words))
        };
        // One thing ended for lack of memory is not the end of the rest. A service manager from before it had a say in
        // that ends nothing else, and does not know the word.
        let mut made = asked(&["--property=OOMPolicy=continue"]);
        if made.as_ref().is_err_and(|why| why.contains("OOMPolicy")) {
            made = asked(&[]);
        }
        if made.is_err() {
            // It is there already: what is in it outlived the daemon that made it.
            let at = groups().map(|at| at.join("app.slice").join(name)).filter(|at| at.is_dir());
            if let Some(at) = at {
                let holder = waiting(Command::new(own).env_clear().arg(HOLDS))?;
                let _ = fs::create_dir(at.join("hold"));
                made = attached(&at, name, "/hold", &[holder.id()]).map(|()| holder);
            }
        }
        let holder = made?;
        let its = group_of(holder.id()).ok_or("where it is kept could not be read")?;
        let at = match its.file_name().is_some_and(|last| last == "hold") {
            true => its.parent().map(Path::to_path_buf).unwrap_or(its),
            false => its,
        };
        if at.file_name() != Some(OsStr::new(name)) {
            return Err(format!("it was put in {} and not in a unit of its own", at.display()));
        }
        let wrong = |err: std::io::Error| format!("its group could not be arranged: {err}");
        for folder in ["hold", "work"] {
            if !at.join(folder).is_dir() {
                fs::create_dir(at.join(folder)).map_err(wrong)?;
            }
        }
        // Nothing may be in a group that holds groups with limits of their own.
        fs::write(at.join("hold/cgroup.procs"), holder.id().to_string()).map_err(wrong)?;
        for folder in [at.clone(), at.join("work")] {
            fs::write(folder.join("cgroup.subtree_control"), "+memory").map_err(wrong)?;
        }
        Ok(Unit { at, _holder: Some(holder), make: |path| fs::create_dir(path) })
    }
}

/// One of the service manager's programs, told where that of the user is
/// and nothing else of the daemon's environment.
fn asking(program: &str) -> Command {
    let mut command = Command::new(program);
    command.env_clear().env("XDG_RUNTIME_DIR", format!("/run/user/{}", user().unwrap_or_default()));
    command
}

/// Starts a process that holds ([`holds`]), and waits until it says so.
fn waiting(command: &mut Command) -> std::result::Result<Child, String> {
    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    // A group of its own: what a terminal sends the daemon is not for it.
    crate::group::leads(command);
    let mut child = command.spawn().map_err(|err| format!("it could not be started: {err}"))?;
    let out = child.stdout.take().ok_or("it has no output")?;
    let (says, hears) = channel();
    std::thread::spawn(move || {
        let mut line = String::new();
        let _ = BufReader::new(out).read_line(&mut line);
        let _ = says.send(line.trim() == HOLDS);
    });
    if hears.recv_timeout(PATIENCE) == Ok(true) {
        return Ok(child);
    }
    let _ = child.kill();
    let mut why = String::new();
    if let Some(mut err) = child.stderr.take() {
        let _ = err.read_to_string(&mut why);
    }
    let _ = child.wait();
    Err(match why.trim() {
        "" => format!("it did not answer within {} s", PATIENCE.as_secs()),
        why => why.lines().last().unwrap_or_default().to_string(),
    })
}

/// Puts `pids` in the group `within` the unit `name`, whose folder is `at`:
/// by its file, where the daemon may (it is itself under the same service
/// manager), and else by asking the service manager.
fn attached(at: &Path, name: &str, within: &str, pids: &[u32]) -> std::result::Result<(), String> {
    let file = at.join(within.trim_start_matches('/')).join("cgroup.procs");
    let left: Vec<String> =
        pids.iter().filter(|pid| fs::write(&file, pid.to_string()).is_err()).map(u32::to_string).collect();
    if left.is_empty() {
        return Ok(());
    }
    let manager = "org.freedesktop.systemd1";
    let mut command = asking(BUS);
    command
        .args(["--user", "--timeout=2", "--quiet", "call", manager, "/org/freedesktop/systemd1"])
        .args(["org.freedesktop.systemd1.Manager", "AttachProcessesToUnit", "ssau", name, within])
        .arg(left.len().to_string())
        .args(&left);
    let said = command.stdin(Stdio::null()).output().map_err(|err| err.to_string())?;
    match said.status.success() {
        true => Ok(()),
        false => Err(String::from_utf8_lossy(&said.stderr).trim().to_string()),
    }
}

/// A reservation is released if spawning fails or the caller is cancelled.
pub struct Prepared {
    memory: Memory,
    group: Option<Group>,
}

struct Group {
    root: PathBuf,
    name: String,
    at: PathBuf,
}

impl Drop for Prepared {
    fn drop(&mut self) {
        if let Some(group) = &self.group {
            self.memory.inner.lock().expect("memory lock").preparing.remove(&group.at);
            let _ = fs::remove_dir(&group.at);
        }
    }
}

impl Prepared {
    pub fn place(mut self, pid: u32) {
        let Some(group) = self.group.take() else { return };
        let placed = {
            let mut state = self.memory.inner.lock().expect("memory lock");
            state.preparing.remove(&group.at);
            state.place(pid, &group)
        };
        if let Some((on, at)) = placed {
            self.memory.follow(on, pid, at);
        } else {
            let _ = fs::remove_dir(&group.at);
        }
    }
}

fn limit(at: &Path, bytes: Option<u64>) -> std::result::Result<(), String> {
    use std::io::Write;
    #[cfg(target_os = "linux")]
    let page = rustix::param::page_size() as u64;
    #[cfg(not(target_os = "linux"))]
    let page = 1;
    let apply = |file: &str, amount: Option<u64>| {
        let wanted = amount.map_or_else(|| "max".into(), |n| n.to_string());
        let path = at.join(file);
        // Never create a missing controller. Only swap may be absent.
        let mut control = match fs::OpenOptions::new().write(true).truncate(true).open(&path) {
            Err(err) if file == "memory.swap.max" && err.kind() == std::io::ErrorKind::NotFound => {
                return Ok(());
            }
            result => result.map_err(|err| format!("{file} could not be opened for writing ({err})"))?,
        };
        control
            .write_all(wanted.as_bytes())
            .map_err(|err| format!("{file} could not be set to {wanted} ({err})"))?;
        let read =
            fs::read_to_string(path).map_err(|err| format!("{file} could not be read back ({err})"))?;
        if !kernel::memory::verified_limit(amount, &read, page) {
            return Err(format!("{file} read back as `{}` after writing `{wanted}`", read.trim()));
        }
        Ok(())
    };
    // Apply the memory ceiling even when swap failed.
    let swap = apply("memory.swap.max", bytes.map(|_| 0));
    let memory = apply("memory.max", bytes);
    match (swap, memory) {
        (Err(a), Err(b)) => Err(format!("{a} and {b}")),
        (a, b) => a.and(b),
    }
}

/// Why no limit is held here, where none is.
fn refused() -> Option<String> {
    match std::env::var(SAYS).is_ok_and(|said| said == "unheld") {
        true => Some("this factory was started to hold no limit on memory".into()),
        false => can().err(),
    }
}

/// Whether limits can be held here, as far as can be told before one is.
fn can() -> std::result::Result<(), String> {
    if !cfg!(target_os = "linux") {
        return Err(format!(
            "{} gives a program no limit on memory that what it starts is held to as well, so nothing is held here: \
             what the factory starts may use all of the machine's memory",
            if cfg!(windows) {
                "this program does not hold one on Windows yet, where a job could, and the system"
            } else {
                "this system"
            }
        ));
    }
    let none = |what: &str| {
        Err(format!(
            "{what}, so nothing is held here: what the factory starts may use all of the machine's memory"
        ))
    };
    let Some(at) = groups() else {
        return none("this system has no service manager of one's own (systemd's, per user)");
    };
    if ![RUN, BUS].iter().all(|program| Path::new(program).is_file()) {
        return none("the service manager's own programs (`systemd-run`, `busctl`) are not installed");
    }
    if !Path::new(&format!("/run/user/{}/bus", user().unwrap_or_default())).exists() {
        return none("the user's own service manager is not running, or cannot be asked");
    }
    let controls = fs::read_to_string(at.join("cgroup.controllers")).unwrap_or_default();
    match controls.split_whitespace().any(|control| control == "memory") {
        true => Ok(()),
        false => none(
            "this system hands its users no say over memory (the `memory` controller is not delegated to them)",
        ),
    }
}

/// The folder of the groups the user's own service manager keeps.
fn groups() -> Option<PathBuf> {
    let user = user()?;
    let at = PathBuf::from(format!("/sys/fs/cgroup/user.slice/user-{user}.slice/user@{user}.service"));
    at.is_dir().then_some(at)
}

#[cfg(unix)]
fn user() -> Option<u32> {
    Some(rustix::process::getuid().as_raw())
}

#[cfg(not(unix))]
fn user() -> Option<u32> {
    None
}

/// The group the process numbered `pid` is in, as its folder.
fn group_of(pid: u32) -> Option<PathBuf> {
    let said = fs::read_to_string(format!("/proc/{pid}/cgroup")).ok()?;
    let within = said.lines().find_map(|line| line.strip_prefix("0::/"))?;
    Some(Path::new("/sys/fs/cgroup").join(within))
}

/// Everything the process numbered `pid` started that is still there, and
/// all those started.
fn below(pid: u32) -> Vec<u32> {
    let mut all = vec![pid];
    let mut at = 0;
    while let Some(one) = all.get(at).copied() {
        at += 1;
        for task in fs::read_dir(format!("/proc/{one}/task")).into_iter().flatten().flatten() {
            let started = fs::read_to_string(task.path().join("children")).unwrap_or_default();
            all.extend(started.split_whitespace().filter_map(|pid| pid.parse::<u32>().ok()));
        }
    }
    all
}

/// What whoever started the daemon holds it to: the least of the limits of
/// the groups it is in.
fn outer() -> Option<u64> {
    let own = group_of(std::process::id())?;
    own.ancestors()
        .take_while(|at| at.starts_with("/sys/fs/cgroup"))
        .filter_map(|at| number(&at.join("memory.max")))
        .min()
}

/// The machine's memory, in bytes.
fn machine() -> u64 {
    crate::system::memory()
}

fn number(file: &Path) -> Option<u64> {
    fs::read_to_string(file).ok()?.trim().parse().ok()
}

/// The count called `name` in a group's file of counts.
fn counted(file: &Path, name: &str) -> Option<u64> {
    let said = fs::read_to_string(file).ok()?;
    said.lines().find_map(|line| line.strip_prefix(name)?.strip_prefix(' ')?.trim().parse().ok())
}

fn count(at: &Path, name: &str) -> u64 {
    counted(&at.join("memory.events"), name).unwrap_or(0)
}

/// A part as the event says it.
fn word(part: Part) -> &'static str {
    match part {
        Part::Turn => "turn",
        Part::Service => "service",
        Part::Step => "step",
        _ => "program",
    }
}
