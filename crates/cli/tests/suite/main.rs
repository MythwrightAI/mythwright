//! One test binary for the crate; add modules here.
//!
//! These run the real binary, the way a person or an agent does.

mod activated;
mod agentconnect;
mod allowed;
mod allowedrun;
mod analysed;
mod archived;
mod articlecomment;
mod asked;
mod automated;
mod away;
mod batched;
mod begun;
mod behaved;
mod beside;
mod beyond;
mod bot;
mod bots;
mod botsaid;
mod called;
mod calledoff;
mod callers;
mod captured;
mod carddecided;
mod cardtalk;
mod circled;
mod closedas;
mod columned;
mod columnsadded;
mod committed;
mod compared;
mod conducted;
mod connected;
mod conversed;
mod copies;
mod crossed;
mod cut;
mod daemon;
mod decided;
mod documented;
mod doored;
mod drained;
mod elevated;
mod environed;
mod everywhere;
mod extension_manage;
mod external;
mod factoryset;
mod filed;
mod first;
mod firststeps;
mod flagged;
mod fleets;
mod folders;
mod followed;
mod formed;
mod granted;
mod guarded;
mod hearing;
mod heldmemory;
mod histories;
mod inbox;
mod inhand;
mod invitations;
mod issuers;
mod kept;
mod kept_logs;
mod keptrows;
mod keyed;
mod keys;
mod kinds;
mod launched;
mod library;
mod list_fields;
mod livelisted;
mod mcp;
mod measured;
mod measuring;
mod membered;
mod mirrored;
mod nested;
mod noticed;
mod onestep;
mod opened;
mod outlined;
mod outliving;
mod ownemoji;
mod packaged;
mod packages;
mod pathed;
mod pinnedtabs;
mod piped;
mod places;
mod plainly;
mod played;
mod presence;
mod pressed;
mod privatenotes;
mod profiles;
mod provenance;
mod queried;
mod queued;
mod reacted;
mod records;
mod reidentified;
mod renamed;
mod reporting;
mod requestkept;
mod researched;
mod resource;
mod restarted;
mod revised;
mod ruled;
mod runnamed;
mod savedpinned;
mod seated;
mod securely;
mod seen;
mod seldommade;
mod seldomread;
mod session_kept;
mod setupkept;
mod shifted;
mod signins;
mod sited;
mod sought;
mod spaces;
mod spoken;
mod standin;
mod startedover;
mod stepped;
mod stopping;
mod storage;
mod stores;
mod studied;
mod styled;
mod tableread;
mod telemetried;
mod telemetrykeys;
mod tells;
#[cfg(unix)]
mod terminal;
#[path = "../../../api/tests/suite/texted.rs"]
mod texted;
mod themed;
mod threads;
mod topics;
mod trashed;
mod trashsaid;
mod tree;
mod typecmd;
mod unboarded;
mod unredacted;
mod unsaid;
mod unwritten;
mod updated;
mod usage;
mod variables;
mod visualised;
mod visualunder;
mod waited;
mod watched;
mod whichgit;
mod wrapped;
mod writes;
mod written;

/// A port that is a test's own (`crates/hosting/standin/ports.rs`), for
/// a daemon that is a process of its own and has to be told where to
/// listen: one that is started again where it was, or kept running. The
/// daemons here are Unix's (`daemon.rs`).
#[cfg(unix)]
#[path = "../../../hosting/standin/ports.rs"]
mod ports;
/// A service outside the factory that answers over TLS (`crates/hosting/standin/secured.rs`).
#[path = "../../../hosting/standin/secured.rs"]
mod secured;

use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use api::{Config, Node};

pub const BINARY: &str = env!("CARGO_BIN_EXE_factory");

/// Walls as the system's own program holds them, made for a factory inside
/// this suite by the product's program. The one way this suite has of them.
#[cfg(unix)]
pub fn system_walls() -> api::Walls {
    hosting::wall::opens::opened_by(std::path::Path::new(BINARY));
    held_here::as_said(api::Walls::system())
}

