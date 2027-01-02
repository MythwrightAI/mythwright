//! System resources as the daemon reads them (card 852): what each of its
//! parts, each project, each agent's turn, hosted service and step spends
//! of the machine, read from `/proc` on Linux and said plainly elsewhere,
//! where the system gives no such figures. What the words come to and
//! whose each program is are `kernel::spent`'s.
//!
//! Nothing is looked at while nobody looks (`[rest]` of
//! `build-budget.toml`): a sample is taken when somebody asks for one, and
//! every [`SAMPLE_EVERY`] only while a Measurements page follows them
//! ([`Hosting::follow_spent`]), stopping as the last such page goes. Its
//! row in *Being told, not looking* of `docs/architecture.md` says so.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use kernel::spent::{Owner, Part, Sample, Table};
use tokio::sync::{Notify, watch};

use crate::Hosting;

/// How often what the factory spends is sampled while a page follows it.
pub const SAMPLE_EVERY: Duration = Duration::from_secs(5);

/// Whether this system gives what each process spends: Linux, by `/proc`.
pub const GIVEN: bool = cfg!(target_os = "linux");

/// Why there are no figures, on a system that does not give them.
pub const NOT_GIVEN: &str = "This system does not say what each of its processes spends: System resources reads \
                             `/proc`, which Linux keeps. The machine's own figures are above.";

/// What is kept for System resources: whose each program the daemon
/// started is, the sample before, and who follows.
#[derive(Default)]
pub(crate) struct Spent {
    /// Each program started for something, by its number, with when it
    /// began (what tells it from a later one given its number).
    owners: Mutex<BTreeMap<u32, (u64, Owner)>>,
    /// The sample before, and the table it came to.
    last: Mutex<Option<(Arc<Sample>, Arc<Table>)>>,
    /// How many follow, and whether sampling goes on.
    held: Mutex<(usize, bool)>,
    /// Said as the last follower goes, for sampling to stop at once.
    gone: Notify,
    told: Mutex<Option<watch::Sender<Option<Arc<Table>>>>>,
    sampling: Mutex<Option<watch::Sender<bool>>>,
}

impl Spent {
    fn told(&self) -> watch::Sender<Option<Arc<Table>>> {
        self.told.lock().expect("spent lock").get_or_insert_with(|| watch::channel(None).0).clone()
    }

    fn sampling(&self) -> watch::Sender<bool> {
        self.sampling.lock().expect("spent lock").get_or_insert_with(|| watch::channel(false).0).clone()
    }
}

/// What a follower holds: each table as it is sampled, for as long as it is
/// held. Let go, it follows no more, and with the last sampling stops.
pub struct Following {
    pub tables: watch::Receiver<Option<Arc<Table>>>,
    hosting: Hosting,
}

impl Drop for Following {
    fn drop(&mut self) {
        let spent = &self.hosting.inner.spent;
        let mut held = spent.held.lock().expect("spent lock");
        held.0 = held.0.saturating_sub(1);
        if held.0 == 0 {
            spent.gone.notify_one();
        }
    }
}

impl Hosting {
    /// Says whose the program numbered `pid` is: a turn's, a step's. Every
    /// program it starts, and theirs, is that owner's in System resources.
    /// Forgotten once that program is gone.
    pub fn owns(&self, pid: u32, owner: Owner) {
        self.owned(pid, owner, None);
    }

    pub fn owns_turn(&self, pid: u32, slot: &str, turn: &str) {
        self.owned(pid, Owner::new(kernel::spent::Part::Turn, slot, None), Some(turn));
    }

    fn owned(&self, pid: u32, owner: Owner, turn: Option<&str>) {
        let began = crate::proc::identity(pid).unwrap_or(0);
        self.inner.memory.owned(pid, &owner, turn);
        self.lowered_if_turned_down(pid, &owner);
        self.inner.spent.owners.lock().expect("spent lock").insert(pid, (began, owner));
    }

    /// The programs said to be `project`'s ([`Hosting::owns`]), by number.
    pub(crate) fn owned_by(&self, project: &str) -> Vec<u32> {
        let owners = self.inner.spent.owners.lock().expect("spent lock");
        let ours = owners.iter().filter(|(_, (_, owner))| owner.project.as_deref() == Some(project));
        ours.map(|(pid, _)| *pid).collect()
    }

