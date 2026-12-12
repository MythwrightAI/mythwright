//! What the factory spends of the machine, as plain values (System
//! resources, under each Measurements page; card 852): processor time,
//! memory, the disk and how often threads wake, by what spends them. The
//! daemon's own parts (its threads, by what they are called), each
//! project (its database's thread and files), each agent's turn, hosted
//! service and step (the programs it started and theirs), and any other
//! program the daemon started.
//!
//! What the system says is read elsewhere (`hosting::spent`, from `/proc`
//! on Linux); here is what its words come to ([`stat`], [`status`],
//! [`io`], [`uptime`], [`thread_of`]), whose each program is
//! ([`attribute`]), and the rows two samples come to ([`rows`]), each with
//! its table of cases in the suite's `spent.rs`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Serialize;

/// How many ticks of the system's clock a second is, in which `/proc`
/// counts processor time and when a process began. Linux's `USER_HZ`,
/// the same on every machine it runs on, whatever the kernel ticks at.
pub const TICKS_A_SECOND: f64 = 100.0;

/// The processor time a minute, in ms, at or above which something with
/// nothing in hand is said to be in flight and not at rest: a tenth of a
/// second a minute, ten times what the whole daemon spends at rest
/// (`[rest]` of `build-budget.toml`).
pub const BUSY_MS_A_MINUTE: f64 = 100.0;

/// What is counted from when a process or a thread began, and grows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Counted {
    /// Processor time, in ticks ([`TICKS_A_SECOND`]).
    pub ticks: u64,
    /// The times a thread gave up its processor to wait and was woken
    /// again (its voluntary switches), as `[rest]` counts them.
    pub wakes: u64,
    /// Bytes read from and written to the disk; nothing where the system
    /// does not say.
    pub read: Option<u64>,
    pub written: Option<u64>,
}

/// A process, as the system says of it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Process {
    pub pid: u32,
    pub parent: u32,
    /// The group it is in: a program the daemon starts leads one of its own.
    pub group: u32,
    pub name: String,
    /// When it began, in ticks after the machine started: with its number,
    /// what tells it from a later process given the same number.
    pub began: u64,
    pub threads: u32,
    /// What it holds in memory now, and the most it has held, in KiB.
    pub memory_kb: Option<u64>,
    pub peak_kb: Option<u64>,
    pub counted: Counted,
}

/// A thread of the daemon.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Thread {
    pub tid: u32,
    pub name: String,
    pub began: u64,
    pub counted: Counted,
}

/// What spends: the part of the factory a row is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Part {
    /// One of the daemon's own parts: its threads, by what they are.
    Daemon,
    /// A project: its database's thread and files.
    Project,
    /// An agent's turn: its program and everything that started.
    Turn,
    /// A hosted service.
    Service,
    /// A step of a blueprint that runs a command.
    Step,
    /// Another program the daemon started.
    Program,
}

impl Part {
    /// What a person reads it as.
    pub fn said(self) -> &'static str {
        match self {
            Part::Daemon => "Daemon",
            Part::Project => "Project",
            Part::Turn => "Agent turn",
            Part::Service => "Service",
            Part::Step => "Step",
            Part::Program => "Other program",
        }
    }
}

/// Whose a program is: what started it, by name, and the project it was
/// for, where it was for one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Owner {
    pub part: Part,
    pub name: String,
    pub project: Option<String>,
}

impl Owner {
    pub fn new(part: Part, name: impl Into<String>, project: Option<&str>) -> Owner {
        Owner { part, name: name.into(), project: project.map(str::to_string) }
    }
}

/// What `/proc/<pid>/stat` (or a thread's) says, as far as it is read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stat {
    pub pid: u32,
    pub name: String,
    pub parent: u32,
    pub group: u32,
    /// Its own processor time, in ticks: what it spent itself, and not
    /// what children it waited for did.
    pub ticks: u64,
    pub threads: u32,
    pub began: u64,
}

