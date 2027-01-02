//! The master stays in the daemon. Only the wrapper takes a controlling
//! terminal, and only the daemon holds the pipe that keeps it running.

use std::borrow::Cow;
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io;
use std::os::fd::AsFd;
use std::os::unix::{ffi::OsStrExt, process::ExitStatusExt};
use std::path::Path;
use std::process::{ExitStatus, Stdio};

use kernel::whole::{whole, within};
use kernel::{Error, Source};
use rustix::{process, pty, termios};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::{Child, ChildStdin, Command};
use tokio::sync::Mutex;

use super::Open;
use crate::{Hosting, Ruled, proc, wrapped};

pub(crate) const FLAG: &str = "--terminal";

pub struct Terminal {
    control: Option<ChildStdin>,
    master: File,
    reader: Mutex<tokio::fs::File>,
    writer: Mutex<tokio::fs::File>,
    child: Child,
    session: Option<Live>,
}

impl Hosting {
    /// Only the owner in person can dispense with the wall, even on a
    /// daemon started with walls off. Use the same account and project
    /// judgement as a command, including what the project keeps private.
    pub async fn terminal(&self, open: Open<'_>) -> kernel::Result<Terminal> {
        let (session, credential) = open.identity.terminal_session(open.cookie, open.page).await?;
        let ruled = self.ruled(&session.by, open.project).await;
        let walled = matches!(ruled, Ruled::Walled { owner: false, .. });
        let file = Token(self.run_dir().join("terminal-tokens").join(&session.id));
        crate::owned::write(&file.0, credential.as_bytes())?;
        let actor = session.by.actor();
        let source = Source::actor(&actor).taking(Some(&kernel::principal::own_by(&[&actor], Some("admin"))));
        let data = json!({"terminal":session.id, "session":session.opener, "project":open.project,
            "folder":open.cwd.display().to_string(),"walled":walled});
        let mut terminal =
            self.launch_terminal(open, ruled, &session.by, &file.0).map_err(Error::unavailable)?;
        let journal = self.inner.journal.clone();
        journal.emit("terminal.opened", source.clone(), data.clone()).await?;
        terminal.session = Some(Live { session, file, journal, source, data });
        Ok(terminal)
    }

    fn launch_terminal(
        &self,
        open: Open<'_>,
        ruled: Ruled,
        by: &kernel::Principal,
        token: &Path,
    ) -> Result<Terminal, String> {
        let Open { base, cwd, program, rows, columns, .. } = open;
        let mut said = None;
        let mut command = Command::new(program);
        command.args([wrapped::WRAPS, FLAG]);
        let path = std::env::var("PATH").unwrap_or_default();
        let bin = self.run_dir().join("terminal-bin");

        let url = self.address().ok_or("The terminal needs the address of the factory.")?;
        // The built program has a neutral filename. Give it its installed
        // command name even when running straight from the checkout.
        std::fs::create_dir_all(&bin).map_err(failed)?;
        let cli = bin.join(brand::CLI);
        if std::fs::read_link(&cli).as_deref().ok() != Some(program) {
            let link = bin.join(kernel::id::secret());
            std::os::unix::fs::symlink(program, &link).map_err(failed)?;
            std::fs::rename(&link, &cli).map_err(failed)?;
        }
        if let Ruled::Walled { owner: false, shows } = ruled {
            self.walls().can().map_err(|why| {
                format!("Only the owner can open a terminal here because no wall can be held: {why}.")
            })?;
            let cwd = whole(cwd).map_err(failed)?;
            let base = whole(base).map_err(failed)?;
            if !within(&cwd, &base) {
                return Err("Choose a folder inside the project for this terminal.".into());
            }
            let fenced = self.for_actor(by, shows)?;
            let held = self.held_with(&fenced, &base, &cwd, &path, &[token, program, &bin], None)?;
            held.dress(&mut command);
            said = held.says();
            command.args(held.args);
        } else {
            proc::clean(&mut command);
            if let Some(home) = self.inner.apart.get().and_then(|apart| apart.home.as_ref()) {
                command.env("HOME", home);
            }
        }
        let path = std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(&path)))
            .map_err(|err| format!("The terminal could not set its path: {err}"))?;
        let shell = std::env::var_os("SHELL").filter(|s| !s.is_empty()).unwrap_or_else(|| "/bin/sh".into());
        // Said in the terminal itself, before its shell is there.
        if let Some(said) = said {
            command.args(["/bin/sh", "-c", "printf '%s\\n\\n' \"$0\"; exec \"$@\"", &said]);
        }
        command
            .current_dir(cwd)
            .arg(&shell)
            .arg("-l")
            .env("SHELL", shell)
            .env("TERM", "xterm-256color")
            .env("PATH", path)
            .env(proc::PROGRAM_ENV, program)
            .env(brand::env_var("URL"), url)
            .env(brand::env_var("TOKEN_FILE"), token);
        start(command, rows, columns).map_err(failed)
    }
}

