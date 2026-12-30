//! Every place the program starts another program, read from the source,
//! and what each is held to (card 1182): one started for a project (a
//! step's command, a service, its health check, a page's block of code, a
//! package's program for its actions, card 1188) starts from a clean
//! environment or a wall's, never the daemon's own; an agent's program
//! keeps the agents' rule; and the rest are the factory's own, or the
//! person's at their terminal, each said why.
//!
//! A place not listed here fails, as does a listed file that starts more
//! or fewer than it says: something new that starts a program for a
//! project goes through `proc::Launch` (or calls `proc::clean`, or a
//! wall's `dress`), and is added here with how.

use std::path::{Path, PathBuf};

/// Whom what a place starts is for, and so what its environment is.
enum For {
    /// A project: started from a clean environment or a wall's, each of
    /// what is written being in the file.
    Project(&'static [&'static str]),
    /// An agent's program: the agents' rule (`docs/working/agents.md`),
    /// what a wall inherits and what its environment marks for agents.
    Agent,
    /// Nobody's but whoever calls it, who says its environment.
    Caller,
    /// The factory itself, a program of its own with nothing of a project's.
    Factory,
    /// The person, at their own terminal or window: theirs as they are.
    Person,
}

/// Each file that starts a program, how many places in it do, and for whom.
const STARTED: &[(&str, usize, For, &str)] = &[
    (
        "crates/hosting/src/proc.rs",
        1,
        For::Project(&["None => clean(&mut command)", "Some(walled) => walled.dress(&mut command)"]),
        "every step's command (`shell`: a pipeline's, a fleet's, a deploy's build, a builder's, std/run's, a \
         hub's step on this device) and every service, as `Launch::start`",
    ),
    (
        "crates/hosting/src/fenced.rs",
        1,
        For::Project(&["crate::proc::clean(&mut command)", "walled.dress(&mut command)"]),
        "a service's health check written for a shell",
    ),
    (
        "crates/hosting/src/terminal/unix.rs",
        2,
        For::Project(&["proc::clean(&mut command)", "held.dress(&mut command)"]),
        "the terminal wrapper starts with a clean environment for the owner or a wall for anyone else, and the login shell inherits it",
    ),
    (
        "crates/extensions/src/performed.rs",
        1,
        For::Project(&["hosting::clean_keeping(&mut command, &extension.variables)"]),
        "a package's own program for its declared actions (card 1188): from a clean environment, with only \
         the variables its manifest declares beside what the application and its step hand it",
    ),
    (
        "crates/ran/src/limited.rs",
        1,
        For::Project(&[".env_clear()"]),
        "a page's block of code, behind the wall and offline, told only what `running` hands it",
    ),
    (
        "crates/hosting/src/script.rs",
        2,
        For::Caller,
        "the system's shell for a user's own script: its environment is whoever starts it to say",
    ),
    (
        "crates/hosting/src/wrapped.rs",
        2,
        For::Caller,
        "the wrapper, given the environment of what it wraps by whoever starts it, and what the wrapper \
         starts, which inherits the wrapper's",
    ),
    ("crates/hosting/src/kept.rs", 1, For::Agent, "an agent's turn's program, without its wrapper"),
    (
        "crates/extensions/src/adapter.rs",
        2,
        For::Agent,
        "an agent's turn's program, and asking it its models",
    ),
    ("crates/hosting/src/wall/tried.rs", 1, For::Factory, "tries whether a wall can be held"),
    (
        "crates/hosting/src/wall/opens.rs",
        1,
        For::Caller,
        "what holds a wall, which this program becomes once it has opened what is to be shown: with the \
         environment it was itself started with, by whoever starts a program behind that wall",
    ),
    (
        "crates/hosting/src/written.rs",
        1,
        For::Factory,
        "the wall the daemon's git writes behind: started with the git `kernel::git` made and what that was \
         told, and tried once with the version asked of git",
    ),
    (
        "crates/hosting/src/memory.rs",
        2,
        For::Factory,
        "the service manager's programs, which hold what is started to a limit on memory, and the factory's own \
         process that keeps its unit there: each from an empty environment",
    ),
    ("crates/ran/src/running.rs", 1, For::Factory, "asks the system the name of its GPU"),
    (
        "crates/kernel/src/git.rs",
        2,
        For::Factory,
        "the daemon's git: no hook, no program of the repository's, the author's variables removed; and git asked \
         which version it is, of no repository",
    ),
    (
        "crates/places/src/asking.rs",
        1,
        For::Factory,
        "what a test has asked in git's place for its version, which nothing outside a test sets",
    ),
    (
        "crates/cli/src/serve.rs",
        2,
        For::Person,
        "`up` keeping the daemon, started as the person started `up`; and their browser",
    ),
    (
        "crates/hosting/src/measured.rs",
        1,
        For::Person,
        "`measure`: the person's own command, at their terminal, by the command line",
    ),
    (
        "crates/cli/src/launched.rs",
        1,
        For::Person,
        "`desktop`: the window, started on its own for the person who typed it, as they would start it",
    ),
    (
        "crates/cli/src/installed.rs",
        4,
        For::Person,
        "`install` starts the checked program to install itself for the person at the terminal. On Windows, \
         `reg.exe` reads and writes their own `Path` and PowerShell tells open programs that it changed",
    ),
    ("crates/commanded/src/shown.rs", 2, For::Person, "the terminal's echo, off and on again"),
    ("crates/commanded/src/signins.rs", 1, For::Person, "the terminal, as a sign-in is pasted"),
    ("crates/mcp/src/lib.rs", 1, For::Person, "this program's command line, for an app with no terminal"),
];