/// The words of `/proc/<pid>/stat`. Its name is between the first `(` and
/// the last `)`, and may hold spaces and brackets of its own; nothing
/// where the words are not whole.
pub fn stat(text: &str) -> Option<Stat> {
    let (open, close) = (text.find('(')?, text.rfind(')')?);
    if close < open {
        return None;
    }
    let pid = text[..open].trim().parse().ok()?;
    let name = text[open + 1..close].to_string();
    let rest: Vec<&str> = text[close + 1..].split_whitespace().collect();
    let field = |at: usize| rest.get(at).and_then(|word| word.parse::<u64>().ok());
    // After the name: state, parent, group, session, terminal, its group,
    // flags, four counts of faults, then its own time and the system's
    // for it (11, 12), its children's (13, 14), priority, nice, threads
    // (17), a value no longer kept, and when it began (19).
    Some(Stat {
        pid,
        name,
        parent: u32::try_from(field(1)?).ok()?,
        group: u32::try_from(field(2)?).ok()?,
        ticks: field(11)?.checked_add(field(12)?)?,
        threads: u32::try_from(field(17)?).ok()?,
        began: field(19)?,
    })
}

/// What `/proc/<pid>/status` says of memory and of waking.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    /// `VmRSS` and `VmHWM`, in KiB: none for a thread of no memory of its
    /// own to say, as the system's own threads are.
    pub memory_kb: Option<u64>,
    pub peak_kb: Option<u64>,
    /// `voluntary_ctxt_switches`: of the one thread whose status it is.
    pub wakes: u64,
}

/// The lines of `/proc/<pid>/status` that are read, each `Name: value`.
pub fn status(text: &str) -> Status {
    let value = |name: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix(':'))
            .and_then(|rest| rest.split_whitespace().next()?.parse::<u64>().ok())
    };
    Status {
        memory_kb: value("VmRSS"),
        peak_kb: value("VmHWM"),
        wakes: value("voluntary_ctxt_switches").unwrap_or(0),
    }
}

/// What `/proc/<pid>/io` says was read from and written to the disk
/// itself (`read_bytes`, `write_bytes`), and not what was only asked of
/// the system's cache: nothing for either it does not say.
pub fn io(text: &str) -> (Option<u64>, Option<u64>) {
    let value = |name: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix(':'))
            .and_then(|rest| rest.trim().parse::<u64>().ok())
    };
    (value("read_bytes"), value("write_bytes"))
}

/// The seconds since the machine started, the first number of
/// `/proc/uptime`.
pub fn uptime(text: &str) -> Option<f64> {
    text.split_whitespace().next()?.parse().ok().filter(|seconds: &f64| seconds.is_finite())
}

/// The thread a link of `/proc/thread-self` names (`4242/task/4250`):
/// what a thread knows itself as, asked of the system without anything
/// unsafe.
pub fn thread_of(link: &Path) -> Option<u32> {
    let mut parts = link.iter().map(|part| part.to_str());
    let (_, task, thread) = (parts.next()??, parts.next()??, parts.next()??);
    (task == "task" && parts.next().is_none()).then_some(())?;
    thread.parse().ok()
}

/// Whose each program of `processes` is: what started the nearest of it
/// and the processes it came from that is one of `owners` (the programs
/// the daemon started for something, by number), walked up by each one's
/// parent; else the owner of the group it is in, for one whose parent
/// ended and left it (a program the daemon starts leads a group of its
/// own); else, for one the daemon started (`daemon`) with no owner said,
/// another program, called by its own name. Nothing for a program that is
/// none of the factory's, and none for the daemon itself.
pub fn attribute(processes: &[Process], owners: &BTreeMap<u32, Owner>, daemon: u32) -> BTreeMap<u32, Owner> {
    let parents: BTreeMap<u32, u32> = processes.iter().map(|one| (one.pid, one.parent)).collect();
    let mut found = BTreeMap::new();
    for process in processes.iter().filter(|one| one.pid != daemon) {
        let mut at = process.pid;
        let mut seen = BTreeSet::new();
        // The program the daemon itself started on the way, should no owner be found above it.
        let mut started = None;
        let owner = loop {
            if let Some(owner) = owners.get(&at) {
                break Some(owner.clone());
            }
            let Some(&parent) = parents.get(&at) else { break None };
            if parent == daemon {
                started = Some(at);
            }
            // The first process, the system's own, and a loop the numbers were reused into end the walk.
            if parent <= 1 || !seen.insert(at) {
                break None;
            }
            at = parent;
        };
        let owner = owner
            .or_else(|| owners.get(&process.group).filter(|_| process.group != daemon).cloned())
            .or_else(|| {
                let first = started?;
                let name = processes.iter().find(|one| one.pid == first).map_or("", |one| one.name.as_str());
                Some(Owner::new(Part::Program, name, None))
            });
        if let Some(owner) = owner {
            found.insert(process.pid, owner);
        }
    }
    found
}