    /// What the factory spends now, against the sample before where there
    /// was one; why not, on a system that does not say.
    /// One asked for within a second of the sample before is that one's
    /// table: what is spent a minute over a moment says nothing.
    pub async fn spent_now(&self) -> Result<Arc<Table>, String> {
        let now = self.inner.journal.now_ms();
        if let Some((sample, table)) = self.inner.spent.last.lock().expect("spent lock").as_ref()
            && now - sample.at_ms < 1000
        {
            return Ok(table.clone());
        }
        let hosting = self.clone();
        let sample = tokio::task::spawn_blocking(move || hosting.sample())
            .await
            .map_err(|err| format!("could not read what the factory spends: {err}"))??;
        let sample = Arc::new(sample);
        let mut last = self.inner.spent.last.lock().expect("spent lock");
        let before = last.as_ref().map(|(sample, _)| sample.clone());
        let table = Arc::new(kernel::spent::rows(&sample, before.as_deref()));
        *last = Some((sample, table.clone()));
        drop(last);
        self.inner.spent.told().send_replace(Some(table.clone()));
        Ok(table)
    }

    /// Each table as it is sampled, every [`SAMPLE_EVERY`] while anybody
    /// holds what this hands back, begun now where nobody did.
    pub fn follow_spent(&self) -> Following {
        let spent = &self.inner.spent;
        let tables = spent.told().subscribe();
        let mut held = spent.held.lock().expect("spent lock");
        held.0 += 1;
        if !held.1 {
            held.1 = true;
            spent.sampling().send_replace(true);
            let task = tokio::spawn(sampling(self.clone()));
            self.inner.tasks.lock().expect("hosting lock").push(task.abort_handle());
        }
        Following { tables, hosting: self.clone() }
    }

    /// Whether what the factory spends is being sampled now: only while a
    /// page follows it.
    pub fn spent_sampling(&self) -> watch::Receiver<bool> {
        self.inner.spent.sampling().subscribe()
    }

    /// A sample as the system says it now, with whose each program is:
    /// what was said here, and each service by its own number.
    fn sample(&self) -> Result<Sample, String> {
        let mut owners: BTreeMap<u32, Owner> = BTreeMap::new();
        for service in self.services().into_iter().filter(|service| service.pid > 0) {
            owners.insert(service.pid, Owner::new(Part::Service, service.name, service.project.as_deref()));
        }
        {
            // What was said of a program that is gone, or whose number is another's now, is let go of.
            let mut said = self.inner.spent.owners.lock().expect("spent lock");
            said.retain(|pid, (began, _)| crate::proc::identity(*pid).is_some_and(|now| now == *began));
            owners.extend(said.iter().map(|(pid, (_, owner))| (*pid, owner.clone())));
        }
        let journal = &self.inner.journal;
        let mut databases = BTreeMap::new();
        let mut disk = BTreeMap::new();
        for one in journal.every() {
            let project = match one.name() == journal::FACTORY {
                true => String::new(),
                false => journal.project_named(one.name()).unwrap_or_else(|| one.name().to_string()),
            };
            if let Some(thread) = one.db().thread() {
                databases.insert(thread, project.clone());
            }
            if let Some(file) = one.db().file() {
                let size = |end: &str| {
                    let mut path = file.as_os_str().to_owned();
                    path.push(end);
                    std::fs::metadata(path).map_or(0, |found| found.len())
                };
                disk.insert(project, size("") + size("-wal") + size("-shm"));
            }
        }
        let mut sample = read(std::process::id(), &owners)?;
        sample.at_ms = journal.now_ms();
        sample.databases = databases;
        sample.disk = disk;
        Ok(sample)
    }
}

