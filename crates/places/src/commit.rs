//! One commit of a project's repository, for whoever reads the project:
//! which of the words somebody wrote are commits there, and a commit as
//! its view shows it (its message, who wrote and committed it and when,
//! its parents, the branches that hold it, where a remote shows it, and
//! the files it changed with what it changed of each).
//!
//! It only reads, the one way git is asked (`kernel::git::git`), as the
//! Git page does ([`crate::seen`]). Nothing handed in reaches git but a
//! word of hex ([`is_id`]); a word is a commit only where git says the
//! object it names is one, whole and beginning with that word, so that a
//! branch called by hex is never taken for a commit and nothing is
//! guessed. What git answered is read by functions of plain values, held
//! to their cases without a repository (the agents' suite, `commits.rs`).

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use kernel::Error;
use kernel::git;
use serde::Serialize;
use tokio::io::AsyncWriteExt;

use crate::{PATCH, bounded, seen};

/// How many words are asked of git at once; what is asked beyond is said to be no commit.
pub const MOST_KNOWN: usize = 100;

/// How many files of a commit are listed; one that changes more says how many more.
pub const MOST_FILES: usize = 300;

/// How long git is given to say which words are commits.
const ASKING: Duration = Duration::from_secs(20);

/// Whether a word may be a commit's id as people write one: seven to
/// forty hex letters, written small, as git writes them.
pub fn is_id(word: &str) -> bool {
    (7..=40).contains(&word.len()) && word.bytes().all(|letter| matches!(letter, b'0'..=b'9' | b'a'..=b'f'))
}

/// What git is asked for what each word names: the object and its kind,
/// a line each, for the words given a line each. Read by [`known_in`].
pub const KNOWN: &[&str] = &["cat-file", "--batch-check=%(objectname) %(objecttype)"];

/// The words of `asked` that are commits, each with the commit whole, in
/// what git answered [`KNOWN`] with: a line for each word, in order.
/// One that names nothing, more than one thing (`ambiguous`), something
/// that is no commit, or a commit that does not begin with the word (what
/// a branch of that name is at) is left out.
pub fn known_in(asked: &[String], said: &str) -> BTreeMap<String, String> {
    asked
        .iter()
        .zip(said.lines())
        .filter_map(|(word, line)| {
            let (whole, kind) = line.split_once(' ')?;
            (kind.trim() == "commit" && is_id(whole) && whole.starts_with(word.as_str()))
                .then(|| (word.clone(), whole.to_string()))
        })
        .collect()
}

/// What git is asked for one commit: its fields apart by a nul, the
/// message whole and last. The commit is put after it. Read by [`one`].
pub const ONE: &[&str] = &[
    "log",
    "--max-count=1",
    "--format=%H%x00%an%x00%ae%x00%at%x00%cn%x00%ce%x00%ct%x00%P%x00%B",
    "--end-of-options",
];

/// What git is asked for the branches that hold a commit: put after it,
/// `--contains=<commit>`, then `refs/heads` and `refs/remotes`. Read by [`holding`].
pub const CONTAINING: &[&str] = &["for-each-ref", "--format=%(refname)"];

/// What git is asked for the paths a commit changed, against its first
/// parent (or nothing, for a first commit), each field ended by a nul.
/// The parent and the commit are put after it. Read by [`paths`].
pub const PATHS: &[&str] =
    &["diff-tree", "-r", "-M", "-z", "--no-commit-id", "--name-status", "--root", "--end-of-options"];

/// What git is asked for what a commit changed, as a patch, against the
/// same: never through a program the repository names to draw a change
/// (`diff.external`, a `textconv`). Read by [`pieces`].
pub const CHANGED: &[&str] = &[
    "diff-tree",
    "-r",
    "-M",
    "-p",
    "--no-color",
    "--no-ext-diff",
    "--no-textconv",
    "--no-commit-id",
    "--root",
    "--end-of-options",
];

/// Who wrote or committed it, and when, in milliseconds.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Who {
    pub name: String,
    pub email: String,
    pub at: i64,
}

/// A commit as [`ONE`] says it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct One {
    /// Whole.
    pub commit: String,
    pub author: Who,
    pub committer: Who,
    /// The commits it was made on, whole: none for a first one, two or more for a merge.
    pub parents: Vec<String>,
    /// Its message whole, as it was written, without the line ends after it.
    pub message: String,
}

/// The commit in what git answered [`ONE`] with; nothing where it did not read as one.
pub fn one(said: &str) -> Option<One> {
    let mut fields = said.splitn(9, '\0');
    let commit = fields.next()?.trim().to_string();
    let who = |fields: &mut std::str::SplitN<'_, char>| -> Option<Who> {
        let name = fields.next()?.to_string();
        let email = fields.next()?.to_string();
        let at = fields.next()?.trim().parse::<i64>().ok()? * 1000;
        Some(Who { name, email, at })
    };
    let author = who(&mut fields)?;
    let committer = who(&mut fields)?;
    let parents = fields.next()?.split_whitespace().map(str::to_string).collect();
    let message = fields.next().unwrap_or_default().trim_end().to_string();
    is_id(&commit).then_some(One { commit, author, committer, parents, message })
}

