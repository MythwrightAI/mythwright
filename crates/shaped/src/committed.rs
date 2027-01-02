//! What the factory writes in the application project committed, where
//! that is a repository with a commit: so that a card's work branched from
//! it begins from what the factory wrote, and is merged back over nothing
//! left uncommitted. It is committed as the project's first commit was
//! (`projects::first`): the factory as author, at an address nobody has,
//! and only as whoever git was told commits there; where git knows nobody,
//! or the folder is no repository, nothing is committed, which is no fault.

use std::path::Path;

use hosting::Walls;
use kernel::git::filtered;

/// Commits `paths` of the repository in `dir`, saying `message`; whether it did.
pub(crate) fn commit(walls: &Walls, dir: &Path, paths: &[String], message: &str) -> bool {
    if paths.is_empty()
        || !kernel::git::is_repository(dir)
        || !ran(walls, dir, &["rev-parse", "--verify", "--quiet", "HEAD"])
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
    ran(walls, dir, &add) && !ran(walls, dir, &same) && ran(walls, dir, &commit)
}

/// Whether git did what `args` ask, held to the repository where that writes
/// (`hosting::written`): whoever works in that project may have left a link
/// there. Where one is in the way nothing is committed, and neither is a file
/// that a filter of the person's was to change and could not
/// (`kernel::git::filtered`).
fn ran(walls: &Walls, dir: &Path, args: &[&str]) -> bool {
    let mut git = kernel::git::git(dir);
    if filtered::takes_in(args) {
        let Some(filters) = to_require(dir) else { return false };
        filtered::require(&mut git, &filters);
    }
    git.args(args);
    let signs = kernel::git::makes_commits(args) && signs(dir);
    let Ok(mut ready) = hosting::written::ready(walls, dir, dir, git, args, signs) else { return false };
    let Ok(said) = ready.git.output() else { return false };
    if ready.held {
        // Where the system holds no such wall any more that is found out here too, and the next is asked without.
        let _ = hosting::written::never_asked(walls, dir, &said);
    }
    said.status.success()
}

/// The filters git is to be told have to do their work; nothing where that cannot be told.
fn to_require(dir: &Path) -> Option<Vec<String>> {
    let said = kernel::git::git(dir).args(filtered::FILTERS).output().ok()?;
    let words = |said: &[u8]| String::from_utf8_lossy(said).into_owned();
    filtered::to_require(said.status.code(), &words(&said.stdout), &words(&said.stderr)).ok()
}

/// Whether whoever runs the daemon has their commits signed.
fn signs(dir: &Path) -> bool {
    let asked = kernel::git::git(dir).args(["config", "--type=bool", "--get", "commit.gpgSign"]).output();
    asked.is_ok_and(|said| said.stdout.starts_with(b"true"))
}
