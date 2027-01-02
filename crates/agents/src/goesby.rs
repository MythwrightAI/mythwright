//! What the program of an agent held to `read` or `edit` goes by.
//!
//! Its program reads settings as it starts, in its home and in the project it
//! works in, and such a file can name commands to run and let any command
//! pass. The agent writes in both. So its package has it started to read none
//! of them (`agent.args`), and two things here see to the rest:
//!
//! - **What of the person's own settings goes along** ([`Agents::goes_by`]):
//!   the keys the package lists and no other (`extensions::goesby`), read from
//!   the person's own file and from nowhere else, written out anew for each
//!   start as a file only this user can read, out of the reach of every agent,
//!   laid behind the wall to be read, and taken away once the turn is over
//!   ([`Settings`]). Where the factory holds the sign-in nothing of the
//!   person's goes along;
//! - **what stands at the names its program would read them under**
//!   ([`Agents::lays_empties`]): the person's, to be read, or an empty one. For
//!   a program that has no such arguments that is all that holds it.
//!
//! What a project says to whoever works in it is told as text
//! (`crate::guides`).

use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use extensions::goesby::Held;
use hosting::opened::Folder;
use hosting::unsaid::Unsaid;
use hosting::wall::links_to;
use serde_json::{Map, Value};

use crate::signins::Handed;
use crate::walled::{Behind, Needs, place};
use crate::{Agents, Extension, Slot};

/// The name its program finds that file by, behind a wall.
const WITHIN: &str = "/.factory-settings.json";

/// The folder of those files, in the one of what is kept of an agent's homes.
const SETTINGS: &str = "settings";

/// The folder of what is laid as an empty one: no agent can be called it.
const EMPTIES: &str = ".empties";

/// The most that is read of a person's settings.
const LONGEST: usize = 1024 * 1024;

/// What one start goes by of the person's settings.
#[derive(Default)]
pub(crate) struct GoesBy {
    /// The file it is handed, as its program finds it.
    pub settings: Option<PathBuf>,
    /// The keys that were there and are not handed over, by name.
    pub left_out: Vec<String>,
    /// Each secret it is handed, and what is said in its place.
    secrets: Vec<(String, String)>,
    /// The file, gone with this.
    pub file: Option<Settings>,
}

impl GoesBy {
    /// Whether it holds what is to be taken out of what the program says.
    pub(crate) fn holds_secrets(&self) -> bool {
        !self.secrets.is_empty()
    }

    /// What takes that out.
    pub(crate) fn unsaid(&self) -> Unsaid {
        Unsaid::of(self.secrets.clone())
    }
}

/// The file of settings written for one start, taken away as this is dropped.
pub(crate) struct Settings {
    at: PathBuf,
    /// Its program may go on without this daemon: the file is then there until
    /// the turn has ended (`Agents::settings_gone`).
    pub stays: bool,
}

impl Drop for Settings {
    fn drop(&mut self) {
        if !self.stays {
            let _ = std::fs::remove_file(&self.at);
        }
    }
}

/// Whether `slot` is held to its commands: on `read` or `edit`.
pub(crate) fn is_held(slot: &Slot) -> bool {
    slot.permission_mode != "full"
}

impl Agents {
    /// What the package of `slot` says its program is handed, where the slot is
    /// held and it says any.
    pub(crate) fn held_package(&self, slot: &Slot) -> Option<(Arc<Extension>, Held)> {
        let package = self.extension(&slot.adapter).filter(|_| is_held(slot))?;
        let held = package.held.clone()?;
        Some((package, held))
    }

