//! Which of a project's branches moved, as its repository says: what a
//! pipeline triggered by a branch hears (`project.branch.moved`).
//!
//! A branch is a file of the repository's own (`refs/heads/<name>`), or a
//! line of `packed-refs` where git writes them together, and every way a
//! branch moves (a commit, a merge, a fetch into it, a reset, a push to
//! the repository from somewhere else) writes one of those. So the
//! folders they are in are followed as the system can say (`hosting::
//! Watch`), and nothing looks on a timer; what moved is read from git as
//! it is then, set against what was said last ([`moved`]).
//!
//! Each move is said only where something asked for it ([`Followed`],
//! `branches.follow`): agents commit on branches of their own all day, and
//! nothing is to be said of each where nothing hears. Whoever asks asks
//! again as the daemon starts (`std/pipeline` does, on `system.started`):
//! what is asked is kept in memory only. What a move says of a piece of
//! work (`crate::noted`) is said for every project, and kept apart ([`noted`]).
//!
//! Where it was said last is kept by whoever says it, in the write that
//! says it, so that a branch that moved while the daemon was away, or in
//! the moment it went, is said once it is back, and none twice. Only
//! branches are said, never a remote's or a tag.

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use behaviour::ActionSpec;
use journal::Journal;
use kernel::Source;
use runner::{ActionError, Registry};
use serde_json::json;

/// Where each branch of a project was said to be last, by the project, in
/// the journal that keeps what is said of it.
pub const NAMESPACE: &str = "branches";

/// How long git is given to list the branches.
const ASKING: Duration = Duration::from_secs(20);

/// How many folders under `refs/heads` are followed: one for each part of
/// a branch's name that has a `/` (`lane/…`, `feature/…`).
const MOST_FOLDERS: usize = 200;

/// What a repository's branches point at, by each one's short name.
pub type Heads = BTreeMap<String, String>;

/// A branch that moved: from where to where, either empty where it was
/// made or taken away.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moved {
    pub branch: String,
    pub from: String,
    pub to: String,
}

/// What moved between what was said last and what is so now, in the
/// order of the branches' names.
pub fn moved(was: &Heads, now: &Heads) -> Vec<Moved> {
    let names: BTreeSet<&String> = was.keys().chain(now.keys()).collect();
    names
        .into_iter()
        .filter_map(|branch| {
            let (from, to) =
                (was.get(branch).cloned().unwrap_or_default(), now.get(branch).cloned().unwrap_or_default());
            (from != to).then(|| Moved { branch: branch.clone(), from, to })
        })
        .collect()
}

/// The branches git listed with `--format=%(refname:short)%09%(objectname)`.
pub fn heads_of(listed: &str) -> Heads {
    listed
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .filter(|(name, commit)| !name.is_empty() && !commit.is_empty())
        .map(|(name, commit)| (name.trim().to_string(), commit.trim().to_string()))
        .collect()
}

/// The branches of the repository in `dir` as they are; nothing where it
/// is no repository or git could not say.
pub async fn heads(dir: &Path) -> Result<Heads, String> {
    let mut command = tokio::process::Command::from(kernel::git::git(dir));
    command
        .args(["for-each-ref", "--format=%(refname:short)%09%(objectname)", "refs/heads"])
        .kill_on_drop(true);
    match tokio::time::timeout(ASKING, command.output()).await {
        Ok(Ok(output)) if output.status.success() => Ok(heads_of(&String::from_utf8_lossy(&output.stdout))),
        Ok(Ok(output)) => Err(String::from_utf8_lossy(&output.stderr).trim().to_string()),
        Ok(Err(err)) => Err(format!("git could not be started: {err}. Is git installed?")),
        Err(_) => Err(format!("git did not list the branches in {} seconds", ASKING.as_secs())),
    }
}

/// The folders a repository's branches are written in: its own folder,
/// for `packed-refs`, and `refs/heads` with each folder under it. None
/// where `.git` is no folder (a worktree of another repository), or has no
/// repository in it.
pub fn folders(dir: &Path) -> Vec<PathBuf> {
    let own = dir.join(".git");
    if !kernel::git::is_one(&own) {
        return Vec::new();
    }
    let mut found = vec![own.clone()];
    let mut under = vec![own.join("refs").join("heads")];
    while let Some(folder) = under.pop() {
        if !folder.is_dir() || found.len() > MOST_FOLDERS {
            continue;
        }
        if let Ok(entries) = std::fs::read_dir(&folder) {
            under.extend(entries.flatten().map(|entry| entry.path()).filter(|path| path.is_dir()));
        }
        found.push(folder);
    }
    found
}

/// The projects whose branches something asked to follow since the
/// daemon started, and the telling that one more was.
#[derive(Default)]
pub struct Followed {
    asked: Mutex<BTreeSet<String>>,
    told: tokio::sync::Notify,
}

impl Followed {
    /// Says that `project`'s branches are to be followed; told to whoever
    /// follows where they were not.
    pub fn ask(&self, project: &str) {
        if self.asked.lock().expect("followed lock").insert(project.to_string()) {
            self.told.notify_one();
        }
    }

    /// The projects asked for.
    pub fn projects(&self) -> Vec<String> {
        self.asked.lock().expect("followed lock").iter().cloned().collect()
    }

    /// Waits until a project nobody had asked for is asked for.
    pub async fn more(&self) {
        self.told.notified().await;
    }
}

