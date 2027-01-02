//! An agent behind a wall: what its program is shown of the device.
//!
//! [`hosting::wall`] holds a wall and knows nothing of agents. This says
//! what an agent's is made of. Its program is started as whoever runs the
//! daemon, and with no wall could read what they can: the session of the
//! person signed in, the factory's own secret, every other agent's
//! credential, the keys in their home. Its slot's scopes say what it may
//! ask of the factory; the wall is what makes asking the only way.
//!
//! Behind its wall an agent's program is shown:
//!
//! - the system, and the folders on the path, to read. One held to its commands
//!   is told a path of those alone that it can put nothing in (`crate::bare`);
//! - where it works, to change: its project, or the folder of its own
//!   there that a turn names (a card's worktree), with the rest of the
//!   project to read. One held to `read` may change neither;
//! - a home of its own, where the home of whoever runs the daemon is:
//!   one for what it is asked in the open, and one for each channel
//!   kept to its members that it is asked in (`crate::kept`), so that
//!   what its program keeps of such a channel is there for that
//!   channel's turns and for no other;
//! - its own credential and the command-line program, to read;
//! - what it signs in with: the sign-in it was handed, where it draws one
//!   the factory holds, and otherwise, in whichever of its homes, only what
//!   its package says is its sign-in, of what its program keeps in the home
//!   of whoever runs it, where it is; the rest of what its program keeps is
//!   that home's own. A folder its program is pointed at in place of its
//!   usual one (handed as a sign-in, or named to the daemon by a variable)
//!   is shown the same way: a folder of its home is there, with the sign-in
//!   of the real one in it (`pointed_at`). One whose sign-in its package
//!   does not tell from the rest is shown all of what it keeps, as one
//!   place, and has no home of its own (`crate::kept::Theirs`);
//! - its program's settings, to read, where its package names them
//!   (`agent.wall.reads`): the person's own starts of the program go by the
//!   same files with no wall, and such a file can name commands to run. For one
//!   held to `read` or `edit` an empty one is laid where the person has none,
//!   or where theirs is not shown (`crate::goesby`);
//! - and what its slot adds, to read (`reads`) and to change (`changes`).
//!
//! What a table of its project keeps private (`reads`, `studio::closed`)
//! is hidden from an agent that does not hold what it is kept under: the
//! folder its records are files in, the copies of it in cards' worktrees,
//! and the repository, whose history has them too.
//!
//! A repository's own folder (`.git`) is shown to read and never to
//! change: what is written there (a hook, a setting) is run by whoever
//! next asks git for something, and that is the daemon, with no wall.
//! What an agent changed is committed for it by the behaviour that gave
//! it the work.
//!
//! What a package says its program needs there, and what a turn behind
//! one is started with, are the package's (`extensions::walled`), offered
//! here under the names they always had.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use hosting::{Shown, Walls};
use kernel::remembered::Home;
use kernel::{Error, Principal, Result};

pub use extensions::walled::{Behind, Needs, Readies, said};
pub(crate) use extensions::walled::{folders, hint, may_be_the_walls, place};

use crate::repository::{self, Git};
use crate::signins::Handed;
use crate::{Agents, Slot, SlotSpec};

impl Agents {
    /// What is said besides, of a program that did not do behind a wall
    /// what it was started for, when its package is not the one of its
    /// name that came with this installation: that one may say what the
    /// program needs there, and this one was installed before it did.
    pub(crate) fn package_note(&self, adapter: &str) -> Option<String> {
        self.behind_what_came().iter().any(|name| name == adapter).then(|| {
            format!(
                "Its package `{adapter}` is not the one that came with this installation, which may say more of \
                 what its program needs behind a wall: `{cli} package update {adapter}` takes that one, and keeps \
                 this one beside it.",
                cli = brand::CLI
            )
        })
    }