fn failed(err: io::Error) -> String {
    format!("The terminal could not be opened: {err}")
}

fn start(mut command: Command, rows: u16, columns: u16) -> io::Result<Terminal> {
    let flags = pty::OpenptFlags::RDWR | pty::OpenptFlags::NOCTTY;
    #[cfg(target_os = "linux")]
    let flags = flags | pty::OpenptFlags::CLOEXEC;
    let master = pty::openpt(flags)?;
    #[cfg(not(target_os = "linux"))]
    rustix::io::fcntl_setfd(&master, rustix::io::FdFlags::CLOEXEC)?;
    pty::grantpt(&master)?;
    pty::unlockpt(&master)?;
    let name = pty::ptsname(&master, Vec::new())?;
    let slave = File::from(rustix::fs::open(
        Path::new(OsStr::from_bytes(name.as_bytes())),
        rustix::fs::OFlags::RDWR | rustix::fs::OFlags::NOCTTY | rustix::fs::OFlags::CLOEXEC,
        rustix::fs::Mode::empty(),
    )?);
    size(&master, rows, columns)?;
    let master = File::from(master);
    // Separate handles let a keystroke through while a read waits for output.
    let reader = Mutex::new(tokio::fs::File::from_std(master.try_clone()?));
    let writer = Mutex::new(tokio::fs::File::from_std(master.try_clone()?));
    let mut child = command.stdin(Stdio::piped()).stdout(slave.try_clone()?).stderr(slave).spawn()?;
    // Child::wait closes stdin. Keep it separately until close or drop.
    Ok(Terminal { session: None, control: child.stdin.take(), master, reader, writer, child })
}

fn size(fd: impl AsFd, rows: u16, columns: u16) -> io::Result<()> {
    termios::tcsetwinsize(
        fd,
        termios::Winsize { ws_row: rows, ws_col: columns, ws_xpixel: 0, ws_ypixel: 0 },
    )?;
    Ok(())
}

struct Token(std::path::PathBuf);

impl Drop for Token {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

struct Live {
    session: people::terminal::Session,
    file: Token,
    journal: journal::Journal,
    source: Source,
    data: Value,
}

impl Live {
    fn end(self, reason: &str) -> impl Future<Output = ()> + use<> {
        let Self { session, file, journal, source, mut data } = self;
        drop(session);
        drop(file);
        data["reason"] = json!(reason);
        async move {
            let _ = journal.emit("terminal.closed", source, data).await;
        }
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        if let Some(live) = self.session.take() {
            let closed = live.end("dropped");
            if let Ok(runtime) = tokio::runtime::Handle::try_current() {
                runtime.spawn(closed);
            }
        }
    }
}

impl Terminal {
    pub fn id(&self) -> &str {
        self.session.as_ref().expect("live terminal").session.id.as_str()
    }
    pub fn resize(&self, rows: u16, columns: u16) -> io::Result<()> {
        size(&self.master, rows, columns)
    }