/// Adds `branches.follow`.
pub fn register(registry: &mut Registry, followed: std::sync::Arc<Followed>) {
    let spec = ActionSpec::new(
        "branches.follow",
        "Have the project's branches said as they move (`project.branch.moved`), until the daemon stops. Asked again it changes nothing.",
    )
    .capability("projects:read")
    .output("project", "the project whose branches are followed")
    .idempotent();
    registry.add_fn(spec, move |cx, _args| {
        let followed = followed.clone();
        Box::pin(async move {
            let Some(project) = cx.project().map(str::to_string) else {
                return Err(ActionError::new(
                    "branches are followed for a project, and this was applied for none: apply it for the project",
                ));
            };
            // Where they are as it is asked is kept, where nothing was, so
            // that one that moves before the follower has begun is said.
            let journal = cx.engine().journal().of(Some(&project));
            begun(&journal, &project, &cx.workdir()).await;
            followed.ask(&project);
            Ok(json!({ "project": project }))
        })
    });
}

/// What a project's moves say, each an event's topic, whose it is and what it says.
pub type Says = Vec<(&'static str, Source, serde_json::Value)>;

/// Keeps where each branch of the repository in `dir` is, where nothing
/// was kept of the project, and says nothing: a branch that moves from
/// then on is said by whoever follows it, who may have just said one.
pub async fn begun(journal: &Journal, project: &str, dir: &Path) {
    let Ok(now) = heads(dir).await else { return };
    written(journal, project, &None, &now, Vec::new()).await;
}

/// Says each branch of the repository in `dir` that moved since it was
/// last said (`project.branch.moved`).
pub async fn said(journal: &Journal, project: &str, dir: &Path) {
    let says = |moved: Vec<Moved>, _| async move {
        let say = |one: &Moved| {
            let data = json!({ "project": project, "branch": one.branch, "from": one.from, "to": one.to });
            ("project.branch.moved", Source::actor("system"), data)
        };
        moved.iter().map(say).collect()
    };
    since(journal, project, dir, says).await;
}

/// Says what `says` makes of each branch that moved since it was last
/// asked, for what its moves mean to whoever asks (`crate::noted`). Where
/// that was is kept apart from what [`said`] keeps: that one begins only
/// once something asks to hear moves, and is owed every one since.
///
/// `last` is where they were the last time it was asked since the daemon
/// started: a repository says it changed for much that moves no branch (a
/// file staged, a lock taken), and then nothing is read of what is kept.
pub async fn noted<F: Future<Output = Says>>(
    journal: &Journal,
    project: &str,
    dir: &Path,
    last: &Mutex<Option<Heads>>,
    says: impl Fn(Vec<Moved>, Heads) -> F,
) {
    let Ok(now) = heads(dir).await else { return };
    if last.lock().expect("last heads lock").as_ref() == Some(&now) {
        return;
    }
    if since(journal, &noted_key(project), dir, says).await {
        *last.lock().expect("last heads lock") = Some(now);
    }
}

/// The key under which where a project's branches were last noted is kept.
pub fn noted_key(project: &str) -> String {
    format!("@noted/{project}")
}

/// Says what `says` makes of the moves since what is kept under `key`, and
/// of where each branch was, with where each is now kept in the same
/// write; where nothing was ever kept, keeps it and says nothing. What was
/// kept is as it was read before, or all of it is read and worked out
/// again, so that nothing says one move twice. Whether it came to that.
async fn since<F: Future<Output = Says>>(
    journal: &Journal,
    key: &str,
    dir: &Path,
    says: impl Fn(Vec<Moved>, Heads) -> F,
) -> bool {
    for _ in 0..TRIES {
        let Ok(now) = heads(dir).await else { return false };
        let Ok(kept) = journal.kv_get(NAMESPACE, key).await else { return false };
        let was: Option<Heads> = kept.and_then(|kept| serde_json::from_value(kept).ok());
        let events = match &was {
            None => Vec::new(),
            Some(was) => match moved(was, &now) {
                none if none.is_empty() => return true,
                moved => says(moved, was.clone()).await,
            },
        };
        if written(journal, key, &was, &now, events).await {
            return true;
        }
    }
    false
}

/// How often what moved is read again where another kept it meanwhile.
const TRIES: usize = 5;

/// Says `events` and keeps `now` under `key`, where what is kept there is still `was`; whether it was.
async fn written(journal: &Journal, key: &str, was: &Option<Heads>, now: &Heads, events: Says) -> bool {
    let (key, was, now) = (key.to_string(), was.clone(), now.clone());
    let written = journal.write(move |writing| {
        let kept: Option<String> = writing
            .transaction()
            .query_row("SELECT value FROM kv WHERE namespace = ?1 AND key = ?2", [NAMESPACE, &key], |row| {
                row.get(0)
            })
            .ok();
        let kept: Option<Heads> = kept.and_then(|kept| serde_json::from_str(&kept).ok());
        if kept != was {
            return Ok(false);
        }
        for (topic, source, data) in &events {
            writing.say(topic, source.clone(), data.clone())?;
        }
        writing.keep(NAMESPACE, &key, &json!(now))?;
        Ok(true)
    });
    // What could not be written is not tried again here: it is said as the branches next move.
    written.await.map_or(true, |(written, _)| written)
}
