//! A command run for a step: behind a wall, the owner's too.
//!
//! Everything the daemon starts runs as whoever runs the daemon. With no
//! wall a command reads what they can: the data folder, whose
//! `installation.secret` proves the folder and so signs in as the owner
//! (`/auth/once`), and the settings home, where the owner's terminal keeps
//! its session. So whoever could have a command run on this machine could
//! be its owner. That is every command started here for a step: a
//! blueprint's `shell` step (a pipeline's, a fleet's segment, a deploy's
//! build), a service and its health check, and a step a hub sends to this
//! device. And whoever could put code where a command runs it (a
//! `build.rs`, a Makefile, a test, an npm script that an agent or a member
//! wrote into the project) has it run by whoever's command that is: the
//! owner's own commands are walled for that.
//!
//! What such a command is started behind, by who it is run for (the
//! principal of the instance whose step it is):
//!
//! - **The factory itself** (`system`, its own upkeep, which runs only
//!   what the program says): none, as always.
//! - **The factory holds no walls** (`--walls off`, which whoever started
//!   it chose): none, for anybody, as an agent has none there.
//! - **Everybody else, the owner too**: the wall agents work behind
//!   ([`crate::wall`]), showing the system and the folders on the path to
//!   read, the toolchains found as the factory started, what the project's
//!   setting adds (`kernel::fenced`: folders to read and to change), the
//!   project's folder to change (its repository but what git would run,
//!   which the daemon and the owner's terminal run with no wall, and the
//!   worktrees of cards and builds that are there as it starts, or its own
//!   build's alone; one made later it reads; and none can be made where it
//!   has none, `crate::without`), a home of
//!   its own where the home of whoever runs the daemon is, and nothing of
//!   the data folder, that home or the settings home. The network is the
//!   device's, as today. Which folder it says that it works in (`cwd`) shows
//!   it nothing more: one that is neither in the project nor in a folder of
//!   the setting's is refused (`works_in`), for a step, a service at each
//!   start and its health check, and a step a hub sent.
//! - **The owner in person, where the project's setting says `wall: off`**
//!   and the owner said it: none, and the step's log says so.
//!
//! Where no wall can be held (no `bwrap`; Windows, macOS), the owner's
//! command runs with none, as the owner chose to run the factory there,
//! and its log says so; anybody else's is not started, and the step says
//! so in a sentence ([`refused`]).
//!
//! Who is the owner, and what a project's setting says, is the factory's
//! to say ([`Hosting::judged_by`]): hosting knows no accounts. Told
//! nothing, everybody but the factory itself is walled.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use kernel::{BoxFut, Principal, PrincipalKind};
use serde::{Deserialize, Serialize};

use crate::repository::{self, Git};
use crate::wall::refused::Marked;
use crate::without::Without;
use crate::{Hosting, Shown, Walls};

/// What no command walled here is shown, whatever it is given: where the
/// factory keeps its data, the home of whoever runs the daemon, and the
/// settings home of the product's command line there.
#[derive(Clone, Debug, Default)]
pub struct Apart {
    pub data: PathBuf,
    pub home: Option<PathBuf>,
    pub settings: PathBuf,
    /// The toolchains found as the factory started ([`crate::toolchains`]).
    pub toolchains: crate::toolchains::Toolchains,
}

/// What the factory says of a command run for somebody.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ruled {
    /// With no wall, for the reason said in its step's log: the owner's,
    /// where the project's setting says so.
    Open(String),
    /// Behind a wall showing this; `owner` where it is the owner's, which
    /// runs with none where no wall can be held.
    Walled { owner: bool, shows: Shows },
}

/// What a wall shows of a project, besides what every one does, as its
/// setting says (`kernel::fenced`), and what it hides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shows {
    /// Folders not shown though they are in what is (what a table keeps
    /// private from whoever it is run for).
    pub hidden: Vec<PathBuf>,
    /// Shown to read, and to change, besides.
    pub reads: Vec<PathBuf>,
    pub changes: Vec<PathBuf>,
    /// Whether the toolchains found as the factory started are shown.
    pub toolchains: bool,
    /// What its log is to say of the setting: a word of it that does not count.
    pub said: Option<String>,
}

impl Default for Shows {
    fn default() -> Self {
        Shows { hidden: Vec::new(), reads: Vec::new(), changes: Vec::new(), toolchains: true, said: None }
    }
}