/// Where the system's walls may not be passed over (`crates/hosting/standin/walls.rs`).
#[cfg(unix)]
#[path = "../../../hosting/standin/walls.rs"]
mod held_here;

/// The stand-in for a program that the tests here start
/// (`crates/hosting/standin`): this crate's own copy, built with this
/// suite. It is no part of what is installed or packaged, which take the
/// product's program by its name.
pub const STANDIN: &str = env!("CARGO_BIN_EXE_cli-standin");

pub struct Rig {
    pub node: Option<Node>,
    pub url: String,
    pub dir: PathBuf,
    /// What its node said, kept or passed on, for a test to read.
    pub order: std::sync::Arc<journal::Order>,
}

impl Drop for Rig {
    fn drop(&mut self) {
        // A factory leaves what it hosts running when it stops, on
        // purpose, and a test ends what it started, however it ended.
        // Nothing is watched from here on, so nothing ended is started
        // again.
        if let Some(node) = &self.node {
            node.app.hosting.halt();
        }
        for pid in hosting::end_under(&self.dir) {
            eprintln!(
                "the test was over with a program its factory started still running; its group {pid} was ended"
            );
        }
        let _ = std::fs::remove_dir_all(&self.dir);
        if let Some(node) = &self.node {
            held(node);
            // Given back, as the API suite's rig does: the system gives a
            // user few ways of being told of files.
            node.app.hosting.watch().close();
        }
    }
}

/// How many times what is of a folder is looked for before the test says
/// what is still there: each look is a reading of what is running, and
/// what was ended is gone in a few.
#[cfg(unix)]
const LOOKS: usize = 4_000;

/// Where a process stands among the others, as the system says it: the
/// group it is in, its session, and the terminal it has, if any.
#[cfg(unix)]
fn standing(of: &std::path::Path) -> Option<(u32, u32, i64)> {
    let stat = std::fs::read_to_string(of.join("stat")).ok()?;
    let mut rest = stat.rsplit_once(')')?.1.split_whitespace().skip(2);
    Some((rest.next()?.parse().ok()?, rest.next()?.parse().ok()?, rest.next()?.parse().ok()?))
}

/// Ends everything that is running and is of the folder `dir`, a test's
/// own: a daemon started on data there, what keeps one running, the
/// wrapper of each thing a daemon there started (which says how its
/// program ended in a file there) with the program under it, and
/// whatever is in the folder. Each is ended with its group where it
/// leads one, without being asked.
///
/// A daemon leaves what it hosts running when it stops, on purpose, and
/// ending a daemon ends nothing it started; so whatever in a test owns a
/// daemon's folder asks this as it is put away, however the test ended.
/// It is looked for until none of it is there, since what is ended first
/// may have been starting something: nothing is left for whoever runs the
/// tests next. What is running is read from `/proc`; where there is none
/// nothing is found, and nothing ended.
///
/// What is ended is the tests' and nobody else's. Something is of the
/// folder by being in it, or by being this suite's program (or a copy of
/// it kept in the folder) told of the folder: somebody's own command that
/// only names the folder, to read what a test left there, is not. And
/// what has a terminal that is not the tests' own is somebody's at
/// another terminal, in the folder to look: it is left as it is.
#[cfg(unix)]
pub fn ended_under(dir: &std::path::Path) {
    let Some(named) = dir.to_str().map(str::as_bytes) else { return };
    // A file that was taken away under what runs it, or a folder under
    // what is in it, is said with a word after it.
    let link = |of: &std::path::Path, name: &str| {
        let path = std::fs::read_link(of.join(name)).ok()?.to_string_lossy().into_owned();
        Some(PathBuf::from(path.strip_suffix(" (deleted)").unwrap_or(&path)))
    };
    let program = std::fs::canonicalize(BINARY).unwrap_or_else(|_| PathBuf::from(BINARY));
    let own = standing(std::path::Path::new("/proc/self")).map(|(_, session, _)| session);
    let mut told = std::collections::BTreeSet::new();
    let mut there = Vec::new();
    for _ in 0..LOOKS {
        there.clear();
        for entry in std::fs::read_dir("/proc").into_iter().flatten().flatten() {
            let of = entry.path();
            let pid = entry.file_name().to_str().and_then(|name| name.parse::<u32>().ok());
            let Some(pid) = pid.filter(|pid| *pid != std::process::id()) else { continue };
            // One that is over and not yet taken off the list says
            // none of this, and is not found.
            let within = link(&of, "cwd").is_some_and(|folder| folder.starts_with(dir));
            let told_of = || {
                let said = std::fs::read(of.join("cmdline")).unwrap_or_default();
                said.windows(named.len()).any(|part| part == named)
                    && link(&of, "exe").is_some_and(|file| file == program || file.starts_with(dir))
            };
            if !(within || told_of()) {
                continue;
            }
            let Some((group, session, terminal)) = standing(&of) else { continue };
            if terminal != 0 && Some(session) != own {
                continue;
            }
            there.push(pid);
            if !told.insert(pid) {
                continue;
            }
            match group == pid {
                true => drop(hosting::group::stop(pid, true)),
                false => daemon::signal(pid, "-KILL"),
            }
        }
        if there.is_empty() {
            return;
        }
        std::thread::yield_now();
    }
    eprintln!("still running, though each was ended, and of {}: {there:?}", dir.display());
}

