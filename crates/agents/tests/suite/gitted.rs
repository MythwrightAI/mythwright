//! Git as this suite starts it, in one place and on every system: the API
//! suite's `walled.rs` holds every suite to one, which is not told who
//! commits by the environment the tests are run from.

use std::path::Path;

/// Runs git in `dir` as the tests do: with no hooks, and as somebody,
/// whoever the environment the suite is run from names (`kernel::git::WHO`).
pub(crate) fn git(dir: &Path, args: &[&str]) -> String {
    let mut git = std::process::Command::new("git");
    for name in kernel::git::WHO {
        git.env_remove(name);
    }
    let ran = git
        .current_dir(dir)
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
        .unwrap();
    assert!(ran.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&ran.stderr));
    String::from_utf8_lossy(&ran.stdout).trim().to_string()
}