/// How a command is started: behind a wall, or with none and, where it
/// is anybody's but the factory's, why, for its step's log.
#[derive(Clone, Debug)]
pub(crate) enum Fence {
    /// Behind this wall, with what its log is to say of the setting, if anything.
    Walled(Fenced, Option<String>),
    Open(Option<String>),
}

impl Fence {
    /// Its wall, where it has one; what it is to say of it said in `log`.
    pub fn walled(self, log: impl FnOnce(&str)) -> Option<Fenced> {
        match self {
            Fence::Walled(fenced, said) => {
                if let Some(said) = said {
                    log(&format!("run behind its wall: {said}"));
                }
                Some(fenced)
            }
            Fence::Open(why) => {
                if let Some(why) = why {
                    log(&format!("run with no wall: {why}"));
                }
                None
            }
        }
    }
}

fn yes() -> bool {
    true
}

/// How the factory says it, of a principal and the project the step is of.
pub type Rules = Arc<dyn Fn(Principal, Option<String>) -> BoxFut<'static, Ruled> + Send + Sync>;

/// A command's wall, as it is kept with what runs on (a service, started
/// again by itself): the home of its own, and what is hidden from it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fenced {
    /// Whose it is, by name, said where it cannot be held.
    pub whose: String,
    pub home: PathBuf,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hidden: Vec<PathBuf>,
    /// The folder of the project it is run for, kept with a service, which
    /// is asked at each start whether it still works in there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<PathBuf>,
    /// What its project's setting shows it besides, to read and to change.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reads: Vec<PathBuf>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub changes: Vec<PathBuf>,
    /// Whether it is shown the toolchains found as the factory started:
    /// found again at each start, so not kept.
    #[serde(default = "yes")]
    pub toolchains: bool,
}

/// What a command is started behind: what holds the wall and what it is
/// told, with the command after it, and the home it is told it has.
#[derive(Clone, Debug)]
pub(crate) struct Held {
    pub args: Vec<OsString>,
    pub home: PathBuf,
    /// Variables it is told besides: where the toolchains it is shown
    /// are, where the daemon was told so.
    pub told: Vec<(String, String)>,
    /// The mark its wall leaves once it is whole, where it was asked for
    /// one ([`crate::wall::refused`]).
    pub marked: Option<Arc<Marked>>,
    /// What it may only read that a command otherwise may change, and why:
    /// for its log.
    pub said: Option<String>,
    /// The project it is of, where that has no repository and it can make none.
    pub without: Option<Without>,
}

impl Held {
    /// All that is said of it as it is started, for what nobody waits for the
    /// end of (a service, a terminal): a command is told only once it failed
    /// for having no repository (`crate::shell`).
    pub fn says(&self) -> Option<String> {
        let without = self.without.as_ref().map(Without::says);
        let said: Vec<String> = [self.said.clone(), without].into_iter().flatten().collect();
        (!said.is_empty()).then(|| said.join(". "))
    }

    /// The environment of what is started behind it: nothing of the
    /// daemon's but what every program behind a wall inherits, its home
    /// its own, and where its toolchains are.
    pub fn dress(&self, command: &mut tokio::process::Command) {
        command.env_clear();
        command
            .envs(crate::wall::INHERITED.iter().filter_map(|name| Some((name, std::env::var(name).ok()?))));
        command.env("HOME", &self.home);
        command.envs(self.told.iter().map(|(name, value)| (name, value)));
    }

    /// What is started: what holds the wall, then `program` and its arguments.
    pub fn argv(&self, program: impl IntoIterator<Item = impl AsRef<std::ffi::OsStr>>) -> Vec<OsString> {
        let mut argv = self.args.clone();
        argv.extend(program.into_iter().map(|word| word.as_ref().to_os_string()));
        argv
    }
}

/// Why a command for `whose` is not started where no wall can be held.
pub fn refused(whose: &str, why: &str) -> String {
    format!(
        "A command run for {whose} is run behind a wall that keeps it from the factory's own data and the settings \
         of whoever runs it, and none can be held here: {why}. Only the factory's owner runs commands with none. \
         For everybody's to run with none, seeing this machine as whoever runs the factory does, its owner starts \
         it with `{cli} up --walls off`",
        cli = brand::CLI
    )
}

/// A folder's name made from who it is for, with nothing that leads out of it.
fn folder_of(actor: &str) -> String {
    actor.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect()
}