/// The same where a group is something a process holds and not something
/// it is in (`hosting::group`): nothing a daemon started there outlives
/// what holds its group, and nothing is read of what is running. Nothing
/// is done.
#[cfg(not(unix))]
pub fn ended_under(_: &std::path::Path) {}

/// Ends what is of a test's folder when the test is over, however it
/// ended (`ended_under`): for a test that starts a wrapper or a daemon
/// itself, with no rig that owns the folder.
#[cfg(unix)]
pub struct Ended<'a>(pub &'a std::path::Path);

#[cfg(unix)]
impl Drop for Ended<'_> {
    fn drop(&mut self) {
        ended_under(self.0);
    }
}

/// Fails the test whose node emitted an event that is not as this program
/// says its events are (`Node::undeclared`): every node a test starts is
/// asked as it is put away, so that the whole suite holds the program to
/// what behaviours are checked against.
fn held(node: &Node) {
    let undeclared = node.undeclared();
    if !std::thread::panicking() && !undeclared.is_empty() {
        panic!(
            "this node emitted events that are not as it describes them; put the description right where \
             the crate lists its events (`events.rs`), or the event:\n{}",
            undeclared.join("\n")
        );
    }
}

/// What a command printed and how it exited.
pub struct Ran {
    pub code: i32,
    pub out: String,
    pub err: String,
}

impl Ran {
    /// Standard output of a command that must have succeeded.
    pub fn ok(self) -> String {
        assert_eq!(self.code, 0, "the command failed.\nstdout: {}\nstderr: {}", self.out, self.err);
        self.out
    }
}

/// How long anything is waited for before the test gives up on it.
pub const SOON: Duration = Duration::from_secs(40);

pub async fn soon<T>(what: &str, work: impl Future<Output = T>) -> T {
    match tokio::time::timeout(SOON, work).await {
        Ok(value) => value,
        Err(_) => panic!("timed out waiting for: {what}"),
    }
}

pub fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("cli-{name}-{}", &kernel::id::secret()[..12]));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Git as a test asks it, in `dir`: the one place this suite starts it.
/// Who commits is what the repository there says and never what the
/// environment the suite is run from names (`kernel::git::WHO`). It is
/// here and not in a module of one system's, so that every module reaches
/// it wherever the suite is compiled (`keyed.rs` is Unix's, and
/// `committed.rs` that used it from there did not compile for Windows).
pub fn asking(dir: &std::path::Path) -> std::process::Command {
    let mut git = std::process::Command::new("git");
    git.current_dir(dir);
    for name in kernel::git::WHO {
        git.env_remove(name);
    }
    git
}

