//! Which program each bare name of a slot's commands is, for one turn.
//!
//! A slot names most of its commands with no folder (`rg`, `cargo test`), and a
//! person who does so means a program they have. A name like that is looked for
//! along a `PATH`, and behind a wall the agent may be able to put a program of
//! its own in the way. So it is looked for once, as the turn begins, by the
//! daemon ([`Bare::found`]); behind a wall the file is held where it is
//! (`hosting::wall::asitis`); and `measure` starts that file and no other
//! ([`Bare::starts`]).
//!
//! No turn is stopped by it. A name that is nowhere, or whose program cannot be
//! held, is kept as such, and whoever runs it is told why.
//!
//! What is looked for by a name with a folder in it is where the person said it
//! is, and none of this is asked.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use hosting::named::{along, runs_at, which_file};
use hosting::wall::asitis::NotHeld;
use serde::{Deserialize, Serialize};

/// What the bare names of one turn are.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Bare {
    /// The `PATH` the turn was begun with.
    pub path: String,
    /// The folders that were on it, and that no name is looked for in.
    left_out: Vec<PathBuf>,
    names: BTreeMap<String, Program>,
}

/// What one name was as the turn began.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Program {
    /// The program at `at`, by which it is started: `cargo` may be a link to a
    /// program that goes by the name it is called by. `file` is which file that is.
    At { at: PathBuf, file: (u64, u64) },
    /// There is one, which cannot be held as it is, and why.
    NotHeld { why: String },
    /// It was in no folder.
    Nowhere,
}

/// Why nothing is started for a bare name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// What is at that path is not the file that was there as the turn began.
    Another(PathBuf),
    NotHeld(String),
    /// It is there, in a folder that no name is looked for in.
    InItsOwn(PathBuf),
    Nowhere,
}

/// The name of the program that `command` starts, where it says no folder.
fn bare(command: &str) -> Option<&str> {
    let named = command.split(' ').next().unwrap_or_default();
    (!named.is_empty() && !named.contains(['/', '\\'])).then_some(named)
}

impl Bare {
    /// Looks for what each of `commands` starts along `path`, of which `left_out`
    /// has been taken. `holds` sees to it that a file stays the one it is, and
    /// says why not: one that nothing can be run by then is passed over, as a
    /// shell does.
    pub fn found(
        commands: &[String],
        path: String,
        left_out: Vec<PathBuf>,
        holds: &mut dyn FnMut(&Path) -> Result<(), NotHeld>,
    ) -> Bare {
        let folders: Vec<PathBuf> = std::env::split_paths(&path).collect();
        let mut names = BTreeMap::new();
        for name in commands.iter().filter_map(|command| bare(command)) {
            if !names.contains_key(name) {
                names.insert(name.to_string(), Program::found(&along(name, &folders, &runs_at), holds));
            }
        }
        Bare { path, left_out, names }
    }

    /// Whether a program can be started for `command` by the name it says: not
    /// for one whose program could not be held.
    pub fn can_run(&self, command: &str) -> bool {
        !bare(command).is_some_and(|name| matches!(self.names.get(name), Some(Program::NotHeld { .. })))
    }

    /// The program to start for `command`, its first word: nothing where that
    /// says a folder, and is started as it is written. `file` says which file is
    /// at a path now, and `runs` whether a program is there.
    pub fn starts(
        &self,
        command: &str,
        file: &dyn Fn(&Path) -> Option<(u64, u64)>,
        runs: &dyn Fn(&Path) -> bool,
    ) -> Result<Option<PathBuf>, Refused> {
        let Some(name) = bare(command) else { return Ok(None) };
        match self.names.get(name) {
            Some(Program::At { at, file: was }) if file(at) == Some(*was) => Ok(Some(at.clone())),
            Some(Program::At { at, .. }) => Err(Refused::Another(at.clone())),
            Some(Program::NotHeld { why }) => Err(Refused::NotHeld(why.clone())),
            Some(Program::Nowhere) | None => {
                let there = self.left_out.iter().map(|folder| folder.join(name)).find(|at| runs(at));
                Err(there.map_or(Refused::Nowhere, Refused::InItsOwn))
            }
        }
    }

    /// The same, as things stand where this is asked.
    pub fn starts_now(&self, command: &str) -> Result<Option<PathBuf>, Refused> {
        self.starts(command, &which_file, &|at| runs_at(at).is_some())
    }
}

impl Program {
    /// The first of `files` that is held.
    fn found(files: &[PathBuf], holds: &mut dyn FnMut(&Path) -> Result<(), NotHeld>) -> Program {
        let mut first = None;
        for at in files {
            match holds(at) {
                // One that went that moment is not there.
                Ok(()) => match which_file(at) {
                    Some(file) => return Program::At { at: at.clone(), file },
                    None => continue,
                },
                Err(not) => {
                    first.get_or_insert(not.why);
                    if !not.shut {
                        break;
                    }
                }
            }
        }
        first.map_or(Program::Nowhere, |why| Program::NotHeld { why })
    }
}