impl Hosting {
    /// Says what no walled command is shown ([`Apart`]). Said once, as the
    /// factory starts.
    pub fn keeps_apart(&self, apart: Apart) {
        let _ = self.inner.apart.set(apart);
    }

    /// Says who a command is run with no wall for ([`Rules`]). Said once,
    /// as the factory starts; unsaid, only for the factory itself.
    pub fn judged_by(&self, rules: Rules) {
        let _ = self.inner.rules.set(rules);
    }

    /// What a command run for `by`, of `project`, is started behind: a
    /// wall; none, where it is the factory's own, the factory holds no
    /// walls, or it is the owner's and the project's setting says so or
    /// no wall can be held; or, where one is due for anybody else and none
    /// can be held, why it is not started.
    pub(crate) async fn fence(&self, by: &Principal, project: Option<&str>) -> Result<Fence, String> {
        if by.kind == PrincipalKind::System {
            return Ok(Fence::Open(None));
        }
        let walls = self.walls();
        // Said once, by whoever started the factory so, and by `status`:
        // no step's log says it again.
        if walls == Walls::Open {
            return Ok(Fence::Open(None));
        }
        let ruled = self.ruled(by, project).await;
        let (owner, shows) = match ruled {
            Ruled::Open(why) => return Ok(Fence::Open(Some(why))),
            Ruled::Walled { owner, shows } => (owner, shows),
        };
        if let Err(why) = walls.can() {
            // The owner chose to run the factory where none can be held.
            return match owner {
                true => Ok(Fence::Open(Some(format!("none can be held here: {why}")))),
                false => Err(refused(&by.name, &why)),
            };
        }
        let mut shows = shows;
        let said = shows.said.take();
        Ok(Fence::Walled(self.for_actor(by, shows)?, said))
    }

    pub(crate) async fn ruled(&self, by: &Principal, project: Option<&str>) -> Ruled {
        match self.inner.rules.get() {
            Some(rules) => rules(by.clone(), project.map(str::to_string)).await,
            None => Ruled::Walled { owner: false, shows: Shows::default() },
        }
    }

    pub(crate) fn for_actor(&self, by: &Principal, shows: Shows) -> Result<Fenced, String> {
        // A key is somebody's own, apart from them: its home is its own.
        let actor = by.key.as_ref().map(|key| format!("key:{key}")).unwrap_or_else(|| by.actor());
        let home = self.run_dir().join("homes").join(folder_of(&actor));
        std::fs::create_dir_all(&home)
            .map_err(|err| format!("its home ({}) could not be made: {err}", home.display()))?;
        let Shows { hidden, reads, changes, toolchains, .. } = shows;
        let fenced = Fenced { whose: by.name.clone(), home, hidden, base: None, reads, changes, toolchains };
        Ok(fenced)
    }

    /// What a command walled by `fenced` is started behind, working in
    /// `cwd` of `base` (its project's folder, or the folder a step with no
    /// project works in), with the folders of `path` to find programs in.
    pub(crate) fn held(&self, fenced: &Fenced, base: &Path, cwd: &Path, path: &str) -> Result<Held, String> {
        self.held_with(fenced, base, cwd, path, &[], None)
    }