    /// The home of whoever runs the daemon. Where a system has no `HOME`, it
    /// says the same another way.
    pub(crate) fn persons_home(&self) -> Option<PathBuf> {
        let said = || std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from);
        self.inner.config.user_home.clone().or_else(said).filter(|home| home.is_absolute())
    }

    /// What `slot`'s program is handed of the person's settings for the start
    /// `id`, working in `workdir`: `drawn` where the factory holds its sign-in,
    /// `names_a_model` where a model is said for it, and `behind` its wall,
    /// which is made to show the file. The sentence says why
    /// it is not to be started: it never holds a value.
    pub(crate) async fn goes_by(
        &self,
        slot: &Slot,
        workdir: &Path,
        (drawn, names_a_model): (bool, bool),
        behind: Option<&mut Behind>,
        id: &str,
    ) -> Result<GoesBy, String> {
        let nothing = GoesBy::default;
        let Some((package, held)) = self.held_package(slot).filter(|_| !drawn) else { return Ok(nothing()) };
        let Some(listed) = &held.settings else { return Ok(nothing()) };
        let Some(file) = self.persons_settings(&package, &listed.from) else { return Ok(nothing()) };
        let said = read(&file).map_err(|why| {
            format!(
                "`{}` was not started: {why}. How whoever runs the daemon signs in may be said there, and it is \
                 handed what its package lists of it. Put the file right, or have the agent draw a sign-in the \
                 factory holds (`{} help signin`)",
                slot.name,
                brand::CLI
            )
        })?;
        let along = listed.along(&said, names_a_model);
        let left_out = along.left_out;
        if along.says.is_empty() {
            return Ok(GoesBy { left_out, ..nothing() });
        }
        let whose = self.written_by_agents(slot, (&file, &listed.from), behind.is_some()).await;
        if let Some(whose) = whose.map_err(|why| format!("`{}` was not started: {why}", slot.name))? {
            return Err(format!(
                "`{}` was not started: `{}`, the settings of whoever runs the daemon, is kept in {whose}, where an \
                 agent may write it, and an agent held to `{}` is handed none that an agent may have written. Keep \
                 that file in a folder that is no agent's to change, or have the agent draw a sign-in the factory \
                 holds (`{} help signin`)",
                slot.name,
                file.display(),
                slot.permission_mode,
                brand::CLI
            ));
        }
        let mut behind = behind;
        if let Some((key, command)) = &along.command {
            self.holds_command(slot, workdir, behind.as_deref_mut(), command).map_err(|why| {
                format!(
                    "`{name}` was not started: `{key}` in `{at}` names a command that its program runs to sign in, \
                     and an agent held to `{mode}` goes by it only where it can put no other in its place. {why}. \
                     Put the command in a script of its own, name it there by its whole path and nothing more, and \
                     list it under what the agent may read (`{cli} agent add {name} --reads <the script>`); or give \
                     the agent a sign-in the factory holds (`{cli} help signin`)",
                    name = slot.name,
                    at = file.display(),
                    mode = slot.permission_mode,
                    cli = brand::CLI
                )
            })?;
        }
        let secrets = along.secrets.into_iter();
        let secrets = secrets.map(|(key, value)| (value, format!("[`{key}` of the settings]"))).collect();
        let at = self.settings_of(&slot.name, id);
        let written = serde_json::to_vec(&Value::Object(along.says)).map_err(std::io::Error::from);
        written.and_then(|text| hosting::owned::write(&at, &text)).map_err(|err| {
            format!(
                "`{}` was not started: the settings it is handed could not be written to `{}` ({err})",
                slot.name,
                at.display()
            )
        })?;
        let settings = match behind {
            Some(behind) => {
                behind.shown.read_at(&at, Path::new(WITHIN));
                PathBuf::from(WITHIN)
            }
            None => at.clone(),
        };
        let file = Some(Settings { at, stays: false });
        Ok(GoesBy { settings: Some(settings), left_out, secrets, file })
    }

    /// The person's own settings, where they have any: in a folder they told
    /// the program to keep its things in, where the daemon was started with a
    /// variable that names one, and otherwise in their home.
    fn persons_settings(&self, package: &Extension, from: &str) -> Option<PathBuf> {
        let from = Path::new(from);
        let variables = package.signin.iter().flat_map(|by| by.variables());
        let mut folders = variables.filter_map(std::env::var_os).map(PathBuf::from);
        let named = folders.find(|folder| folder.is_absolute() && folder.is_dir());
        let at = match (named, package.wall.from_its_folder(from)) {
            (Some(folder), Some(within)) => folder.join(within),
            _ => self.persons_home()?.join(from),
        };
        at.symlink_metadata().is_ok().then_some(at)
    }

    /// Whose the file at `path` is, the person's `from`, or a link on the way
    /// to it, where it is in a place that agents write in. Where walls are held
    /// (`walled`) that is also a folder that `slot`, or another agent with a
    /// wall, was given to change.
    async fn written_by_agents(
        &self,
        slot: &Slot,
        (path, from): (&Path, &str),
        walled: bool,
    ) -> Result<Option<String>, String> {
        // It was read a moment ago: one that is gone since may have been put away by an agent that wrote it.
        let (to, links) =
            links_to(path).map_err(|err| format!("`{}` is no longer there ({err})", path.display()))?;
        let places = || links.iter().chain([&to]);
        let whose = places().find_map(|place| {
            if place.starts_with(whole(&self.inner.config.home)) {
                return Some("an agent's own folder".to_string());
            }
            let project = self.inner.studio.projects.that_holds(place)?;
            Some(format!("the project `{project}`"))
        });
        if whose.is_some() || !walled {
            return Ok(whose);
        }
        let home = self.persons_home();
        // At the name in the home its wall holds the file itself, in a folder it may change too. Another agent's
        // package may not name it, and then nothing does.
        let held = home.as_deref().map(|home| whole(home).join(from));
        let slots = self.slots().await.map_err(|err| format!("the agents could not be read ({err})"))?;
        let others = slots.iter().filter(|other| other.name != slot.name && other.wall && !other.external());
        Ok([slot].into_iter().chain(others).find_map(|agent| {
            let is_held = |at: &Path| agent.name == slot.name && held.as_deref() == Some(at);
            let changes = agent.changes.iter().filter_map(|written| place(written, home.as_deref()));
            let mut changes = changes.map(|folder| whole(&folder));
            let one = changes.any(|folder| places().any(|at| at.starts_with(&folder) && !is_held(at)));
            one.then(|| format!("a folder that `{}` was given to change", agent.name))
        }))
    }

    /// Whether `command` is one file that the agent can put no other in the
    /// place of, and nothing more; the sentence says why not.
    fn holds_command(
        &self,
        slot: &Slot,
        workdir: &Path,
        behind: Option<&mut Behind>,
        command: &str,
    ) -> Result<(), String> {
        let path = Path::new(command);
        // As a shell reads it, it is one word that says itself.
        let plain = |c: char| c.is_alphanumeric() || "/._-+@%,:".contains(c);
        let down = path.components().all(|part| matches!(part, Component::RootDir | Component::Normal(_)));
        if !path.is_absolute() || !down || !command.chars().all(plain) {
            return Err("What is said there is not one whole path to a file and nothing more".into());
        }
        let Ok((to, links)) = links_to(path) else {
            return Err("There is no file at the path said there".into());
        };
        if !to.is_file() {
            return Err("What is at the path said there is not a file".into());
        }
        let home = self.persons_home();
        let project = slot.project.as_ref().and_then(|project| self.inner.studio.projects.dir_of(project));
        let its_own = [self.inner.config.home.clone(), workdir.to_path_buf()].into_iter().chain(project);
        let changes = slot.changes.iter().filter_map(|written| place(written, home.as_deref()));
        let its_own: Vec<PathBuf> = its_own.chain(changes).map(|folder| whole(&folder)).collect();
        // The path as it is written counts too: what is on the way to a link there is as much the agent's.
        let ways = [path.to_path_buf(), to];
        for at in links.iter().chain(&ways) {
            if let Some(folder) = its_own.iter().find(|folder| at.starts_with(folder)) {
                return Err(format!(
                    "The file said there is come to in `{}`, which it may change",
                    folder.display()
                ));
            }
        }
        match behind {
            Some(behind) => behind.shown.hold_as_it_is(path).map_err(|why| format!("Behind its wall, {why}")),
            None => Ok(()),
        }
    }

    fn settings_of(&self, slot: &str, id: &str) -> PathBuf {
        self.records_of(slot).join(SETTINGS).join(format!("{id}.json"))
    }

    /// The turn `id` of `slot` has ended, however it did, and the settings it
    /// was handed go.
    pub(crate) fn settings_gone(&self, slot: &str, id: &str) {
        let _ = std::fs::remove_file(self.settings_of(slot, id));
    }

    /// Takes away what a daemon that was stopped left of those files, but of
    /// the turns `in_hand`, whose programs may have gone on.
    pub(crate) fn settings_swept(&self, in_hand: &[(String, String)]) {
        let agents = std::fs::read_dir(self.records_of("")).into_iter().flatten().flatten();
        for agent in agents {
            let slot = agent.file_name();
            let files = std::fs::read_dir(agent.path().join(SETTINGS)).into_iter().flatten().flatten();
            for file in files.map(|file| file.path()) {
                let turn = file.file_stem().unwrap_or_default();
                if !in_hand.iter().any(|(id, of)| turn == id.as_str() && slot == of.as_str()) {
                    let _ = std::fs::remove_file(&file);
                }
            }
        }
    }

    /// Lays an empty one at each name that the program of a held agent goes by
    /// and is not shown the person's at: in its home `own`, seen at `home`; in
    /// each of `pointed`, a folder of its own that it is shown in place of one
    /// it is pointed at; and at the top of `own` itself, where `handed` points
    /// its program there. None in `theirs`, folders of the person's that it is
    /// shown to change: what holds the wall would leave an empty file there.
    pub(crate) fn lays_empties(
        &self,
        shown: &mut hosting::Shown,
        needs: &Needs,
        (home, own): (Option<&Path>, &Path),
        handed: Option<&Handed>,
        (pointed, theirs): (&[PathBuf], &[PathBuf]),
    ) -> Result<(), String> {
        shown.holds_in_its_own();
        let given = |at: &Path| theirs.iter().any(|given| at.starts_with(given) || given.starts_with(at));
        if let Some(home) = home {
            let real = whole(home);
            let theirs = |read: &Path| handed.is_none() && links_to(&home.join(read)).is_ok();
            let laid = needs.laid_empty(theirs).filter(|(path, _)| !given(&real.join(path)));
            for (path, folder) in laid {
                shown.lay_to_read(&self.empty_one(needs, path, folder)?, home, path);
            }
        }
        let itself = handed.is_some_and(|handed| {
            handed.folders.iter().any(|folder| folder == own)
                && handed.gains.values().any(|value| Path::new(value) == own)
        });
        for (at, is_own) in
            pointed.iter().map(|at| (at.as_path(), false)).chain(itself.then_some((own, true)))
        {
            let theirs = |read: &Path| {
                let within = needs.from_its_folder(read);
                !is_own && within.is_some_and(|within| links_to(&at.join(within)).is_ok())
            };
            for (path, folder) in needs.laid_empty(theirs) {
                if let Some(within) = needs.from_its_folder(path)
                    && !given(&whole(at).join(within))
                {
                    shown.lay_to_read(&self.empty_one(needs, path, folder)?, at, within);
                }
            }
        }
        Ok(())
    }

    /// The factory's own empty one for `path`, there and as it should be.
    fn empty_one(&self, needs: &Needs, path: &Path, folder: bool) -> Result<PathBuf, String> {
        let kept = self.records_of(EMPTIES);
        let not = |at: &Path, err: std::io::Error| {
            format!("what is laid empty in the agent's home could not be made at `{}` ({err})", at.display())
        };
        if folder {
            let at = kept.join("folder");
            std::fs::create_dir_all(&at).map_err(|err| not(&at, err))?;
            return Ok(at);
        }
        let says =
            path.to_str().and_then(|path| needs.empty.get(path)).map(String::as_str).unwrap_or_default();
        // Named by what it says, so that every agent's is one file.
        let name: String = says.bytes().map(|byte| format!("{byte:02x}")).collect();
        let at = kept.join(format!("file{name}"));
        if std::fs::read(&at).ok().as_deref() != Some(says.as_bytes()) {
            hosting::owned::write(&at, says.as_bytes()).map_err(|err| not(&at, err))?;
        }
        Ok(at)
    }
}

/// What a person's settings say: nothing for a file with nothing in it. The
/// sentence names the file and says nothing of what is in it.
fn read(at: &Path) -> Result<Map<String, Value>, String> {
    let not = |why: &str| format!("`{}` {why}", at.display());
    let (to, _) = links_to(at).map_err(|err| not(&format!("cannot be read ({err})")))?;
    let (Some(folder), Some(name)) = (to.parent(), to.file_name()) else { return Err(not("is no file")) };
    let read = Folder::at(folder).and_then(|folder| folder.read(name, LONGEST + 1));
    let text =
        read.map_err(|err| not(&format!("cannot be read ({err})")))?.ok_or_else(|| not("is no file"))?;
    if text.len() > LONGEST {
        return Err(not("is longer than any settings are"));
    }
    if text.iter().all(u8::is_ascii_whitespace) {
        return Ok(Map::new());
    }
    match serde_json::from_slice(&text) {
        Ok(Value::Object(said)) => Ok(said),
        // Where it goes wrong would be said with what is there.
        _ => Err(not("does not read as settings (a JSON object)")),
    }
}

fn whole(path: &Path) -> PathBuf {
    kernel::whole::whole(path).unwrap_or_else(|_| path.to_path_buf())
}