    pub async fn read(&self, buffer: &mut [u8]) -> io::Result<usize> {
        match self.reader.lock().await.read(buffer).await {
            // Linux reports the last slave closing as EIO.
            Err(err) if err.raw_os_error() == Some(rustix::io::Errno::IO.raw_os_error()) => Ok(0),
            // What holds its wall speaks here where it starts nothing, and the
            // name of a place of its own is always longer than what stands for it.
            Ok(read) => match std::str::from_utf8(&buffer[..read]).map(crate::wall::apart::plain) {
                Ok(Cow::Owned(said)) if said.len() <= read => {
                    buffer[..said.len()].copy_from_slice(said.as_bytes());
                    Ok(said.len())
                }
                _ => Ok(read),
            },
            result => result,
        }
    }

    pub async fn write(&self, bytes: &[u8]) -> io::Result<()> {
        let mut writer = self.writer.lock().await;
        writer.write_all(bytes).await?;
        writer.flush().await
    }

    pub async fn wait(&mut self) -> io::Result<ExitStatus> {
        let status = self.child.wait().await?;
        if let Some(live) = self.session.take() {
            live.end("exited").await;
        }
        Ok(status)
    }

    pub async fn close(self) -> io::Result<ExitStatus> {
        self.finish("closed").await
    }

    pub async fn finish(mut self, reason: &str) -> io::Result<ExitStatus> {
        self.control.take();
        if let Some(live) = self.session.take() {
            live.end(reason).await;
        }
        self.wait().await
    }
}

/// Runs in the wrapper alone. A separate pipe makes close independent of
/// job control, a full terminal, and the shell's handling of hangup.
pub(crate) fn run(words: &[OsString]) -> io::Result<i32> {
    let (program, args) = words.split_first().ok_or(io::ErrorKind::InvalidInput)?;
    process::setsid()?;
    process::ioctl_tiocsctty(io::stdout())?;
    #[cfg(target_os = "linux")]
    process::set_child_subreaper(Some(process::getpid()))?;
    tokio::runtime::Builder::new_current_thread().enable_io().build()?.block_on(async {
        let control =
            tokio::net::unix::pipe::Receiver::from_owned_fd(io::stdin().as_fd().try_clone_to_owned()?)?;
        let input = io::stdout().as_fd().try_clone_to_owned()?;
        let mut child = Command::new(program).args(args).stdin(input).kill_on_drop(true).spawn()?;
        let ended = tokio::select! {
            status = child.wait() => status,
            _ = control.readable() => {
                let _ = child.start_kill();
                child.wait().await
            }
        };
        reap()?;
        let status = ended?;
        Ok(status.code().unwrap_or_else(|| 128 + status.signal().unwrap_or(0)))
    })
}

// A login shell puts jobs into separate process groups. Linux reparents
// even detached grandchildren to this wrapper as each parent dies.
#[cfg(target_os = "linux")]
fn reap() -> io::Result<()> {
    loop {
        let children = std::fs::read_to_string("/proc/thread-self/children")?;
        for pid in
            children.split_whitespace().filter_map(|s| s.parse().ok()).filter_map(process::Pid::from_raw)
        {
            let _ = process::kill_process(pid, process::Signal::KILL);
        }
        match process::wait(process::WaitOptions::empty()) {
            Err(rustix::io::Errno::CHILD) => return Ok(()),
            Err(rustix::io::Errno::INTR) | Ok(_) => {}
            Err(err) => return Err(err.into()),
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn reap() -> io::Result<()> {
    let own = sysinfo::Pid::from_u32(std::process::id());
    let mut system = sysinfo::System::new();
    system.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    for (pid, job) in system.processes() {
        if *pid != own && job.session_id() == Some(own) {
            job.kill();
        }
    }
    Ok(())
}