    /// A failed turn's sentence, with what [`hint`] and [`Self::package_note`] add.
    pub(crate) fn hinted(&self, adapter: &str, message: String, walled: bool, code: Option<i32>) -> String {
        let note =
            self.package_note(adapter).filter(|_| walled && code.is_some() && may_be_the_walls(&message));
        let message = hint(message, walled, code);
        match note {
            Some(note) => format!("{message} {note}"),
            None => message,
        }
    }

    /// What `spec` makes of a slot's wall: whether it has one, and what it
    /// is shown there. Said, each is as said; unsaid, as the slot had it;
    /// and a new slot has a wall and is shown nothing more.
    ///
    /// With no wall its program sees this device as whoever runs the daemon
    /// does, and a folder added is a folder of theirs. Either gives what
    /// running a command here gives, so making such an agent, or saying
    /// anything of one that is, takes being allowed to run them.
    pub(crate) fn wall_of(
        &self,
        spec: &SlotSpec,
        existing: Option<&Slot>,
        by: &Principal,
    ) -> Result<(bool, Vec<String>, Vec<String>)> {
        let wall = spec.wall.or(existing.map(|slot| slot.wall)).unwrap_or(true);
        let reads = match &spec.reads {
            Some(said) => folders(said, "may read")?,
            None => existing.map(|slot| slot.reads.clone()).unwrap_or_default(),
        };
        let changes = match &spec.changes {
            Some(said) => folders(said, "may change")?,
            None => existing.map(|slot| slot.changes.clone()).unwrap_or_default(),
        };
        if by.can("shell") {
            return Ok((wall, reads, changes));
        }
        if !wall {
            return Err(Error::denied(format!(
                "an agent with no wall has a program that sees this device as whoever runs the daemon does, and \
                 saying anything of one takes `shell`, which {} does not hold. Give it a wall (`wall: on`), or ask \
                 someone who holds `shell`",
                by.name
            )));
        }
        if !reads.is_empty() || !changes.is_empty() {
            return Err(Error::denied(format!(
                "showing an agent more of this device than its work ({}) takes `shell`, which {} does not hold",
                reads.iter().chain(&changes).cloned().collect::<Vec<_>>().join(", "),
                by.name
            )));
        }
        Ok((wall, reads, changes))
    }

    /// Whether `turn` was told folders to hide and nothing hid them: its
    /// agent works with no wall, or the factory holds none.
    pub(crate) async fn unhidden(&self, turn: &crate::TurnInfo) -> bool {
        if turn.hidden.is_empty() {
            return false;
        }
        let walled = self.slot(&turn.slot).await.is_ok_and(|slot| slot.wall);
        !walled || self.inner.hosting.walls() == Walls::Open
    }

