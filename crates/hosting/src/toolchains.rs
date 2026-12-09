//! The toolchains a command behind a wall builds with, as found when the
//! factory starts: what a project's commands are shown to read where its
//! setting says `toolchains` (`kernel::fenced`).
//!
//! A command behind a wall is shown the system and the folders of its path
//! to read, and its path often leads into the home of whoever runs the
//! daemon (`~/.cargo/bin`, a version of node under `~/.nvm`), where what a
//! program there needs beside it is not shown: `cargo` there is rustup's,
//! which reads its toolchains from `~/.rustup`, and `npm` is a link into
//! the folder its node was installed in. Each is found here by the
//! variable that says where it is, else where it is usually put, and only
//! where it is there. Each is shown to read: a build writes its own target
//! in its project and its caches in the home of its own (`~/.npm`,
//! `~/.cache`), never into what the owner's own builds use.

use std::path::{Path, PathBuf};

/// Where each toolchain keeps itself: the variable that says so, and
/// where it is under the home where that is unsaid.
const HOMES: &[(&str, &str)] = &[
    ("RUSTUP_HOME", ".rustup"),
    ("CARGO_HOME", ".cargo"),
    ("NVM_DIR", ".nvm"),
    ("VOLTA_HOME", ".volta"),
    ("BUN_INSTALL", ".bun"),
    ("DENO_INSTALL", ".deno"),
    ("PYENV_ROOT", ".pyenv"),
    ("GOPATH", "go"),
];

/// The variables that say where each toolchain is: told to a program
/// behind a wall where they were said to the daemon, and kept by one
/// started with none ([`crate::proc::clean_env`]).
pub fn variables() -> impl Iterator<Item = &'static str> {
    HOMES.iter().map(|(variable, _)| *variable)
}

/// Programs on the path whose folder is a toolchain's own, installed
/// together (`<prefix>/bin/node` beside `<prefix>/lib`): the folder that
/// holds the folder each is found in.
const INSTALLED: &[&str] = &["node"];

/// What was found: folders to read, and the variables that say where
/// they are, as the daemon was told them, for a command to be told too.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Toolchains {
    pub folders: Vec<PathBuf>,
    pub told: Vec<(String, String)>,
}

/// Finds the toolchains of whoever runs the daemon: in `home`, by what
/// `var` says (the daemon's environment), and along `path`.
pub fn found(home: Option<&Path>, var: impl Fn(&str) -> Option<String>, path: &str) -> Toolchains {
    let mut found = Toolchains::default();
    let mut add = |folder: PathBuf| {
        if folder.is_absolute() && folder.is_dir() && !found.folders.contains(&folder) {
            found.folders.push(folder);
        }
    };
    for (variable, usual) in HOMES {
        match var(variable).filter(|said| !said.trim().is_empty()) {
            Some(said) => {
                add(PathBuf::from(&said));
                found.told.push((variable.to_string(), said));
            }
            None => {
                if let Some(home) = home {
                    add(home.join(usual));
                }
            }
        }
    }
    for program in INSTALLED {
        let file = std::env::split_paths(path).map(|folder| folder.join(program)).find(|file| file.is_file());
        let real = file.and_then(|file| kernel::whole::whole(&file).ok());
        // Only one installed in a home: a system's is shown already.
        let prefix = real.as_deref().and_then(Path::parent).and_then(Path::parent);
        if let (Some(prefix), Some(home)) = (prefix, home)
            && prefix.starts_with(home)
            && prefix != home
        {
            add(prefix.to_path_buf());
        }
    }
    found
}
