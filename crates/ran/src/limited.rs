//! One step of a run (building a block, or running it), started in its
//! scratch folder, behind the wall where one is held, and held to its
//! limits: stopped, with everything it started, once its time is up.
//!
//! **Memory, CPU and files** are held by the system's own limits on a
//! process (`ulimit`), set by the system's shell inside the wall just
//! before it becomes the step's program, which inherits them and passes
//! them to whatever it starts. Memory is held as what a program may write
//! to (the data limit), not as what it may reserve: a runtime that reserves
//! far more than it uses (a JavaScript engine, Go's) starts all the same,
//! and a block that writes more than its limit is refused it. The time a
//! step may take is held by the daemon, which ends its whole group when it
//! is up; the CPU limit is that time again, for a step the daemon is not
//! there to stop. Nothing of it is a sandbox of this crate's making: the
//! system holds each limit.
//!
//! What a step prints, and its errors, are kept up to the limit each, and
//! what comes after is read and let go of, so that a block that prints
//! without end is not stopped by its output filling.

use std::ffi::OsString;
use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant};

use tokio::io::{AsyncRead, AsyncReadExt};

/// What a step is held to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held {
    pub seconds: u64,
    /// Megabytes it may write to.
    pub memory: u64,
    /// Megabytes a file it writes may grow to.
    pub files: u64,
    /// Bytes kept of each of its output and its errors.
    pub output: u64,
}

/// How long what a step started is waited for to let go of its output
/// once the step itself has ended and its group was stopped.
const LETTING_GO: Duration = Duration::from_secs(2);

/// What the system's shell is told, before the step's own program and its
/// arguments, to hold it to its limits and then become it. Each limit is
/// said in the shell's own units: the data limit in kilobytes, a file's in
/// blocks of 512 bytes, the CPU in seconds. Where a limit cannot be held
/// nothing runs, and the shell says why. Nothing on a system with no such
/// shell (Windows), where no limit but the time is held.
pub fn holding(held: &Held) -> Vec<String> {
    if cfg!(windows) {
        return Vec::new();
    }
    let script = format!(
        "ulimit -d {} && ulimit -f {} && ulimit -t {} || {{ echo 'the limits of this run could not be held here' >&2; exit 125; }}; exec \"$@\"",
        held.memory * 1024,
        held.files * 2048,
        held.seconds + 1,
    );
    vec!["/bin/sh".into(), "-c".into(), script, "sh".into()]
}

/// How a step ended.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ended {
    pub output: String,
    pub errors: String,
    /// The code it ended with, where it ended by itself.
    pub exit: Option<i32>,
    /// The signal that ended it, where one did.
    pub signal: Option<i32>,
    pub ms: u64,
    /// It was stopped because its time was up.
    pub timed_out: bool,
    /// More was printed than is kept.
    pub cut: bool,
}

/// Reads all of `from`, keeping the first `most` bytes.
async fn kept(mut from: impl AsyncRead + Unpin, most: u64) -> (Vec<u8>, bool) {
    let mut kept = Vec::new();
    let mut cut = false;
    let mut buffer = [0u8; 8192];
    loop {
        match from.read(&mut buffer).await {
            Ok(0) | Err(_) => break,
            Ok(read) => {
                let room = (most as usize).saturating_sub(kept.len());
                kept.extend_from_slice(&buffer[..read.min(room)]);
                cut |= read > room;
            }
        }
    }
    (kept, cut)
}

/// Runs `argv` in `folder`, behind `wall` (what holds the wall and what it
/// is told, from [`hosting::Walls::held`]) where there is one, with only
/// `env`, held to `held`. The sentence says why it could not be started.
pub async fn step(
    argv: &[String],
    folder: &Path,
    wall: Option<&[OsString]>,
    env: &[(String, String)],
    held: &Held,
    memory: &hosting::memory::Memory,
) -> Result<Ended, String> {
    let mut words: Vec<OsString> = wall.map(<[OsString]>::to_vec).unwrap_or_default();
    words.extend(holding(held).into_iter().map(OsString::from));
    words.extend(argv.iter().map(OsString::from));
    let Some((program, args)) = words.split_first() else {
        return Err("there is nothing to run".into());
    };
    let mut command = std::process::Command::new(program);
    command
        .args(args)
        .current_dir(folder)
        .env_clear()
        .envs(env.iter().map(|(name, value)| (name, value)))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // Its own group, so that everything it starts is stopped with it.
    hosting::group::leads(&mut command);
    let mut command = tokio::process::Command::from(command);
    command.kill_on_drop(true);
    let began = Instant::now();
    let prepared = memory.prepare()?;
    let mut child = command.spawn().map_err(|err| format!("`{}` could not be started: {err}", argv[0]))?;
    let leader = child.id();
    // With everything it starts, shared memory too, which the limits it is given above count for each process alone.
    if let Some(leader) = leader {
        prepared.place(leader);
        let block = kernel::spent::Owner::new(kernel::spent::Part::Program, "a page's block of code", None);
        memory.owns(leader, &block);
    }
    let most = held.output;
    let output = child.stdout.take().map(|out| tokio::spawn(kept(out, most)));
    let errors = child.stderr.take().map(|err| tokio::spawn(kept(err, most)));
    let waited = tokio::time::timeout(Duration::from_secs(held.seconds), child.wait()).await;
    let (status, timed_out) = match waited {
        Ok(status) => (status.ok(), false),
        Err(_) => {
            if let Some(leader) = leader {
                let _ = hosting::group::stop(leader, true);
            }
            let _ = child.kill().await;
            (child.wait().await.ok(), true)
        }
    };
    let ms = began.elapsed().as_millis() as u64;
    // What it started and left behind goes with it.
    if let Some(leader) = leader {
        let _ = hosting::group::stop(leader, true);
    }
    let read = |handle: Option<tokio::task::JoinHandle<(Vec<u8>, bool)>>| async move {
        let Some(handle) = handle else { return (Vec::new(), false) };
        match tokio::time::timeout(LETTING_GO, handle).await {
            Ok(Ok(read)) => read,
            _ => (Vec::new(), true),
        }
    };
    let (output, cut_output) = read(output).await;
    let (errors, cut_errors) = read(errors).await;
    Ok(Ended {
        output: String::from_utf8_lossy(&output).into_owned(),
        errors: hosting::wall::apart::plain(&String::from_utf8_lossy(&errors)).into_owned(),
        exit: status.and_then(|status| status.code()),
        signal: status.and_then(signal_of),
        ms,
        timed_out,
        cut: cut_output || cut_errors,
    })
}

#[cfg(unix)]
fn signal_of(status: std::process::ExitStatus) -> Option<i32> {
    std::os::unix::process::ExitStatusExt::signal(&status)
}

#[cfg(not(unix))]
fn signal_of(_: std::process::ExitStatus) -> Option<i32> {
    None
}