    /// The same, showing `files` besides, and leaving a mark in `mark`
    /// where whoever starts it is to know whether it began.
    pub(crate) fn held_with(
        &self,
        fenced: &Fenced,
        base: &Path,
        cwd: &Path,
        path: &str,
        files: &[&Path],
        mark: Option<&Path>,
    ) -> Result<Held, String> {
        let apart = self.inner.apart.get().cloned().unwrap_or_default();
        // Before anything is made or shown for it.
        let mut shown = Shown::starting_in(&works_in(&apart, fenced, base, cwd)?);
        for folder in [Some(&apart.data), Some(&apart.settings), apart.home.as_ref()].into_iter().flatten() {
            if !folder.as_os_str().is_empty() {
                shown.never(folder);
            }
        }
        // Its home of its own is where the home of whoever runs the daemon
        // is, and is found there by what it is told its home is.
        let home = match &apart.home {
            Some(home) => {
                shown.put(&fenced.home, home);
                home.clone()
            }
            None => {
                shown.change(&fenced.home);
                fenced.home.clone()
            }
        };
        shown.path(path);
        for file in files {
            shown.read(file);
        }
        // What `$FACTORY_CLI` names, which comes with no credential.
        if let Some(program) = crate::proc::program() {
            shown.read(program);
        }
        let mut told = Vec::new();
        if fenced.toolchains {
            for folder in &apart.toolchains.folders {
                // One that is, or is in, what is never shown is left out.
                if shown_of(&apart, folder).is_ok() {
                    shown.read(folder);
                    shown.without_credentials(folder);
                }
            }
            told.clone_from(&apart.toolchains.told);
        }
        for (folders, changes) in [(&fenced.reads, false), (&fenced.changes, true)] {
            for folder in folders {
                shown_of(&apart, folder).map_err(|why| {
                    format!(
                        "The project's setting {:?} {why}. Take it out of the setting",
                        kernel::fenced::ROW
                    )
                })?;
                if changes {
                    shown.change(folder)
                } else {
                    shown.read(folder)
                }
                shown.without_credentials(folder);
            }
        }
        // Where it works is in what is shown already, and is shown no other way.
        shown.change(base);
        // All of the repository but what git would run: the daemon asks
        // git with no wall, and so does the owner's terminal. None, where
        // part of the project is kept from whoever it is run for: its
        // history would show what is hidden, as it would to an agent.
        // Where what git goes by there cannot be held, it is not started, or
        // told that the repository is only read: a build that fails with
        // nothing but the system's words for it says nobody what to do.
        let mut said = None;
        // A project that has none is given none by its commands. What works
        // in a home of its own is no project's, and makes there what it likes.
        let none = repository::has_none(base);
        let without = (none && base != fenced.home).then(|| Without(base.to_path_buf()));
        if without.is_some() {
            let unheld = repository::show_none(&mut shown, base);
            said =
                unheld.map(|unheld| format!("{} is only there to read: {}", unheld.only.words(), unheld.why));
        }
        if !none {
            let git = if fenced.hidden.is_empty() { Git::Write } else { Git::Off };
            let unheld = match repository::show_worktrees(&mut shown, base) {
                Ok(()) => repository::show(&mut shown, git, base, None),
                Err(unheld) => Some(unheld),
            };
            if let Some(unheld) = unheld {
                if unheld.stops() {
                    return Err(format!("A command run for {} is not started: {}", fenced.whose, unheld.why));
                }
                said = Some(format!("{} is only there to read: {}", unheld.only.words(), unheld.why));
            }
        }
        for folder in &fenced.hidden {
            shown.hide(folder);
        }
        let marked = mark.and_then(|folder| shown.marks(folder).ok()).map(Arc::new);
        // Its home is kept from one command to the next, and a command before
        // may have left a link where something is laid now.
        let readied = shown.readied(&fenced.home);
        let args = readied.and_then(|()| self.walls().held(&shown)).map_err(|why| {
            format!(
                "A command run for {} is run behind a wall that keeps it from the factory's own data, and this one \
                 could not be made: {why}. Have it work in its project's folder",
                fenced.whose
            )
        })?;
        Ok(Held { args, home, told, marked, said, without })
    }

    /// What a service walled by `fenced` is started behind, in `cwd`, with
    /// `env` said for it: nothing where it has no wall.
    pub(crate) fn walled(
        &self,
        fenced: Option<&Fenced>,
        cwd: &Path,
        env: &std::collections::BTreeMap<String, String>,
    ) -> Result<Option<Held>, String> {
        let Some(fenced) = fenced else { return Ok(None) };
        let path = env.get("PATH").cloned().or_else(|| std::env::var("PATH").ok()).unwrap_or_default();
        // Each is kept with its project's folder; one that said none would be of no project.
        let base = fenced.base.as_deref().unwrap_or(&fenced.home);
        self.held(fenced, base, cwd, &path).map(Some)
    }
}