/// A branch that holds a commit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Holder {
    /// As it is chosen: `main`, or as a remote holds it, `origin/main`.
    pub name: String,
    /// The remote that holds it, where it is a remote's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote: Option<String>,
}

/// The branches in what git answered [`CONTAINING`] with: local ones
/// first, then each remote's, in git's order. What a remote calls the
/// branch it points at (`origin/HEAD`) is no branch of its own.
pub fn holding(said: &str) -> Vec<Holder> {
    let mut found: Vec<Holder> = said
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if let Some(local) = line.strip_prefix("refs/heads/") {
                return (!local.is_empty()).then(|| Holder { name: local.to_string(), remote: None });
            }
            let theirs = line.strip_prefix("refs/remotes/")?;
            let (remote, branch) = theirs.split_once('/')?;
            (branch != "HEAD" && !branch.is_empty() && !remote.is_empty())
                .then(|| Holder { name: theirs.to_string(), remote: Some(remote.to_string()) })
        })
        .collect();
    found.sort_by_key(|holder| holder.remote.is_some());
    found
}

/// A path a commit changed, as [`PATHS`] says it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Touched {
    pub path: String,
    /// Where it was, for one moved or copied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub was: Option<String>,
    /// What became of it, in a word: `added`, `modified`, `deleted`, `renamed`, `copied`, `type changed`.
    pub how: &'static str,
}

fn how(letter: u8) -> &'static str {
    match letter {
        b'A' => "added",
        b'D' => "deleted",
        b'R' => "renamed",
        b'C' => "copied",
        b'T' => "type changed",
        _ => "modified",
    }
}

/// The paths in what git answered [`PATHS`] with, in its order: a
/// letter (with how alike, for a move: `R100`), then the path, or where
/// it was and where it is.
pub fn paths(said: &str) -> Vec<Touched> {
    let mut found = Vec::new();
    let mut fields = said.split('\0').filter(|field| !field.is_empty());
    while let Some(status) = fields.next() {
        let Some(&letter) = status.as_bytes().first() else { continue };
        let moved = matches!(letter, b'R' | b'C');
        let Some(first) = fields.next() else { break };
        let (path, was) = match moved {
            true => match fields.next() {
                Some(now) => (now.to_string(), Some(first.to_string())),
                None => break,
            },
            false => (first.to_string(), None),
        };
        found.push(Touched { path, was, how: how(letter) });
    }
    found
}

/// A patch in its pieces, one for each file in the order git wrote them:
/// each from its `diff --git` line to the next. Nothing before the first.
pub fn pieces(patch: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for line in patch.split_inclusive('\n') {
        if line.starts_with("diff --git ") {
            found.push(String::new());
        }
        if let Some(piece) = found.last_mut() {
            piece.push_str(line);
        }
    }
    found
}

/// How many lines a piece of a patch adds and takes away: those after its
/// first `@@`, by their first letter.
pub fn counted(piece: &str) -> (usize, usize) {
    let (mut added, mut removed) = (0, 0);
    for line in piece.lines().skip_while(|line| !line.starts_with("@@")) {
        match line.as_bytes().first() {
            Some(b'+') => added += 1,
            Some(b'-') => removed += 1,
            _ => {}
        }
    }
    (added, removed)
}

/// A file a commit changed, with what it changed of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Filed {
    #[serde(flatten)]
    pub path: Touched,
    pub added: usize,
    pub removed: usize,
    /// Its piece of the patch; empty where the patch was cut before it.
    pub patch: String,
}

/// The paths and the pieces of the patch together, a piece to each path
/// in order, as many as [`MOST_FILES`]; and how many more there were.
pub fn filed(paths: Vec<Touched>, pieces: Vec<String>) -> (Vec<Filed>, usize) {
    let more = paths.len().saturating_sub(MOST_FILES);
    let mut pieces = pieces.into_iter();
    let files = paths
        .into_iter()
        .take(MOST_FILES)
        .map(|path| {
            let patch = pieces.next().unwrap_or_default();
            let (added, removed) = counted(&patch);
            Filed { path, added, removed, patch }
        })
        .collect();
    (files, more)
}

/// Where a remote shows a commit, for a person to open.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Hosted {
    /// The remote, by name.
    pub remote: String,
    /// The host its address names, as a person reads it: `example.org`.
    pub host: String,
    /// The page of the commit there.
    pub link: String,
}

