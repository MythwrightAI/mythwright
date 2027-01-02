//! One test binary for the crate; add modules here.
//!
//! These tests start real processes, so they take real (small) amounts of
//! time, but none of them waits by sleeping: each waits for the event or log
//! line that says the thing it needs has happened.

mod apart;
mod behind;
mod cleared;
mod group;
mod heldinown;
mod kept;
mod later;
mod led;
mod lookedonce;
mod memory;
#[cfg(unix)]
mod mounted;
mod named;
mod onelink;
mod opened;
mod ownlane;
#[path = "../../../runs/tests/suite/plan.rs"]
pub mod plan;
mod ports;
mod refused;
mod rigs;
mod rollout;
mod routing;
mod script;
mod secrets;
mod services;
mod settled;
mod shares;
mod shell;
mod shownnext;
mod spawned;
mod standin;
mod tested;
mod threefold;
mod volumes;
mod walls;
mod watch;
mod within;
mod without;
mod wrapped;
mod written;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use hosting::Hosting;
use journal::{Follow, Journal, Logs};
use kernel::{Event, ManualClock, Principal, PrincipalKind};
use runner::{Applied, Apply, Engine, Registry, RunInfo, StepInfo};
use serde_json::Value;

/// The stand-in for a program, which the tests here start where they
/// need one that says, reads, writes, waits and ends as they tell it
/// (`crates/hosting/standin`): built with this suite, and found by what
/// cargo says of where.
pub const STANDIN: &str = env!("CARGO_BIN_EXE_hosting-standin");

/// Walls as the system's own program holds them, made by the stand-in in the
/// place of the factory's program, which this one is not. The one way this
/// suite has of them.
#[cfg(unix)]
pub fn system_walls() -> hosting::Walls {
    hosting::wall::opens::opened_by(std::path::Path::new(STANDIN));
    held_here::as_said(hosting::Walls::system())
}

/// Where the system's walls may not be passed over (`crates/hosting/standin/walls.rs`).
#[cfg(unix)]
#[path = "../../standin/walls.rs"]
mod held_here;

pub struct Rig {
    pub engine: Engine,
    pub hosting: Hosting,
    pub clock: ManualClock,
    pub journal: Journal,
    /// The directory steps run in.
    pub dir: PathBuf,
    logs: Logs,
    /// The behaviours of the suite's own its tests make ([`plan`]).
    planned: Arc<plan::Planned>,
}