/// The folder that a command walled by `fenced` works in, every link in
/// `cwd` followed: in `base`, or in a folder the project's setting shows it.
/// Anywhere else it is not started: whoever names where it works would else
/// be shown whatever they named. A sentence of why not, for whoever meets it.
fn works_in(apart: &Apart, fenced: &Fenced, base: &Path, cwd: &Path) -> Result<PathBuf, String> {
    let whole = kernel::whole::whole;
    let at = whole(cwd).map_err(|_| format!("the working directory {} does not exist", cwd.display()))?;
    let shown = std::iter::once(base).chain(fenced.reads.iter().chain(&fenced.changes).map(PathBuf::as_path));
    if shown.filter_map(|folder| whole(folder).ok()).any(|folder| kernel::whole::within(&at, &folder)) {
        return Ok(at);
    }
    let not = format!("A command run for {} is not started", fenced.whose);
    // Behind a link in the place of the lanes: that is what is in the way.
    if let Some(unheld) = repository::behind_a_link(base, &at) {
        return Err(format!("{not}: {}", unheld.why));
    }
    let not = format!("{not}: it says that it works (`cwd`) in `{}`", at.display());
    if base == fenced.home {
        return Err(format!(
            "{not}, and a step of no project here works in a home of its own and nowhere outside it. Have it run in \
             the project whose folder that is, or say no `cwd`"
        ));
    }
    let row = kernel::fenced::ROW;
    if shown_of(apart, &at).is_err() {
        return Err(format!(
            "{not}, which is outside its project and is, holds or is in what is never shown to a command (the \
             factory's own data, the settings and the whole home of whoever runs it). The project's setting {row:?} \
             cannot name it either: have it work in its project's folder"
        ));
    }
    Err(format!(
        "{not}, which is neither in its project's folder nor in one that the project's setting {row:?} names. To have \
         it work there, somebody with `shell` adds that folder to the setting, under `changes`, or under `reads` for \
         it only to be read (`{cli} help wall`)",
        cli = brand::CLI
    ))
}

/// Whether `folder` may be shown to a command of a project's, by its
/// setting or as a toolchain: not one that is, holds or is in the data
/// folder or the settings home, nor one that is or holds the home of
/// whoever runs the daemon. A sentence of why not.
fn shown_of(apart: &Apart, folder: &Path) -> Result<(), String> {
    let real = |path: &Path| kernel::whole::whole(path).unwrap_or_else(|_| path.to_path_buf());
    let folder = real(folder);
    let kept = [&apart.data, &apart.settings].into_iter().filter(|kept| !kept.as_os_str().is_empty());
    if kept.map(|kept| real(kept)).any(|kept| folder.starts_with(&kept) || kept.starts_with(&folder)) {
        return Err(format!(
            "shows `{}`, which is or holds the factory's own data or the settings of whoever runs it: those are \
             never shown to a command",
            folder.display()
        ));
    }
    if apart.home.as_deref().is_some_and(|home| real(home).starts_with(&folder)) || folder == Path::new("/") {
        return Err(format!(
            "shows `{}`, which holds the home of whoever runs the factory: name the folders in it that are needed",
            folder.display()
        ));
    }
    Ok(())
}

/// The words that have the system's shell read `script` behind a wall,
/// as [`crate::script::command`] has it read one anywhere: a wall is held
/// on Linux alone, where that is one program and its arguments.
pub(crate) fn read(script: &str) -> Result<Vec<OsString>, String> {
    let read = crate::script::command(script)?;
    Ok(std::iter::once(read.get_program()).chain(read.get_args()).map(|word| word.to_os_string()).collect())
}

/// The command a health check written for a shell is run by: the system's
/// shell, behind `walled` where the service has a wall, inheriting there
/// nothing but what every program behind one does, and with none nothing
/// but what every program started with none does ([`crate::proc::clean`]).
pub(crate) fn checked(walled: Option<&Held>, script: &str) -> Result<tokio::process::Command, String> {
    let Some(walled) = walled else {
        // With none, from a clean environment, as the service it checks.
        let mut command: tokio::process::Command = crate::script::command(script)?.into();
        crate::proc::clean(&mut command);
        return Ok(command);
    };
    let argv = walled.argv(read(script)?);
    let mut command = tokio::process::Command::new(&argv[0]);
    command.args(&argv[1..]);
    walled.dress(&mut command);
    Ok(command)
}

/// The folder a step works in: `workdir`, its project's. Where it is walled
/// and has no project here (a hub may send a step of one that only the hub
/// has), that is the daemon's own folder, which is nobody's to be shown: it
/// works in its home.
pub(crate) fn working(fenced: Option<&Fenced>, workdir: PathBuf, cx: &runner::ActionCx) -> PathBuf {
    let here = cx.project().and_then(|project| cx.engine().workdir_of(Some(project)));
    match (fenced, here) {
        (Some(fenced), None) => fenced.home.clone(),
        _ => workdir,
    }
}