/// The page a host shows a commit of the repository at `address` on, as
/// hosts that show a repository at the same path as its address show a
/// commit (`<repository>/commit/<id>`): from an address over `https` or
/// `http`, or one over SSH written `user@host:path` or `ssh://user@host/path`,
/// whose page is taken to be at the same host over `https`. Nothing for
/// any other (a folder, a `file://` address, a port of SSH's own), and
/// nothing is asked of the host: whether it shows one is the host's.
pub fn page_of(address: &str, commit: &str) -> Option<(String, String)> {
    let address = git::shown(address.trim());
    let (scheme, host, path) = if let Some((scheme, rest)) = address.split_once("://") {
        let (host, path) = rest.split_once('/')?;
        match scheme {
            "https" | "http" => (scheme, host.to_string(), path),
            "ssh" if !host.contains(':') => ("https", host.rsplit('@').next()?.to_string(), path),
            _ => return None,
        }
    } else {
        let (who, rest) = address.split_once('@')?;
        let (host, path) = rest.split_once(':')?;
        if who.is_empty() || who.contains('/') || host.contains('/') {
            return None;
        }
        ("https", host.to_string(), path)
    };
    let path = path.trim_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    let fits = |text: &str| {
        !text.is_empty()
            && text.chars().all(|letter| letter.is_ascii_alphanumeric() || "-._~/:".contains(letter))
            && !text.split('/').any(|part| part.is_empty() || part == "." || part == "..")
    };
    if !fits(&host) || host.contains("..") || !fits(path) || !is_id(commit) {
        return None;
    }
    let shown = host.split(':').next().unwrap_or(&host).to_string();
    Some((shown, format!("{scheme}://{host}/{path}/commit/{commit}")))
}

/// A commit as its view shows it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Shown {
    #[serde(flatten)]
    pub one: One,
    /// The branches that hold it, its own first.
    pub branches: Vec<Holder>,
    /// Where a remote whose branches hold it shows it, a page each.
    pub hosted: Vec<Hosted>,
    /// The files it changed against its first parent, with what it changed of each.
    pub files: Vec<Filed>,
    /// How many more files it changed than are listed.
    pub more: usize,
    /// Whether the patch was longer than is handed on, so that the last files have none.
    pub cut: bool,
}

/// The words of `words` that are commits of the repository in `dir`, each
/// with the commit whole: those that are no commit's id as written
/// ([`is_id`]) are not asked, nor any beyond [`MOST_KNOWN`].
pub async fn known(dir: &Path, words: &[String]) -> Result<BTreeMap<String, String>, Error> {
    let mut asked: Vec<String> = Vec::new();
    for word in words.iter().filter(|word| is_id(word)) {
        if !asked.contains(word) && asked.len() < MOST_KNOWN {
            asked.push(word.clone());
        }
    }
    if asked.is_empty() || !seen::is_repository(dir) {
        return Ok(BTreeMap::new());
    }
    let mut command = tokio::process::Command::from(git::git(dir));
    command
        .args(KNOWN)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let lines: String = asked.iter().map(|word| format!("{word}\n")).collect();
    let asking = async {
        let mut child = command.spawn()?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(lines.as_bytes()).await?;
        }
        child.wait_with_output().await
    };
    match tokio::time::timeout(ASKING, asking).await {
        Ok(Ok(output)) if output.status.success() => {
            Ok(known_in(&asked, &String::from_utf8_lossy(&output.stdout)))
        }
        Ok(Ok(output)) => Err(Error::unavailable(format!(
            "git could not say which are commits: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))),
        Ok(Err(err)) => {
            Err(Error::unavailable(format!("git could not be started: {err}. Is git installed?")))
        }
        Err(_) => Err(Error::unavailable(format!(
            "git did not say which are commits in {} seconds",
            ASKING.as_secs()
        ))),
    }
}

/// The commit `id` names in the repository in `dir`, as its view shows
/// it; refused where it names none, or no commit, or is no id.
pub async fn shown(dir: &Path, id: &str) -> Result<Shown, Error> {
    let nothing = || Error::not_found(format!("this repository has no commit `{id}`"));
    if !is_id(id) || !seen::is_repository(dir) {
        return Err(nothing());
    }
    let whole = known(dir, &[id.to_string()]).await?.remove(id).ok_or_else(nothing)?;
    let contains = format!("--contains={whole}");
    let (of, holding_it) = ([whole.as_str()], [contains.as_str(), "refs/heads", "refs/remotes"]);
    let (said, holders, remotes) = tokio::try_join!(
        seen::answered(dir, ONE, &of),
        seen::answered(dir, CONTAINING, &holding_it),
        seen::answered(dir, git::REMOTES, &[]),
    )?;
    let one = one(&said).ok_or_else(nothing)?;
    let against: Vec<&str> = match one.parents.first() {
        Some(parent) => vec![parent, &whole],
        None => vec![&whole],
    };
    let (named, patch) =
        tokio::try_join!(seen::answered(dir, PATHS, &against), seen::answered(dir, CHANGED, &against))?;
    let (patch, cut) = bounded(patch, PATCH);
    let (files, more) = filed(paths(&named), pieces(&patch));
    let branches = holding(&holders);
    let hosted = git::remotes(&remotes)
        .into_iter()
        .filter(|remote| branches.iter().any(|branch| branch.remote.as_deref() == Some(remote.name.as_str())))
        .filter_map(|remote| {
            let (host, link) = page_of(&remote.fetch, &whole)?;
            Some(Hosted { remote: remote.name, host, link })
        })
        .collect();
    Ok(Shown { one, branches, hosted, files, more, cut })
}
