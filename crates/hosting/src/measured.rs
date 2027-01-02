//! A command run and measured for whoever asked (`mw measure`): how long
//! it took, how it ended, the most memory it and everything it started
//! held at once, and, for tests, how many passed and failed
//! ([`crate::tested`]). What it prints is passed through as it comes, byte
//! for byte, and the command is never changed or held up for being
//! measured.
//!
//! On every system: what is read of the processes is read through what
//! reads them on each (`sysinfo`), every [`EVERY`] while the command runs,
//! so the most memory is the most seen at one of those moments; a
//! process that starts and ends between two is not seen. The machine's
//! load is its one-minute load average where the system keeps one (not
//! on Windows), read as the command begins.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

use crate::tested::{Tally, Tested};

/// How often what the command holds is read while it runs.
pub const EVERY: Duration = Duration::from_millis(100);

/// What came of a command measured.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ran {
    /// How long it took, from its start to its end.
    pub seconds: f64,
    /// Its exit code, where it ended with one.
    pub code: Option<i32>,
    /// What ended it, where a signal did (Unix).
    pub signal: Option<i32>,
    /// The most memory it and everything it started held at once, in bytes, where it was read.
    pub peak: Option<u64>,
    /// How many tests passed and failed, where they were counted and its output said.
    pub tested: Option<Tested>,
}

impl Ran {
    /// Whether it went well: it ended of itself, with nothing wrong said.
    pub fn passed(&self) -> bool {
        self.code == Some(0)
    }

    /// The code whoever ran it exits with: its own, or, ended by a signal, what a shell says of that (128 and the
    /// signal's number).
    pub fn exit(&self) -> i32 {
        match (self.code, self.signal) {
            (Some(code), _) => code,
            (None, Some(signal)) => 128 + signal,
            (None, None) => 1,
        }
    }
}

/// The machine's one-minute load average, where the system keeps one.
pub fn load() -> Option<f64> {
    System::load_average().ok().map(|load| load.one).filter(|load| load.is_finite() && *load >= 0.0)
}

/// The commit (short) and branch checked out in `dir`, where it is in a repository and `git` is there to say.
pub fn repository(dir: &Path) -> (Option<String>, Option<String>) {
    let said = |args: &[&str]| {
        // Asked as git is asked everywhere here (`kernel::git`): nothing of the repository's is run for it.
        let out = kernel::git::git(dir).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output();
        out.ok()
            .filter(|out| out.status.success())
            .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
            .filter(|said| !said.is_empty())
    };
    let commit = said(&["rev-parse", "--short", "HEAD"]);
    let branch = commit.as_ref().and_then(|_| said(&["rev-parse", "--abbrev-ref", "HEAD"]));
    (commit, branch)
}

/// What is started for a command, where its first word and what is on the `PATH` now do not say.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// The program, by its whole path. Nothing where the first word says it.
    pub program: Option<PathBuf>,
    /// The `PATH` it is given, by which it finds what it starts itself. Nothing where that is this program's own.
    pub path: Option<String>,
}

/// Runs `command` in `dir`, as `found` says, its output passed through, and says what came of it. With `count`, what
/// it prints is also read for how many tests passed and failed, and is passed through as it is read; without, the
/// command writes where this program does, as it would have alone.
pub fn run(command: &[String], found: &Found, dir: &Path, count: bool) -> std::io::Result<Ran> {
    let (program, args) = command
        .split_first()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "there is no command to run"))?;
    let mut started = Command::new(found.program.as_deref().unwrap_or(Path::new(program)));
    started.args(args).current_dir(dir);
    if let Some(path) = &found.path {
        started.env("PATH", path);
    }
    if count {
        started.stdout(Stdio::piped()).stderr(Stdio::piped());
    }
    let began = Instant::now();
    let mut child = started.spawn()?;
    let tally = Arc::new(Mutex::new(Tally::default()));
    let mut copies = Vec::new();
    if let Some(out) = child.stdout.take() {
        let tally = tally.clone();
        copies.push(std::thread::spawn(move || pass(out, std::io::stdout(), &tally)));
    }
    if let Some(err) = child.stderr.take() {
        let tally = tally.clone();
        copies.push(std::thread::spawn(move || pass(err, std::io::stderr(), &tally)));
    }
    let (ended, ends) = mpsc::channel::<()>();
    let pid = child.id();
    let sampler = std::thread::spawn(move || most_held(pid, &ends));
    let status = child.wait();
    let seconds = began.elapsed().as_secs_f64();
    let _ = ended.send(());
    for copy in copies {
        let _ = copy.join();
    }
    let peak = sampler.join().ok().flatten();
    let status = status?;
    let tested = if count { tally.lock().map(|tally| tally.done()).unwrap_or(None) } else { None };
    Ok(Ran { seconds, code: status.code(), signal: signal_of(&status), peak, tested })
}

#[cfg(unix)]
fn signal_of(status: &std::process::ExitStatus) -> Option<i32> {
    use std::os::unix::process::ExitStatusExt;
    status.signal()
}