    /// What `slot`'s program is started behind for a turn taken in
    /// `workdir`, holding `handed` if it draws a sign-in; nothing, where
    /// it has no wall or the factory holds none. `kept` is the channel
    /// kept to its members that the turn is of, where it is of one: its
    /// home is then that channel's. `hidden` are folders of its project,
    /// from the project's top, it is not shown, wherever it works there.
    pub(crate) fn behind(
        &self,
        slot: &Slot,
        workdir: &Path,
        handed: Option<&Handed>,
        env: &BTreeMap<String, String>,
        (holds, kept, hidden): (bool, Option<&str>, &[String]),
    ) -> Option<Behind> {
        let walls = self.inner.hosting.walls();
        if !slot.wall || walls == Walls::Open {
            return None;
        }
        let config = &self.inner.config;
        let home = self.persons_home();
        let mut shown = Shown::starting_in(workdir);
        shown.never(&config.data);
        shown.path(env.get("PATH").map(String::as_str).unwrap_or_default());

        // A home of its own, where the home of whoever runs the daemon is:
        // what its program looks for there it finds, or makes, in its own.
        // For a turn of a kept channel, the one that is that channel's.
        let own = self.home_for(&slot.name, kept);
        // Why it is not to be started after all, where something is so.
        let mut cannot = self.home_made(&slot.name, kept).err();
        if let Some(home) = &home {
            shown.never(home);
            shown.put(&own, home);
        }
        shown.change(&own);

        // Who it is to the factory, and the program it asks the factory with.
        // It is in a folder that an agent of no project may change: by its own
        // name there, and by no link.
        let token = self.token_path(&slot.name);
        if let (Some(folder), Some(name)) = (token.parent(), token.file_name()) {
            shown.read_within(folder, Path::new(name));
        }
        // And its project's measuring key, where it is handed one (`Agents::environment`).
        if let Some(project) = slot.project.as_ref().filter(|_| !slot.placed)
            && self.measure_key_path(project).is_file()
        {
            shown.read(&self.measure_key_path(project));
        }
        // The program is the one at the path the daemon was started from,
        // and never what the system says of it now: installed again since,
        // it says a name that is not there (`hosting::program`). What is
        // there is a whole program, the new one, put in by a rename; a turn
        // walled before that goes on with the one it was shown.
        shown.read(&config.bin);
        if let Some(program) = &config.program {
            shown.read(program);
        }

        // Where it works.
        let reading = slot.permission_mode == "read";
        let work = |shown: &mut Shown, folder: &Path| match reading {
            true => shown.read(folder),
            false => shown.change(folder),
        };
        let project = slot.project.as_ref().and_then(|project| self.inner.studio.projects.dir_of(project));
        let project = project.map(|project| kernel::whole::whole(&project).unwrap_or(project));
        // What it may do with the repository: as its slot says, and
        // nothing where the repository holds what is kept from it.
        let mut git = Git::of(&slot.git, slot.permission_mode == "read", holds);
        // What it is only shown to read against that, and why.
        let mut unheld = None;
        match project.clone() {
            Some(project) => {
                let folder = shown.work().to_path_buf();
                let own_folder = folder != project;
                if own_folder {
                    // A folder of its own within the project: a card's worktree.
                    shown.read(&project);
                    work(&mut shown, &folder);
                    unheld = repository::behind_a_link(&project, &folder).filter(|_| !reading);
                    if unheld.is_some() {
                        shown.read(&folder);
                    }
                } else if !reading && !repository::has_none(&project) {
                    // The folders other cards are worked in are theirs,
                    // and so are those that what is built is checked out in.
                    unheld = repository::show_whole(&mut shown, &project);
                } else {
                    work(&mut shown, &project);
                    repository::show_apart(&mut shown, &project);
                }
                if unheld.is_some() {
                    git = git.min(Git::Read);
                }
                // What another piece of work on the same item is done
                // in, where several are done at once: not its to read.
                for folder in hidden {
                    shown.hide(&project.join(folder));
                }
                let repository = project.join(".git");
                match repository.symlink_metadata().is_ok() {
                    true => {
                        let lane = own_folder.then_some(&*folder);
                        let of_it = repository::show(&mut shown, git, &project, lane).filter(|_| !reading);
                        if let Some(of_it) = of_it {
                            git = git.min(Git::Read);
                            unheld = unheld.or(Some(of_it));
                        }
                    }
                    // And none can be made where there is none: a
                    // repository of an agent's own design would be one
                    // the daemon then asks git about.
                    false if !reading && !own_folder && unheld.is_none() => shown.hide(&repository),
                    false => {}
                }
            }
            None => {
                let folder = shown.work().to_path_buf();
                work(&mut shown, &folder);
                // It works in the folder that is its own, and what it
                // kept of each kept channel is in there: not for a turn
                // of anything else. Hidden whether or not it has kept
                // anything yet: it could make the folder itself, and leave
                // something in it for the turns of a channel to come. The
                // folder is made right before the start (`crate::laid`).
                if kept.is_none() {
                    shown.hide_within(&config.home.join(&slot.name), Path::new(crate::kept::PLACES));
                }
            }
        }

        // What a table of its project keeps private from it is not there,
        // wherever there is a copy of it: in the project and in each
        // card's worktree. (And in the repository, where its history has
        // any of it: that is why it may then do nothing with git, above.)
        if let (Some(id), Some(project)) = (&slot.project, &project) {
            let kept = self.inner.studio.projects.kept_from(id, &self.principal_of(slot));
            let lanes = std::fs::read_dir(project.join(".lanes")).into_iter().flatten().flatten();
            let places: Vec<PathBuf> =
                std::iter::once(project.clone()).chain(lanes.map(|lane| lane.path())).collect();
            for folder in &kept {
                for hidden in places.iter().map(|place| place.join(folder)).filter(|hidden| hidden.exists()) {
                    shown.hide(&hidden);
                }
            }
        }

        // What it signs in with.
        let package = self.extension(&slot.adapter);
        let needs = package.as_ref().map(|package| package.wall.clone()).unwrap_or_default();
        let theirs = package.as_deref().and_then(crate::kept::theirs).filter(|_| handed.is_none());
        // Whether the home it is shown is its own, whatever its program
        // keeps of the conversations it is asked is kept there: not where
        // its package leaves its sign-in untold from the rest.
        let own_home = theirs.is_none() || needs.folder().is_some() || kept.is_some();
        let mut inherits = Vec::new();
        // Whether a folder its program is pointed at is one of its own, and each that is.
        let mut in_place = false;
        let mut pointed: Vec<PathBuf> = Vec::new();
        match handed {
            Some(handed) => {
                for folder in &handed.folders {
                    // One that is not its own is every such agent's.
                    match *folder == own {
                        true => shown.change(folder),
                        false => {
                            if pointed_at(&mut shown, &needs, &own, folder) {
                                in_place = true;
                                pointed.push(folder.clone());
                            }
                        }
                    }
                }
            }
            None => {
                // In its home of its own, of what it keeps only its
                // sign-in, which its package says: the rest is that
                // home's own, the ordinary one's or a kept channel's, and
                // what it is asked in one is found in no other. One
                // whose sign-in cannot be told from the rest is shown it
                // whole, as one place (`crate::kept::Theirs`), and is in
                // no kept channel.
                let shared = if own_home { &needs.signin } else { &needs.keeps };
                for kept in shared {
                    if let Some(home) = &home {
                        shown.share_in(home, Path::new(kept));
                    }
                }
                // Its settings are only read, either way: the person's own
                // starts of the program go by them with no wall.
                for read in &needs.reads {
                    if let Some(home) = &home {
                        shown.share_in_to_read(home, Path::new(read));
                    }
                }
                // And what whoever runs the daemon told its program by.
                inherits = package
                    .iter()
                    .flat_map(|package| package.signin.iter())
                    .flat_map(|by| by.variables())
                    .collect();
                // A folder they named for it is where it keeps
                // everything, and is no kept channel's turn's to be shown.
                let named = inherits.iter().filter_map(std::env::var_os).filter(|_| kept.is_none());
                for folder in named {
                    let folder = PathBuf::from(folder);
                    if folder.is_absolute()
                        && folder.is_dir()
                        && pointed_at(&mut shown, &needs, &own, &folder)
                    {
                        in_place = true;
                        pointed.push(folder);
                    }
                }
            }
        }

        // What its slot adds; and of that, nothing that is a credential
        // by what it is called, unless it was itself named.
        let added = |written: &Vec<String>| -> Vec<PathBuf> {
            written
                .iter()
                .filter_map(|written| kernel::whole::whole(&place(written, home.as_deref())?).ok())
                .collect()
        };
        let (reads, changes) = (added(&slot.reads), added(&slot.changes));

        // One held to its commands goes by nothing it wrote itself: what is only
        // read is held there whether or not there is any, in its own home too.
        // Not in a folder of the person's that it is shown to change: an empty
        // one laid there would be left in theirs.
        if crate::goesby::is_held(slot) {
            let whole = needs.keeps.iter().filter(|_| handed.is_none() && !own_home);
            let whole = whole.filter_map(|kept| kernel::whole::whole(&home.as_ref()?.join(kept)).ok());
            let theirs: Vec<PathBuf> = whole.chain(changes.iter().cloned()).collect();
            let at = (home.as_deref(), own.as_path());
            let laid = self.lays_empties(&mut shown, &needs, at, handed, (&pointed, &theirs));
            cannot = cannot.or(laid.err());
        }

        // The file it reads as its standing instructions, where that is
        // its home's own for this turn and nothing of anybody else's is
        // shown over it: never in what is shown from the home of whoever
        // runs the daemon, which is theirs, nor where its program is told
        // a folder to read in place of its home. Nor one whose program is
        // started to read no file of its home's: that is told its brief whole.
        let reads_it = home.is_some() && self.held_package(slot).is_none();
        let instructions = needs.instructions.as_ref().filter(|_| reads_it).and_then(|file| {
            let file = Path::new(file);
            let from_theirs = match handed {
                Some(handed) => handed.moves_its_folder(),
                None => {
                    let shared = if own_home { &needs.signin } else { &needs.keeps };
                    let named = inherits.iter().any(|variable| std::env::var_os(variable).is_some());
                    named
                        || shared
                            .iter()
                            .any(|shown| file.starts_with(shown) || Path::new(shown).starts_with(file))
                }
            };
            let at = home.as_ref().map(|home| home.join(file))?;
            let added_over =
                reads.iter().chain(&changes).any(|shown| at.starts_with(shown) || shown.starts_with(&at));
            (!from_theirs && !added_over).then(|| own.join(file))
        });
        reads.iter().for_each(|path| shown.read(path));
        changes.iter().for_each(|path| shown.change(path));
        reads.iter().chain(&changes).for_each(|path| shown.without_credentials(path));

        // Who its commits are by, where it may make any: itself, at an
        // address that is nobody's, as what is committed for it says.
        let by = format!("{}@agents.invalid", slot.name);
        let sets = match git >= Git::Commit {
            true => ["GIT_AUTHOR_NAME", "GIT_COMMITTER_NAME"]
                .map(|name| (name.to_string(), slot.name.clone()))
                .into_iter()
                .chain(["GIT_AUTHOR_EMAIL", "GIT_COMMITTER_EMAIL"].map(|name| (name.to_string(), by.clone())))
                .collect(),
            false => Vec::new(),
        };
        // What a program from before kept under a sign-in that is a folder is
        // in that folder, and says the agent's own home: told apart from what
        // is kept here.
        let held_in = match (own_home, handed.is_some() && in_place) {
            (_, true) => Home::InPlace,
            (true, false) => Home::Own,
            (false, false) => Home::Theirs,
        };
        Some(Behind {
            walls,
            reads,
            changes,
            shown,
            beside: needs.beside,
            inherits,
            home,
            git,
            unheld,
            sets,
            instructions,
            held_in,
            in_place,
            cannot,
            // Said where its program is told another `PATH` than this one (`Agents::turn_client`).
            finds: None,
            // Said once who is about to be at work there is (`Agents::enters`).
            readies: None,
        })
    }
}

/// Shows `folder`, which its program is told to keep its things in, as its
/// home is shown: a folder of the agent's own at that path, the one its
/// program uses in its home `own`, and from the real one only its sign-in, to
/// change, and what it only reads. The person's own program goes by what else
/// is in the real one with no wall, or every agent that draws it does. Whole,
/// where its package does not tell its sign-in from the rest. Says whether it
/// is the agent's own.
///
/// What is in the agent's home is the agent's to change, and a link it made
/// there leads, on this device, wherever it says: shown, that would be shown
/// to it. So nothing is looked up there now, and the folder is made right
/// before the start, in the place of a link on the way to it (`crate::laid`).
fn pointed_at(shown: &mut Shown, needs: &Needs, own: &Path, folder: &Path) -> bool {
    let within = needs.folder();
    match within {
        Some(within) => {
            let own = kernel::whole::whole(own).unwrap_or_else(|_| own.to_path_buf());
            shown.put_in_place_of(&own.join(within), folder);
        }
        None => shown.change(folder),
    }
    needs.signin_within().for_each(|signin| shown.share_in(folder, signin));
    needs.reads_within().for_each(|read| shown.share_in_to_read(folder, read));
    within.is_some()
}