/// Samples while anybody follows, and stops as the last goes.
async fn sampling(hosting: Hosting) {
    let clock = hosting.inner.journal.clock().clone();
    let spent = &hosting.inner.spent;
    loop {
        let _ = hosting.spent_now().await;
        // Woken as the last follower went: done, unless another came meanwhile (a page read again), which waits out
        // the time to the next sample with nothing sampled early; a minute's worth over a moment says nothing.
        let mut sleep = clock.sleep(SAMPLE_EVERY);
        loop {
            tokio::select! {
                () = &mut sleep => break,
                () = spent.gone.notified() => {}
            }
            if spent.held.lock().expect("spent lock").0 == 0 {
                break;
            }
        }
        let mut held = spent.held.lock().expect("spent lock");
        if held.0 == 0 {
            held.1 = false;
            spent.sampling().send_replace(false);
            return;
        }
    }
}

/// The daemon (`daemon`), its threads, and every process it started and
/// theirs, as `/proc` says, each with whose it is ([`kernel::spent::attribute`]).
#[cfg(target_os = "linux")]
fn read(daemon: u32, owners: &BTreeMap<u32, Owner>) -> Result<Sample, String> {
    use kernel::spent::{self as spent, Counted, Process, Thread};
    let text = |path: &str| std::fs::read_to_string(path).ok();
    let uptime = text("/proc/uptime").as_deref().and_then(spent::uptime).ok_or(NOT_GIVEN)?;
    let listed = std::fs::read_dir("/proc").map_err(|_| NOT_GIVEN.to_string())?;
    let mut all: Vec<Process> = Vec::new();
    for entry in listed.flatten() {
        let Some(pid) = entry.file_name().to_str().and_then(|name| name.parse::<u32>().ok()) else {
            continue;
        };
        let Some(stat) = text(&format!("/proc/{pid}/stat")).as_deref().and_then(spent::stat) else {
            continue;
        };
        all.push(Process {
            pid,
            parent: stat.parent,
            group: stat.group,
            name: stat.name,
            began: stat.began,
            threads: stat.threads,
            counted: Counted { ticks: stat.ticks, ..Counted::default() },
            ..Process::default()
        });
    }
    let whose = spent::attribute(&all, owners, daemon);
    // What is read of each thread: its wakes, and what it read and wrote.
    let counted = |at: &str, ticks: u64| {
        let status = spent::status(&text(&format!("{at}/status")).unwrap_or_default());
        let (read, written) = text(&format!("{at}/io")).map_or((None, None), |io| spent::io(&io));
        let wakes = status.wakes;
        (status, Counted { ticks, wakes, read, written })
    };
    let filled = |mut process: Process| {
        let at = format!("/proc/{}", process.pid);
        let (status, mut counted) = counted(&at, process.counted.ticks);
        // A process's wakes are its threads', each said in its own status.
        counted.wakes = threads_of(&at)
            .iter()
            .map(|tid| spent::status(&text(&format!("{at}/task/{tid}/status")).unwrap_or_default()).wakes)
            .sum();
        process.memory_kb = status.memory_kb;
        process.peak_kb = status.peak_kb;
        process.counted = counted;
        process
    };
    let me = all.iter().find(|one| one.pid == daemon).cloned().ok_or(NOT_GIVEN)?;
    let mut threads = Vec::new();
    for tid in threads_of(&format!("/proc/{daemon}")) {
        let at = format!("/proc/{daemon}/task/{tid}");
        let Some(stat) = text(&format!("{at}/stat")).as_deref().and_then(spent::stat) else { continue };
        let (_, counted) = counted(&at, stat.ticks);
        threads.push(Thread { tid, name: stat.name, began: stat.began, counted });
    }
    let processes = all
        .into_iter()
        .filter_map(|process| Some((whose.get(&process.pid)?.clone(), process)))
        .map(|(owner, process)| (filled(process), owner))
        .collect();
    Ok(Sample { at_ms: 0, uptime, daemon: filled(me), threads, processes, ..Sample::default() })
}

/// The threads of the process at `at` (`/proc/<pid>`), by their numbers.
#[cfg(target_os = "linux")]
fn threads_of(at: &str) -> Vec<u32> {
    let Ok(listed) = std::fs::read_dir(format!("{at}/task")) else { return Vec::new() };
    listed.flatten().filter_map(|entry| entry.file_name().to_str()?.parse().ok()).collect()
}

#[cfg(not(target_os = "linux"))]
fn read(_daemon: u32, _owners: &BTreeMap<u32, Owner>) -> Result<Sample, String> {
    Err(NOT_GIVEN.to_string())
}
