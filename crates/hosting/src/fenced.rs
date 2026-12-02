//! A command run for somebody other than the factory's owner: behind a wall.
//!
//! Everything the daemon starts runs as whoever runs the daemon. With no
//! wall a command reads what they can: the data folder, whose
//! `installation.secret` proves the folder and so signs in as the owner
//! (`/auth/once`), and the settings home, where the owner's terminal keeps
//! its session. So whoever could have a command run on this machine could
//! be its owner. That is every command started here for a step: a
//! blueprint's `shell` step (a pipeline's, a fleet's segment, a deploy's
//! build), a service and its health check, and a step a hub sends to this
//! device.
//!
//! What such a command is started behind, by who it is run for (the
//! principal of the instance whose step it is):
//!
//! - **The factory holds no walls** (`--walls off`, which whoever started
//!   it chose): none, for anybody, as an agent has none there.
//! - **The factory itself, and its owner in person** (their session, an
//!   instance they applied; never a key of theirs, which leaves their
//!   hands): none, as always. They hold the machine.
//! - **Anybody else**: the wall agents work behind ([`crate::wall`]),
//!   showing the system and the folders on the path to read, the project's
//!   folder to change (its repository but what git would run, which the
//!   daemon and the owner's own steps run with no wall), a home of its
//!   own where the home of whoever runs the daemon is, and nothing of the
//!   data folder, that home or the settings home. The network is the
//!   device's, as today. Where no wall can be held (no `bwrap`; Windows,
//!   macOS), the command is not started, and the step says so in a
//!   sentence ([`refused`]).
//!
//! Who is the owner is the factory's to say ([`Hosting::judged_by`]):
//! hosting knows no accounts. Told nothing, everybody but the factory
//! itself is walled.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use kernel::{BoxFut, Principal, PrincipalKind};
use serde::{Deserialize, Serialize};

use crate::repository::{self, Git};
use crate::{Hosting, Shown, Walls};

/// What no command walled here is shown, whatever it is given: where the
/// factory keeps its data, the home of whoever runs the daemon, and the
/// settings home of the product's command line there.
#[derive(Clone, Debug, Default)]
pub struct Apart {
    pub data: PathBuf,
    pub home: Option<PathBuf>,
    pub settings: PathBuf,
}

/// What the factory says of a command run for somebody.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ruled {
    /// It is the owner's own: started as it always was.
    Owner,
    /// Anybody else's: behind a wall, with these folders not shown though
    /// they are in what is (what a table keeps private from them).
    Walled { hidden: Vec<PathBuf> },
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
    /// The folder of the project it is run for, where that is not where
    /// it works (a service started in a folder of its project's).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<PathBuf>,
}

/// What a command is started behind: what holds the wall and what it is
/// told, with the command after it, and the home it is told it has.
#[derive(Clone, Debug)]
pub(crate) struct Held {
    pub args: Vec<OsString>,
    pub home: PathBuf,
}

impl Held {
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

    /// What a command run for `by`, of `project`, is started behind:
    /// nothing, where it is the owner's or the factory holds no walls; a
    /// wall; or, where one is due and none can be held, why it is not
    /// started.
    pub(crate) async fn fence(
        &self,
        by: &Principal,
        project: Option<&str>,
    ) -> Result<Option<Fenced>, String> {
        let walls = self.walls();
        if walls == Walls::Open || by.kind == PrincipalKind::System {
            return Ok(None);
        }
        let ruled = match self.inner.rules.get() {
            Some(rules) => rules(by.clone(), project.map(str::to_string)).await,
            None => Ruled::Walled { hidden: Vec::new() },
        };
        let Ruled::Walled { hidden } = ruled else { return Ok(None) };
        walls.can().map_err(|why| refused(&by.name, &why))?;
        // A key is somebody's own, apart from them: its home is its own.
        let actor = by.key.as_ref().map(|key| format!("key:{key}")).unwrap_or_else(|| by.actor());
        let home = self.run_dir().join("homes").join(folder_of(&actor));
        std::fs::create_dir_all(&home)
            .map_err(|err| format!("its home ({}) could not be made: {err}", home.display()))?;
        Ok(Some(Fenced { whose: by.name.clone(), home, hidden, base: None }))
    }

    /// What a command walled by `fenced` is started behind, working in
    /// `cwd` of `base` (its project's folder, or the folder a step with no
    /// project works in), with the folders of `path` to find programs in.
    pub(crate) fn held(&self, fenced: &Fenced, base: &Path, cwd: &Path, path: &str) -> Result<Held, String> {
        let apart = self.inner.apart.get().cloned().unwrap_or_default();
        let mut shown = Shown::starting_in(cwd);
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
        // What `$FACTORY_CLI` names, which comes with no credential.
        if let Some(program) = crate::proc::program() {
            shown.read(program);
        }
        shown.change(base);
        if !cwd.starts_with(base) {
            shown.change(cwd);
        }
        // All of the repository but what git would run: the daemon asks
        // git with no wall, and so do the owner's own steps. None, where
        // part of the project is kept from whoever it is run for: its
        // history would show what is hidden, as it would to an agent.
        if base.join(".git").exists() {
            let git = if fenced.hidden.is_empty() { Git::Write } else { Git::Off };
            repository::show(&mut shown, git, base, None);
            let lanes = std::fs::read_dir(base.join(".lanes")).into_iter().flatten().flatten();
            for lane in lanes {
                shown.read(&lane.path().join(".git"));
            }
        }
        for folder in &fenced.hidden {
            shown.hide(folder);
        }
        let args = self.walls().behind(&shown).map_err(|why| {
            format!(
                "A command run for {} is run behind a wall that keeps it from the factory's own data, and this one \
                 could not be made: {why}. Have it work in its project's folder",
                fenced.whose
            )
        })?;
        Ok(Held { args, home })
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
        let base = fenced.base.as_deref().unwrap_or(cwd);
        self.held(fenced, base, cwd, &path).map(Some)
    }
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
/// nothing but what every program behind one does.
pub(crate) fn checked(walled: Option<&Held>, script: &str) -> Result<tokio::process::Command, String> {
    let Some(walled) = walled else { return Ok(crate::script::command(script)?.into()) };
    let argv = walled.argv(read(script)?);
    let mut command = tokio::process::Command::new(&argv[0]);
    command.args(&argv[1..]).env_clear();
    command.envs(crate::wall::INHERITED.iter().filter_map(|name| Some((name, std::env::var(name).ok()?))));
    command.env("HOME", &walled.home);
    Ok(command)
}

/// The folder a step works in where it is walled: `workdir` where it is a
/// project's, and otherwise (the daemon's own folder) its home.
pub(crate) fn working(fenced: Option<&Fenced>, workdir: PathBuf, project: Option<&str>) -> PathBuf {
    match (fenced, project) {
        (Some(fenced), None) => fenced.home.clone(),
        _ => workdir,
    }
}
