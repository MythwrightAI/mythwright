//! A project's repository as Run reads it: its branches to choose from,
//! local and as each remote holds them, and what its remotes have now,
//! fetched fresh when a person asks. It came out of the daemon's routes
//! (`deployed`'s `deploys.rs`) when that crate was at its ceiling; the
//! routes ask who may first, and each is a call of what is here.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use journal::Journal;
use kernel::Error;
use kernel::git::{self, Branch};
use serde_json::{Value, json};

/// How long git is given to list a repository's branches, and to fetch.
const LISTING: Duration = Duration::from_secs(20);
const FETCHING: Duration = Duration::from_secs(300);

/// The project's folder where it is a repository of its own; why not where
/// it is not. A folder inside another repository is not one: git asked
/// there would answer for the repository around it. `dir` is where the
/// project's folder is, where there is such a project.
pub fn repository(project: &str, dir: Option<PathBuf>) -> Result<PathBuf, Error> {
    let dir = dir.ok_or_else(|| Error::not_found(format!("there is no project `{project}`")))?;
    match git::is_repository(&dir) {
        true => Ok(dir),
        false => Err(Error::invalid(format!(
            "`{project}` is no repository: its folder has no git history of its own, so it has no branch to run. \
             Make it one (`git init` in {}), or add the project from a repository",
            dir.display()
        ))),
    }
}

/// What git said, as text, or why it said nothing.
struct Said {
    ok: bool,
    out: String,
    err: String,
}

impl Said {
    /// The last of what it said of why, in its words.
    fn why(&self) -> String {
        let said = self.err.lines().rev().find(|line| !line.trim().is_empty());
        said.or_else(|| self.out.lines().last()).unwrap_or("git ended without saying why").trim().to_string()
    }
}

/// Asks git `asked` of the repository in `dir`, for at most `within`.
async fn ask(dir: &Path, asked: &[&str], within: Duration) -> Result<Said, Error> {
    let mut command = git::git(dir);
    command.args(asked);
    answer(command, asked, within).await
}

async fn answer(command: std::process::Command, asked: &[&str], within: Duration) -> Result<Said, Error> {
    let mut command = tokio::process::Command::from(command);
    command.kill_on_drop(true);
    match tokio::time::timeout(within, command.output()).await {
        Ok(Ok(output)) => Ok(Said {
            ok: output.status.success(),
            out: String::from_utf8_lossy(&output.stdout).into_owned(),
            err: String::from_utf8_lossy(&output.stderr).into_owned(),
        }),
        Ok(Err(err)) => {
            Err(Error::unavailable(format!("git could not be started: {err}. Is git installed?")))
        }
        Err(_) => Err(Error::unavailable(format!(
            "git did not answer `git {}` in {} seconds",
            asked.first().copied().unwrap_or_default(),
            within.as_secs()
        ))),
    }
}

/// The branches of the repository in `dir`, local and as each remote holds them.
pub async fn listed(dir: &Path) -> Result<Vec<Branch>, Error> {
    let said = ask(dir, git::BRANCHES, LISTING).await?;
    match said.ok {
        true => Ok(git::branches(&said.out)),
        false => Err(Error::unavailable(format!("git could not list the branches: {}", said.why()))),
    }
}

/// The names of the remotes of the repository in `dir`, so that whoever
/// shows Fetch shows it only where there is one to ask.
async fn remotes(dir: &Path) -> Result<Vec<String>, Error> {
    let said = ask(dir, &["remote"], LISTING).await?;
    Ok(said.out.lines().map(str::trim).filter(|name| !name.is_empty()).map(str::to_string).collect())
}

/// The branches of `project`, whose repository is `dir`, with its
/// remotes. One that is no repository says so, and has none.
pub async fn branches(project: &str, dir: Result<PathBuf, Error>) -> Result<Value, Error> {
    match dir {
        Ok(dir) => {
            let remotes = remotes(&dir).await?;
            let branches = listed(&dir).await?;
            Ok(json!({ "project": project, "repository": true, "remotes": remotes, "branches": branches }))
        }
        Err(not) => Ok(
            json!({ "project": project, "repository": false, "remotes": [], "branches": [], "said": not.message }),
        ),
    }
}

/// The words that ask every remote, for the git that is here.
async fn every_remote() -> Vec<&'static str> {
    let mut asking = tokio::process::Command::from(git::asking_version());
    let said = tokio::time::timeout(LISTING, asking.kill_on_drop(true).output()).await;
    let version =
        said.ok().and_then(Result::ok).and_then(|said| git::version(&String::from_utf8_lossy(&said.stdout)));
    git::leaving_no_fetch_head(&["fetch", "--all", "--prune", "--no-recurse-submodules"], version.as_ref())
}

/// Asks `asked`, which speaks to remotes, of the repository in `dir`, once
/// each place git would write there was looked at (`hosting::written`):
/// what it said, and where a link was taken away.
async fn reach(dir: &Path, asked: &[&str]) -> Result<(Said, Vec<String>), Error> {
    let mut command = git::git(dir);
    command.args(asked);
    let ready = hosting::written::ready(&hosting::Walls::Open, dir, dir, command, asked, false)
        .map_err(Error::unavailable)?;
    Ok((answer(ready.git, asked, FETCHING).await?, ready.taken))
}

/// Asks every remote of `project`'s repository in `dir` what it has now,
/// and says what that brought: by the remotes' branches before and after,
/// never by what git printed. How long it took is measured
/// (`project.fetched`).
pub async fn fetch(journal: &Journal, project: &str, dir: &Path) -> Result<Value, Error> {
    let remotes = remotes(dir).await?;
    if remotes.is_empty() {
        return Err(Error::invalid(format!(
            "`{project}`'s repository has no remote to fetch from: its branches are all here (`git remote add origin <address>` gives it one)"
        )));
    }
    let before = listed(dir).await?;
    let started = Instant::now();
    let asked = every_remote().await;
    let (mut said, mut taken) = reach(dir, &asked).await?;
    // Another git holding a lock had done nothing: it is asked again, for a while.
    // In the world's time, as that git keeps it (`git::Waited`).
    let mut waited = git::Waited::default();
    while let Some(lock) = git::lock_met(&said.err) {
        if waited.spent() {
            said.err = format!("{}\n{}", said.err, git::lock_kept(&lock));
            break;
        }
        waited.moment().await;
        let again = reach(dir, &asked).await?;
        said = again.0;
        taken.extend(again.1);
    }
    let took = started.elapsed().as_secs_f64() * 1000.0;
    journal.measure("project.fetched", &[("project", project)], took, said.ok);
    if !said.ok {
        return Err(Error::unavailable(format!(
            "`{project}`'s remotes could not be asked what they have: {}. Git is asked as whoever runs the daemon and \
             prompts nobody, so a remote that wants a password or a key is reached only where git can sign in \
             without asking (a key of its own, or a helper it is told of)",
            said.why()
        )));
    }
    let after = listed(dir).await?;
    let came = git::fetched(&before, &after);
    let mut says = came.said();
    if !taken.is_empty() {
        let at = taken.iter().map(|at| format!("`{at}`")).collect::<Vec<_>>().join(", ");
        says.push_str(&format!(". A link was where git keeps a file of its own, and was taken away: {at}"));
    }
    Ok(json!({ "project": project, "said": says, "fetched": came, "remotes": remotes, "branches": after }))
}