/// What a program started with an emptied environment still has to be
/// handed on Windows to run at all, and nothing anywhere else: without
/// where the system is (`SystemRoot`) a program there cannot open a
/// socket, and every command of the suite said that nothing was
/// answering at an address where its own node was. It is what the daemon
/// keeps for a program it starts that way (`hosting::cleared_env`).
pub fn kept_on_windows() -> Vec<(&'static str, String)> {
    match cfg!(windows) {
        true => hosting::cleared_env(true, |name| std::env::var(name).ok()),
        false => Vec::new(),
    }
}

/// What a daemon this suite starts as a process of its own is told, however it is started: no test takes the power
/// away, so it waits for the disk nowhere (`journal::disk`), and it is given no workspace of the factory's own parts,
/// whose making was two seconds of every start (`parted.rs` plays them, and a test of them says `--workspace on`,
/// which is heard before this). Nor does it hold what it starts to a limit on memory (`hosting::memory`), which would ask
/// the service manager of whoever runs the tests for a unit of each (`heldmemory.rs` does). A daemon that is run is never
/// told any of it.
pub(crate) fn as_a_tests() -> [(String, &'static str); 3] {
    [
        ("JOURNAL_DISK".to_string(), "unwaited"),
        (brand::env_var("WORKSPACE"), "off"),
        ("MEMORY_LIMITS".to_string(), "unheld"),
    ]
}

/// The binary, about to be run with a home of its own, so nothing is read
/// from or written to the real user's settings.
pub fn command_in(dir: &std::path::Path, url: &str, args: &[&str]) -> tokio::process::Command {
    let mut command = tokio::process::Command::new(BINARY);
    command
        .args(args)
        .env_clear()
        .envs(crate::kept_on_windows())
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("HOME", dir)
        .env("XDG_CONFIG_HOME", dir.join("config"))
        .env("XDG_DATA_HOME", dir.join("share"))
        .env(brand::env_var("URL"), url)
        // A factory a command starts here is the test's (`as_a_tests`): given no workspace
        // of its parts, which `parted.rs` plays, and offered none, nor waiting for the disk.
        .envs(as_a_tests())
        .stdin(Stdio::null());
    // How the journal gathers work is said to a suite by one word
    // (`journal::gather`), and the journal here is the daemon's: the word
    // goes on to it, or this suite is played one way whatever it is told.
    if let Ok(gathers) = std::env::var("JOURNAL_GATHERS") {
        command.env("JOURNAL_GATHERS", gathers);
    }
    // And so does the word for whether a project that is added has a
    // journal of its own (`journal::apart`).
    if let Ok(apart) = std::env::var("PROJECT_JOURNALS") {
        command.env("PROJECT_JOURNALS", apart);
    }
    command
}

/// Runs the binary that way, and waits for it. A behaviour's text a test
/// applies by its file is played as a behaviour of the test's own, loaded
/// first (the API suite's `texted.rs`).
pub async fn run_in(dir: &std::path::Path, url: &str, env: &[(&str, String)], args: &[&str]) -> Ran {
    let mut args: Vec<String> = args.iter().map(|one| one.to_string()).collect();
    if let Some(at) = args.iter().position(|one| one == "apply")
        && let Some(file) = args.get(at + 1).cloned()
        && brand::is_text_path(&file)
        && let Ok(text) = std::fs::read_to_string(&file)
    {
        // What it calls by name beside it is loaded first, the same way.
        let beside = std::path::Path::new(&file).parent().map(std::fs::read_dir);
        for other in beside.into_iter().flatten().flatten().flatten() {
            let path = other.path().to_string_lossy().into_owned();
            if path == file || !brand::is_text_path(&path) {
                continue;
            }
            let Ok(other) = std::fs::read_to_string(&path) else { continue };
            let Ok((name, script)) = texted::script(&other) else { continue };
            if name.contains('/') {
                continue;
            }
            let written = format!("{path}.js");
            std::fs::write(&written, script).unwrap();
            Box::pin(run_in(dir, url, env, &["blueprint", "load", &written, "--json"])).await;
        }
        let (name, script) = texted::script(&text).unwrap_or_else(|why| panic!("{why}:\n{text}"));
        let written = format!("{file}.js");
        std::fs::write(&written, script).unwrap();
        let loaded = Box::pin(run_in(dir, url, env, &["blueprint", "load", &written, "--json"])).await;
        let version: serde_json::Value = serde_json::from_str(&loaded.out).unwrap_or_default();
        let Some(version) = version["version"].as_str() else { return loaded };
        args[at + 1] = format!("{name}@{version}");
    }
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let args = args.as_slice();
    let mut command = command_in(dir, url, args);
    for (name, value) in env {
        command.env(name, value);
    }
    let output = soon(&format!("`{}`", args.join(" ")), command.output()).await.unwrap();
    Ran {
        code: output.status.code().unwrap_or(-1),
        out: String::from_utf8_lossy(&output.stdout).into_owned(),
        err: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

impl Rig {
    /// A node in this process, with nobody registered.
    pub async fn new() -> Rig {
        Self::on_clock(None).await
    }

    async fn on_clock(clock: Option<std::sync::Arc<dyn kernel::Clock>>) -> Rig {
        let dir = scratch("node");
        let order = std::sync::Arc::new(journal::Order::default());
        let mut config = Rig::config(&dir, &order, "127.0.0.1:0");
        config.clock = clock;
        let node = Node::start(config).await.unwrap();
        Rig { url: node.url(), node: Some(node), dir, order }
    }

    /// Stops the node and starts another on its data, where it listened, so that a terminal signed in to it is
    /// still: for what is done only as a daemon starts.
    pub async fn restart(&mut self) {
        let node = self.node.take().expect("the node is running");
        let listen = node.url().trim_start_matches("http://").to_string();
        let _ = node.stop().await;
        let node = Node::start(Rig::config(&self.dir, &self.order, &listen)).await.unwrap();
        self.url = node.url();
        self.node = Some(node);
    }

    /// How a node in this process is made, for every rig here that makes one: a rig that says more says it after.
    pub(crate) fn config(
        dir: &std::path::Path,
        order: &std::sync::Arc<journal::Order>,
        listen: &str,
    ) -> Config {
        Config {
            listen: listen.parse().unwrap(),
            device: Some("test-device".into()),
            default_adapter: Some("builtin".into()),
            walls: Some(api::Walls::Open),
            // This node's program is the test's: it cannot be what stands between.
            stands_between: true,
            // And no test takes the power away: the disk is not waited for.
            disk: journal::Disk::Unwaited,
            order: Some(order.clone()),
            // Each database it makes anew is a copy of the first of its kind this program made by the same steps
            // (`journal::template`), as the API suite's nodes are.
            made: journal::Made::Copied,
            // And the owner each test registers is hashed with the least the hash takes, as there: no test here is
            // of how a password is kept.
            hashing: people::Hashing::Least,
            ..Config::new(dir.join("data"))
        }
    }

    /// A node whose owner, Ada, has signed in from this rig's home.
    pub async fn signed_in() -> Rig {
        Self::new().await.sign_in().await
    }

    async fn sign_in(self) -> Rig {
        self.run(&["register", "--email", "ada@example.com", "--name", "Ada", "--password", "correct horse"])
            .await
            .ok();
        self
    }

    pub async fn run(&self, args: &[&str]) -> Ran {
        run_in(&self.dir, &self.url, &[], args).await
    }

    pub async fn run_with(&self, env: &[(&str, String)], args: &[&str]) -> Ran {
        run_in(&self.dir, &self.url, env, args).await
    }

    /// Where a project's files are.
    pub fn project(&self, id: &str) -> PathBuf {
        self.dir.join("data/projects").join(id)
    }

    /// Where the factory keeps `id`'s own behaviours, in its data folder
    /// (`@blueprints/` of the project's): a test that writes one as an
    /// editor would writes it here.
    pub fn placed(&self, id: &str) -> PathBuf {
        self.dir.join("data").join("blueprints").join("projects").join(id)
    }
}

/// An HTTP client for a test, built where every client is (`link::tls`).
pub fn client() -> reqwest::Client {
    link::tls::client()
}

/// The same, to be built as the test says.
pub fn client_builder() -> reqwest::ClientBuilder {
    link::tls::builder()
}
mod installing;