#[cfg(not(unix))]
fn signal_of(_: &std::process::ExitStatus) -> Option<i32> {
    None
}

/// Copies what `from` gives to `to` as it comes, every byte as it was, and hands each whole line to `tally`.
fn pass(mut from: impl Read, mut to: impl Write, tally: &Mutex<Tally>) {
    let mut buffer = [0u8; 8192];
    let mut partial: Vec<u8> = Vec::new();
    loop {
        let read = match from.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(read) => read,
        };
        let _ = to.write_all(&buffer[..read]);
        let _ = to.flush();
        partial.extend_from_slice(&buffer[..read]);
        while let Some(at) = partial.iter().position(|byte| *byte == b'\n') {
            let line: Vec<u8> = partial.drain(..=at).collect();
            if let Ok(mut tally) = tally.lock() {
                tally.line(&String::from_utf8_lossy(&line));
            }
        }
    }
    if !partial.is_empty()
        && let Ok(mut tally) = tally.lock()
    {
        tally.line(&String::from_utf8_lossy(&partial));
    }
}

/// The most memory the process `pid` and everything under it held at once, read every [`EVERY`] until `ends` says
/// it ended.
fn most_held(pid: u32, ends: &mpsc::Receiver<()>) -> Option<u64> {
    let mut system = System::new().ok()?;
    let root = Pid::from_u32(pid);
    let mut most: Option<u64> = None;
    loop {
        system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_memory(),
        );
        let held = held_under(&system, root);
        if held > 0 {
            most = Some(most.unwrap_or(0).max(held));
        }
        match ends.recv_timeout(EVERY) {
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            _ => return most,
        }
    }
}

/// What `root` and every process it started, and they started, hold now.
fn held_under(system: &System, root: Pid) -> u64 {
    let processes = system.processes();
    let mut under = vec![root];
    let mut held = 0;
    while let Some(one) = under.pop() {
        if let Some(process) = processes.get(&one) {
            held += process.memory();
        }
        // A thread is listed beside its process on some systems, holding the same memory: it is not counted again.
        let started =
            |process: &sysinfo::Process| process.parent() == Some(one) && process.thread_kind().is_none();
        under.extend(processes.iter().filter(|(_, process)| started(process)).map(|(pid, _)| *pid));
    }
    held
}

/// What is known of a command measured besides how it went: what it is called and what kind of thing it is, the
/// project, where it ran, the machine as it began and who ran it.
#[derive(Clone, Debug, Default)]
pub struct Around {
    pub name: String,
    pub kind: String,
    pub project: String,
    pub command: Vec<String>,
    /// When it began, in milliseconds since 1970 (UTC).
    pub began: i64,
    pub load: Option<f64>,
    pub cpus: usize,
    pub commit: Option<String>,
    pub branch: Option<String>,
    /// The folder it ran in, by its name.
    pub worktree: String,
    /// The agent that ran it, where an agent did.
    pub whose: Option<String>,
}

/// What the event that says a command was measured carries (`<kind>.ran.<project>`): every figure, and nothing
/// where nothing was known of it.
pub fn said(around: &Around, ran: &Ran) -> serde_json::Value {
    let mut said = serde_json::json!({
        "name": around.name,
        "kind": around.kind,
        "project": around.project,
        "command": around.command.join(" ").chars().take(200).collect::<String>(),
        "seconds": (ran.seconds * 1000.0).round() / 1000.0,
        "result": if ran.passed() { "passed" } else { "failed" },
        "code": ran.exit(),
        "date": kernel::flags::moment_of(around.began),
        "began": around.began,
        "cpus": around.cpus,
        "worktree": around.worktree,
    });
    let mut put = |key: &str, value: Option<serde_json::Value>| {
        if let Some(value) = value {
            said[key] = value;
        }
    };
    put("signal", ran.signal.map(Into::into));
    put(
        "peak_mb",
        ran.peak.map(|bytes| ((bytes as f64 / 1_048_576.0) * 10.0).round() / 10.0).map(Into::into),
    );
    put("load", around.load.map(|load| (load * 100.0).round() / 100.0).map(Into::into));
    put("commit", around.commit.clone().map(Into::into));
    put("branch", around.branch.clone().map(Into::into));
    put("whose", around.whose.clone().map(Into::into));
    put("passed", ran.tested.map(|tested| tested.passed.into()));
    put("failed", ran.tested.map(|tested| tested.failed.into()));
    said
}

/// The kinds of thing measured, each said on a topic of its own for each project.
pub const KINDS: &[&str] = &["build", "test", "deploy"];

/// The topic a command of `kind` measured for `project` is said on: the project's own, so that a key may say a
/// project's measurements and no other's (`emit:build.ran.shop`). The project comes last, where no project's name can
/// make it one of the topics the system keeps for itself.
pub fn topic(kind: &str, project: &str) -> String {
    format!("{kind}.ran.{project}")
}
