//! What the factory writes in the application project committed, where
//! that is a repository with a commit: so that a card's work branched from
//! it begins from what the factory wrote, and is merged back over nothing
//! left uncommitted. It is committed as the project's first commit was
//! (`projects::first`): the factory as author, at an address nobody has,
//! and only as whoever git was told commits there; where git knows nobody,
//! or the folder is no repository, nothing is committed, which is no fault.

use std::path::Path;

/// Commits `paths` of the repository in `dir`, saying `message`; whether it did.
pub(crate) fn commit(dir: &Path, paths: &[String], message: &str) -> bool {
    if paths.is_empty()
        || !kernel::git::is_repository(dir)
        || !ran(dir, &["rev-parse", "--verify", "--quiet", "HEAD"])
    {
        return false;
    }
    let author = format!("--author={} <{}@factory.invalid>", brand::DISPLAY, brand::CLI);
    let mut add = vec!["add", "--"];
    add.extend(paths.iter().map(String::as_str));
    let mut commit = vec![
        "-c",
        "user.useConfigOnly=true",
        "commit",
        "--quiet",
        "--no-verify",
        &author,
        "-m",
        message,
        "--",
    ];
    commit.extend(paths.iter().map(String::as_str));
    // With nothing of them changed, git would show a status of everything, which looks into a repository inside.
    let mut same = vec!["diff", "--ignore-submodules=dirty", "--cached", "--quiet", "HEAD", "--"];
    same.extend(paths.iter().map(String::as_str));
    ran(dir, &add) && !ran(dir, &same) && ran(dir, &commit)
}

fn ran(dir: &Path, args: &[&str]) -> bool {
    kernel::git::git(dir)
        .args(args)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}