/// What starting a program is written as.
const STARTS: &str = "Command::new(";

fn top() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every file of Rust under `folder`.
fn rust(folder: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
}

/// How many places in `text` start a program, in code and not in a comment.
fn starts(text: &str) -> usize {
    text.lines().map(|line| line.split("//").next().unwrap_or_default().matches(STARTS).count()).sum()
}

#[test]
fn every_place_that_starts_a_program_is_listed_with_whom_it_is_for() {
    let top = top();
    let mut files = Vec::new();
    // What ships: each crate's own code (the window is the classic
    // client's, decision 0050). A suite's program and the stand-in are
    // no part of it.
    for crate_ in std::fs::read_dir(top.join("crates")).unwrap().flatten() {
        rust(&crate_.path().join("src"), &mut files);
    }
    let mut wrong = Vec::new();
    for file in &files {
        let named = file.strip_prefix(&top).unwrap().to_string_lossy().replace('\\', "/");
        let count = starts(&std::fs::read_to_string(file).unwrap());
        let listed = STARTED.iter().find(|(listed, ..)| *listed == named);
        match listed {
            None if count > 0 => wrong.push(format!(
                "{named} starts a program in {count} place(s) not listed in this test: one started for a project \
                 goes through `hosting`'s `Launch`, which starts it from a clean environment (`clean_env`) or a \
                 wall's, never the daemon's own; list it here with whom it is for"
            )),
            Some((_, listed, ..)) if *listed != count => wrong.push(format!(
                "{named} starts a program in {count} place(s), and this test lists {listed}: say whom the new one \
                 is for"
            )),
            _ => {}
        }
    }
    for (named, _, whom, _) in STARTED {
        assert!(top.join(named).is_file(), "{named} is listed here and is not there: take it out");
        if let For::Project(written) = whom {
            let text = std::fs::read_to_string(top.join(named)).unwrap();
            for said in *written {
                if !text.contains(said) {
                    wrong.push(format!(
                        "{named} starts a program for a project, and no longer says `{said}`: it starts from a clean \
                         environment or a wall's, never the daemon's own"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