/// A test that fails part-way must not leave its services running, so the
/// rig takes down whatever is left when it goes out of scope, pass or panic.
impl Drop for Rig {
    fn drop(&mut self) {
        self.engine.halt();
        self.hosting.halt();
        // Every program this rig's factory started and that is still
        // running, a service as a step's, whether or not the factory
        // had kept that it started it: each leads its own group, and is
        // ended with it as the factory ends one, by asking the system.
        for pid in hosting::end_under(&self.dir) {
            eprintln!(
                "the test was over with a program its factory started still running; its group {pid} was ended"
            );
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

pub fn user() -> Principal {
    Principal {
        kind: PrincipalKind::User,
        id: "ada".into(),
        name: "Ada".into(),
        scopes: vec!["*".into()],
        key: None,
        held_back: Vec::new(),
        opens: kernel::Opens::Every,
    }
}

pub async fn soon<T>(what: &str, work: impl Future<Output = T>) -> T {
    match tokio::time::timeout(Duration::from_secs(30), work).await {
        Ok(value) => value,
        Err(_) => panic!("timed out waiting for: {what}"),
    }
}

async fn build(
    journal: &Journal,
    logs: &Logs,
    dir: &std::path::Path,
    planned: &Arc<plan::Planned>,
    says: bool,
    walls: hosting::Walls,
) -> (Engine, Hosting) {
    let hosting = Hosting::new(journal.clone(), logs.clone(), dir.join(".run")).await.unwrap();
    // This program is the test's: it cannot be started again as the
    // wrapper of what the factory starts, so the test's own process
    // stands in for one. A rig says so, or is told to (`wrapped.rs`).
    if says {
        hosting.stands_between();
    }
    // No walls but where a test asks for them, so that what the tests
    // start sees the device on every system (`Rig::holding`, `walls.rs`).
    hosting.holds_walls(walls);
    let own = link::own::Own::open(dir).unwrap();
    hosting.keeps_secrets_in(dir.join(".secrets"), own.at_rest());
    let mut registry = Registry::new();
    hosting.register(&mut registry);
    let engine = Engine::new(journal.clone(), logs.clone(), registry).await.unwrap();
    engine.set_behaviours(planned.clone());
    hosting.attach(&engine);
    let workdir = dir.to_path_buf();
    engine.set_workdirs(Arc::new(move |_| Some(workdir.clone())));
    (engine, hosting)
}

impl Rig {
    pub async fn new() -> Rig {
        Rig::made(true, hosting::Walls::Open).await
    }

    /// A factory that starts what it runs for somebody behind `walls`.
    #[cfg(unix)]
    pub async fn holding(walls: hosting::Walls) -> Rig {
        Rig::made(true, walls).await
    }

    /// A factory inside the test's program that did not say that it is.
    pub async fn that_said_nothing() -> Rig {
        Rig::made(false, hosting::Walls::Open).await
    }

    async fn made(says: bool, walls: hosting::Walls) -> Rig {
        let clock = ManualClock::new();
        let journal = Journal::memory(Arc::new(clock.clone())).await.unwrap();
        // Under the build's target directory: real disk, and cleaned with it.
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("hosting-{}", &kernel::id::secret()[..12]));
        std::fs::create_dir_all(&dir).unwrap();
        let logs = Logs::new(dir.join(".logs"));
        let planned = Arc::default();
        let (engine, hosting) = build(&journal, &logs, &dir, &planned, says, walls).await;
        Rig { engine, hosting, clock, journal, dir, logs, planned }
    }

    /// Stops the conductor without stopping what it started, then brings up
    /// a new one that has to find it all again.
    pub async fn restart(&mut self) {
        self.engine.halt();
        self.hosting.halt();
        let walls = self.hosting.walls();
        let (engine, hosting) = build(&self.journal, &self.logs, &self.dir, &self.planned, true, walls).await;
        hosting.resume().await.unwrap();
        engine.resume().await.unwrap();
        self.engine = engine;
        self.hosting = hosting;
    }

    /// What starts `plan`, a behaviour of the suite's own, told `params`.
    pub fn request(&self, plan: Arc<plan::Plan>, params: Value) -> Apply {
        let name = plan.named();
        self.planned.add(plan);
        Apply { params: kernel::fields(params), ..Apply::new(name, user()) }
    }

    /// Starts `plan`, told `params`.
    pub async fn apply(&self, plan: Arc<plan::Plan>, params: Value) -> Applied {
        self.engine
            .apply(self.request(plan, params))
            .await
            .unwrap_or_else(|err| panic!("apply failed: {}", err.message))
    }

    /// Starts `plan` and waits for its steps to finish.
    pub async fn run(&self, plan: Arc<plan::Plan>, params: Value) -> RunInfo {
        let applied = self.apply(plan, params).await;
        self.finished(&applied).await
    }

    pub async fn finished(&self, applied: &Applied) -> RunInfo {
        soon("the run to finish", self.engine.wait_run(applied.run.as_ref().expect("a run was started")))
            .await
            .unwrap()
    }

    pub async fn event(&self, topic: &str, wanted: impl Fn(&Event) -> bool) -> Arc<Event> {
        let mut follow = self.journal.follow(0, topic);
        soon(&format!("an event on `{topic}`"), async {
            loop {
                let event = follow.next().await.unwrap();
                if wanted(&event) {
                    return event;
                }
            }
        })
        .await
    }

    /// Follows output lines from now. Make this before starting whatever
    /// will print, since lines are not stored as events.
    pub fn lines(&self) -> Follow {
        self.journal.follow(self.journal.last_seq(), "log.line")
    }

    pub async fn events(&self, topics: &str) -> Vec<Event> {
        let query = journal::EventQuery { topics: topics.to_string(), limit: 10_000, ..Default::default() };
        self.journal.read(query).await.unwrap()
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }
}

/// Waits for a line of output containing `text`.
pub async fn line(lines: &mut Follow, text: &str) -> Arc<Event> {
    soon(&format!("a line containing `{text}`"), async {
        loop {
            let event = lines.next().await.unwrap();
            if event.data["text"].as_str().is_some_and(|line| line.contains(text)) {
                return event;
            }
        }
    })
    .await
}

pub fn step<'a>(run: &'a RunInfo, id: &str) -> &'a StepInfo {
    run.steps.iter().find(|step| step.step == id).unwrap_or_else(|| panic!("run has no step `{id}`"))
}

/// Whether a process with this pid is running (a zombie is not).
#[cfg(target_os = "linux")]
pub fn alive(pid: u32) -> bool {
    match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
        Ok(stat) => !stat.rsplit_once(')').is_some_and(|(_, rest)| rest.trim_start().starts_with(['Z', 'X'])),
        Err(_) => false,
    }
}

/// The same where the system keeps no such file: asked of the system as
/// the factory asks it.
#[cfg(not(target_os = "linux"))]
pub fn alive(pid: u32) -> bool {
    use sysinfo::{Pid, ProcessRefreshKind, ProcessStatus, ProcessesToUpdate, System};
    let Ok(mut system) = System::new() else { return false };
    let pid = Pid::from_u32(pid);
    system.refresh_processes_specifics(ProcessesToUpdate::Some(&[pid]), true, ProcessRefreshKind::nothing());
    system
        .process(pid)
        .is_some_and(|process| !matches!(process.status(), ProcessStatus::Zombie | ProcessStatus::Dead))
}

/// Waits, without sleeping, until every pid is gone.
pub async fn gone(pids: &[u32]) {
    soon("the processes to die", async {
        while pids.iter().any(|pid| alive(*pid)) {
            tokio::task::yield_now().await;
        }
    })
    .await;
}

pub fn pids(path: &std::path::Path) -> Vec<u32> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| line.trim().parse().ok())
        .collect()
}
