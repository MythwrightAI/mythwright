//! What git is answered when it asks who a remote is reached as.
//!
//! A branch can be sent to a remote as a key the factory keeps, a bot's,
//! in place of whoever runs the daemon (`key` of `std/fleet`). The step
//! that runs git is handed the key in a variable of its environment, tells
//! git that the helper it asks for a credential is this program, and says
//! which remote the key is for. Git asks; this answers with the key, when
//! what git is about to speak to is that remote and nothing else.
//!
//! So the key is in the environment of git and of this program for as long
//! as the step runs, and goes from here to git down a pipe. It is in no
//! argument, no file and no line either of them prints. A remote that
//! sends git on to somewhere else is not given it: the address a key is
//! for is the one the repository itself has for the remote.
//!
//! Nothing is kept or forgotten here: `store` and `erase`, which git says
//! after it has used a credential, do nothing.

use std::io::Read;
use std::process::ExitCode;

// The variable the key is handed in, and the one that says which remote it
// is for: said where git is asked, so that both ends go by the same.
use kernel::git::{KEY, REMOTE, answer};

use crate::args::Args;

pub fn credential(args: &Args) -> ExitCode {
    if args.word(1) != Some("get") {
        return ExitCode::SUCCESS;
    }
    // A flag nobody reads is refused before anything is done (`main` says it).
    if args.heed().check().is_err() {
        return ExitCode::from(2);
    }
    let mut asked = String::new();
    if std::io::stdin().read_to_string(&mut asked).is_err() {
        return ExitCode::SUCCESS;
    }
    let said = |name: &str| std::env::var(name).ok().filter(|value| !value.trim().is_empty());
    match answer(&asked, said(KEY).as_deref(), said(REMOTE).as_deref()) {
        Ok(answer) => print!("{answer}"),
        Err(why) => {
            eprintln!("{why}");
            // Nobody else is asked, and nobody is prompted.
            println!("quit=true");
        }
    }
    ExitCode::SUCCESS
}