/// What a thread of the daemon is called by what it does: its name
/// without the number that tells threads of one kind apart, and the
/// threads the daemon names put in words.
pub fn kind(name: &str) -> String {
    let bare = name.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches(['-', '_', ' ', '#']);
    let bare = if bare.is_empty() { name } else { bare };
    // A thread's name is cut at 15 bytes by the system: each is known by how it begins.
    const SAID: &[(&str, &str)] = &[
        ("tokio-rt", "Async workers"),
        ("tokio-runtime", "Async workers"),
        ("journal-db", "Databases"),
        ("journal-log", "Database logs"),
        ("behaviours' tim", "Blueprints held to their time"),
        ("compiling the e", "Compiling the engine"),
        ("notify-rs", "File notifications"),
    ];
    SAID.iter()
        .find(|(begins, _)| bare.starts_with(begins))
        .map_or_else(|| bare.to_string(), |(_, said)| said.to_string())
}

/// One sample of what the factory spends, at a moment.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sample {
    /// When it was taken, in ms of the factory's clock.
    pub at_ms: i64,
    /// The seconds since the machine started, as it was taken.
    pub uptime: f64,
    /// The daemon's process, and each of its threads.
    pub daemon: Process,
    pub threads: Vec<Thread>,
    /// Every process the daemon started, and theirs, with whose each is
    /// ([`attribute`]).
    pub processes: Vec<(Process, Owner)>,
    /// The threads of a database the daemon keeps for a project, each with
    /// the project's id (`""` for the factory's own).
    pub databases: BTreeMap<u32, String>,
    /// The bytes each such database holds on the disk, by the same ids.
    pub disk: BTreeMap<String, u64>,
}

/// At rest, holding what it holds, or in flight, at work now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Rest,
    Flight,
}

/// One row of System resources: what spends, and what it spends.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Row {
    pub part: Part,
    /// What it is called: a part of the daemon by what it does, a turn by
    /// its agent, a service or a program by its name.
    pub what: String,
    pub project: Option<String>,
    pub state: State,
    pub processes: u32,
    pub threads: u32,
    /// Processor time a minute, in ms.
    pub cpu_ms: Option<f64>,
    /// The times its threads woke a minute.
    pub wakes: Option<f64>,
    /// What it holds in memory now, and the most each of its programs has
    /// held, in MB: nothing for a part of the daemon, whose memory is the
    /// daemon's as a whole.
    pub memory_mb: Option<f64>,
    pub peak_mb: Option<f64>,
    /// What it keeps on the disk, in MB: a project's database.
    pub disk_mb: Option<f64>,
    /// What it read from and wrote to the disk a minute, in MB.
    pub read_mb: Option<f64>,
    pub written_mb: Option<f64>,
    /// Why a figure is not there, where one is not.
    pub said: Option<String>,
}

/// The daemon's process as a whole.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Whole {
    pub memory_mb: Option<f64>,
    pub peak_mb: Option<f64>,
    pub threads: u32,
    pub cpu_ms: Option<f64>,
    pub wakes: Option<f64>,
}

/// What a sample comes to: its rows, and over how long they were spent.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Table {
    pub at: i64,
    /// The ms since the sample before, which what is spent a minute is
    /// spent over; nothing where there was none, and each figure is then
    /// over the time since what it is of began.
    pub over_ms: Option<i64>,
    pub daemon: Whole,
    pub rows: Vec<Row>,
}

const MB: f64 = 1024.0 * 1024.0;

