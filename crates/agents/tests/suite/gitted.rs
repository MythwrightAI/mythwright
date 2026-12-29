//! Git as this suite starts it, in one place and on every system: the API
//! suite's `walled.rs` holds every suite to one, which is not told who
//! commits by the environment the tests are run from.

use std::path::Path;
use std::process::Output;

/// Runs git in `dir` as the tests do: with no hooks, and as somebody,
/// whoever the environment the suite is run from names (`kernel::git::WHO`).
fn asked(dir: &Path, args: &[&str]) -> Output {
    let mut git = std::process::Command::new("git");
    for name in kernel::git::WHO {
        git.env_remove(name);
    }
    git.current_dir(dir)
        .args([
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "user.name=Ada",
            "-c",
            "user.email=ada@example.invalid",
        ])
        .args(args)
        .output()
        .unwrap()
}

pub(crate) fn git(dir: &Path, args: &[&str]) -> String {
    let ran = asked(dir, args);
    assert!(ran.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&ran.stderr));
    String::from_utf8_lossy(&ran.stdout).trim().to_string()
}

/// The same, of what is to stop before it is done, as a rebase does at what conflicts.
#[cfg(unix)]
pub(crate) fn stops(dir: &Path, args: &[&str]) {
    let ran = asked(dir, args);
    assert!(!ran.status.success(), "git {args:?} did not stop: {}", String::from_utf8_lossy(&ran.stdout));
}
