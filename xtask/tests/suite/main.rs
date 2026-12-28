//! One test binary for the crate; add modules here.
//!
//! These run the real tooling, as `cargo xtask` does, in a tree made for
//! the test: nothing is built and nothing outside the tree is touched.
//! What a part of it works out from what it is given is asked of that
//! part directly (`xtask/src/lib.rs`).

mod again;
mod changes;
mod clock;
mod costs;
// Unix's: what stands in for a test program here is a file of its shell
// made a program by its mode.
#[cfg(unix)]
mod crowd;
mod decisions;
mod general;
mod generations;
mod glossary;
mod headless;
mod homes;
// Unix's: what stands in for a build here is that system's (programs
// called with no ending), and the commands an install puts on a path
// are held to as links, which Windows does not give out freely.
#[cfg(unix)]
mod install;
mod left;
// Unix's: what stands in for the tool and the client's build here is a
// file of that system's shell.
#[cfg(unix)]
mod noticed;
mod notices;
// Unix's: a package's programs are told from its other files by their
// mode, and what stands in for cargo is a file of that system's shell.
#[cfg(unix)]
mod package;
mod played;
mod prose;
mod rate;
mod reached;
mod readme;
mod scope;
mod searched;
mod sha256;
mod sharing;
mod systems;
mod tools;
mod unsafety;
mod warmth;
mod ways;
mod written;
mod zip;

/// Makes `path` a program of the shell that does `text`, written by a shell
/// of its own and never by this process. These tests share a process with
/// others that start programs, and a program being started holds a copy of
/// every file its parent has open until it is under way: one started in the
/// instant this process had the file open to write keeps it so, and the
/// system then refuses to run it ("Text file busy"). That failed the gate
/// once in some dozens for `crowd.rs`, and again for `noticed.rs`, whose
/// stand-in cargo could not be run and was taken for no tool at all.
#[cfg(unix)]
pub fn program(path: &std::path::Path, text: &str) {
    std::fs::create_dir_all(path.parent().expect("a program is in a folder")).unwrap();
    let made = std::process::Command::new("sh")
        .args(["-c", "printf '%s' \"$1\" > \"$2\" && chmod 755 \"$2\"", "sh", text])
        .arg(path)
        .status()
        .unwrap();
    assert!(made.success(), "{} could not be written", path.display());
}