/// A figure to a tenth.
fn tenth(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

/// What was spent a minute, over the samples' time apart where the same
/// thing was in the sample before (`before`), else over the seconds since
/// it began (`age`): nothing where neither is a time.
fn a_minute(now: u64, before: Option<u64>, over: Option<f64>, age: f64) -> Option<f64> {
    let (spent, seconds) = match (before, over) {
        (Some(before), Some(over)) => (now.saturating_sub(before), over),
        _ => (now, age),
    };
    (seconds > 0.0).then(|| spent as f64 / seconds * 60.0)
}

/// What a counted thing spent a minute: processor (ms), wakes, and MB read and written.
struct Rates {
    cpu_ms: Option<f64>,
    wakes: Option<f64>,
    read_mb: Option<f64>,
    written_mb: Option<f64>,
}

fn rates(now: &Counted, before: Option<&Counted>, over: Option<f64>, age: f64) -> Rates {
    let both = |now: Option<u64>, before: Option<Option<u64>>| match (now, before) {
        (Some(now), Some(Some(before))) => a_minute(now, Some(before), over, age),
        (Some(now), None) => a_minute(now, None, over, age),
        // Said before and not now, or now and not before: nothing to go by.
        _ => None,
    };
    Rates {
        cpu_ms: a_minute(now.ticks, before.map(|one| one.ticks), over, age)
            .map(|ticks| ticks * 1000.0 / TICKS_A_SECOND),
        wakes: a_minute(now.wakes, before.map(|one| one.wakes), over, age),
        read_mb: both(now.read, before.map(|one| one.read)).map(|bytes| bytes / MB),
        written_mb: both(now.written, before.map(|one| one.written)).map(|bytes| bytes / MB),
    }
}

/// A row as it is gathered: what each thing in it spent, added up.
struct Adding {
    row: Row,
}

impl Adding {
    fn new(part: Part, what: &str, project: Option<&str>) -> Adding {
        Adding {
            row: Row {
                part,
                what: what.to_string(),
                project: project.map(str::to_string),
                state: State::Rest,
                processes: 0,
                threads: 0,
                cpu_ms: None,
                wakes: None,
                memory_mb: None,
                peak_mb: None,
                disk_mb: None,
                read_mb: None,
                written_mb: None,
                said: None,
            },
        }
    }

    fn add(&mut self, rates: Rates) {
        let plus = |sum: &mut Option<f64>, more: Option<f64>| {
            if let Some(more) = more {
                *sum = Some(sum.unwrap_or(0.0) + more);
            }
        };
        plus(&mut self.row.cpu_ms, rates.cpu_ms);
        plus(&mut self.row.wakes, rates.wakes);
        plus(&mut self.row.read_mb, rates.read_mb);
        plus(&mut self.row.written_mb, rates.written_mb);
    }

    fn held(&mut self, memory_kb: Option<u64>, peak_kb: Option<u64>) {
        let plus = |sum: &mut Option<f64>, more: Option<u64>| {
            if let Some(more) = more {
                *sum = Some(sum.unwrap_or(0.0) + more as f64 / 1024.0);
            }
        };
        plus(&mut self.row.memory_mb, memory_kb);
        plus(&mut self.row.peak_mb, peak_kb);
    }

    fn done(mut self) -> Row {
        let row = &mut self.row;
        // A turn or a step is at work while it is there at all; anything else is at rest unless it spent.
        let busy = row.cpu_ms.is_some_and(|ms| ms >= BUSY_MS_A_MINUTE);
        row.state = match (row.part, busy) {
            (Part::Turn | Part::Step, _) | (_, true) => State::Flight,
            _ => State::Rest,
        };
        for figure in
            [&mut row.cpu_ms, &mut row.wakes, &mut row.memory_mb, &mut row.peak_mb, &mut row.disk_mb]
        {
            *figure = figure.map(tenth);
        }
        for figure in [&mut row.read_mb, &mut row.written_mb] {
            *figure = figure.map(|mb| (mb * 100.0).round() / 100.0);
        }
        self.row
    }
}

type Rows = BTreeMap<(Part, Option<String>, String), Adding>;

/// The row of what `part`, `project` and `what` say, begun where there is none yet.
fn row(rows: &mut Rows, part: Part, project: Option<String>, what: String) -> &mut Adding {
    rows.entry((part, project.clone(), what.clone()))
        .or_insert_with(|| Adding::new(part, &what, project.as_deref()))
}

/// What a sample comes to, against the one before it where there is one
/// (`before`): the daemon as a whole, and a row for each part of it by
/// what its threads are, for each project's database, for each owner of
/// programs (a turn, a service, a step, another program) with everything
/// its programs spent added up, in that order and each by its name.
/// What is spent a minute is over the time between the two; a thread or
/// a process not in the one before is new since, and its figures are over
/// the time since it began.
pub fn rows(now: &Sample, before: Option<&Sample>) -> Table {
    let over =
        before.map(|before| (now.at_ms - before.at_ms) as f64 / 1000.0).filter(|seconds| *seconds > 0.0);
    let over = before.and(over);
    let age = |began: u64| now.uptime - began as f64 / TICKS_A_SECOND;
    let same_process = |process: &Process| {
        let before = before?;
        let earlier = std::iter::once(&before.daemon).chain(before.processes.iter().map(|(one, _)| one));
        earlier
            .into_iter()
            .find(|one| one.pid == process.pid && one.began == process.began)
            .map(|one| one.counted.clone())
    };
    let daemon = {
        let rates =
            rates(&now.daemon.counted, same_process(&now.daemon).as_ref(), over, age(now.daemon.began));
        Whole {
            memory_mb: now.daemon.memory_kb.map(|kb| tenth(kb as f64 / 1024.0)),
            peak_mb: now.daemon.peak_kb.map(|kb| tenth(kb as f64 / 1024.0)),
            threads: now.threads.len() as u32,
            cpu_ms: rates.cpu_ms.map(tenth),
            wakes: rates.wakes.map(tenth),
        }
    };
    // Each thread of the daemon: a project's database's is that project's, the factory's own its own part.
    let mut rows = Rows::new();
    for thread in &now.threads {
        let earlier = before.and_then(|before| {
            before.threads.iter().find(|one| one.tid == thread.tid && one.began == thread.began)
        });
        let rates = rates(&thread.counted, earlier.map(|one| &one.counted), over, age(thread.began));
        let (part, project, what) = match now.databases.get(&thread.tid) {
            Some(project) if !project.is_empty() => {
                (Part::Project, Some(project.clone()), "Database".to_string())
            }
            Some(_) => (Part::Daemon, None, "The factory's database".to_string()),
            None if thread.tid == now.daemon.pid => (Part::Daemon, None, "Main thread".to_string()),
            None => (Part::Daemon, None, kind(&thread.name)),
        };
        let adding = row(&mut rows, part, project, what);
        adding.row.threads += 1;
        adding.add(rates);
    }
    // What each project's database keeps on the disk, with a row of its own where its thread was not found.
    for (project, bytes) in &now.disk {
        let (part, project, what) = match project.is_empty() {
            false => (Part::Project, Some(project.clone()), "Database".to_string()),
            true => (Part::Daemon, None, "The factory's database".to_string()),
        };
        let adding = row(&mut rows, part, project, what);
        adding.row.disk_mb = Some(adding.row.disk_mb.unwrap_or(0.0) + *bytes as f64 / MB);
    }
    // Each program, under its owner.
    for (process, owner) in &now.processes {
        let rates = rates(&process.counted, same_process(process).as_ref(), over, age(process.began));
        let adding = row(&mut rows, owner.part, owner.project.clone(), owner.name.clone());
        adding.row.processes += 1;
        adding.row.threads += process.threads;
        adding.add(rates);
        adding.held(process.memory_kb, process.peak_kb);
    }
    // The daemon's parts share its memory, which is said of it as a whole.
    for adding in rows.values_mut().filter(|adding| matches!(adding.row.part, Part::Daemon | Part::Project)) {
        adding.row.said = Some("its memory is the daemon's, said of it as a whole".to_string());
    }
    Table {
        at: now.at_ms,
        over_ms: over.map(|seconds| (seconds * 1000.0).round() as i64),
        daemon,
        rows: rows.into_values().map(Adding::done).collect(),
    }
}
