//! What git writes for an item's place, held to the repository and the folder
//! it works in (`hosting::written`): the wall each such git is started behind,
//! what is said of a link that was found where git keeps a file, and git
//! waited for so that none is left at work.

use std::path::Path;
use std::process::{Command, Output};
use std::sync::OnceLock;

use hosting::written::{ELSEWHERE, Ends, Ready, SCRATCH, never_asked, ready, was_elsewhere};
use kernel::{Source, git};
use runner::ActionError;
use serde_json::json;

use super::{Place, Said};

/// What one action has found out of how git may write.
#[derive(Default)]
pub(super) struct Writing {
    /// Whether the person's settings have commits signed, once asked.
    signs: tokio::sync::OnceCell<bool>,
    /// Said once, that the system holds no such wall.
    unheld: OnceLock<()>,
}

impl Place {
    /// `git`, which has been told that it is asked `asked` in `dir`, to be
    /// started, and whether it is behind a wall; or why it is not to be asked.
    pub(super) async fn readied(
        &self,
        dir: &Path,
        git: Command,
        asked: &[&str],
    ) -> Result<Result<(Command, bool), String>, ActionError> {
        let signs = git::makes_commits(asked) && self.signs(dir).await;
        let ready = ready(&self.hosting.walls(), &self.project, dir, git, asked, signs);
        let Ready { git, held, taken, unheld } = match ready {
            Ok(ready) => ready,
            Err(why) => return Ok(Err(why)),
        };
        if let Some(why) = unheld
            && self.writing.unheld.set(()).is_ok()
        {
            self.note(&format!(
                "git writes with no wall around it here ({why}): each place it writes is looked at before"
            ));
        }
        if !taken.is_empty() {
            self.unlinked(&taken).await?;
        }
        Ok(Ok((git, held)))
    }

    /// Why git was never asked, where what `answered` behind its wall was not git
    /// (`hosting::written::never_asked`). A wall may be started to find out.
    pub(super) async fn never_asked(&self, answered: &Output) -> Option<String> {
        if answered.status.success() {
            return None;
        }
        let (walls, project, ran) = (self.hosting.walls(), self.project.clone(), answered.clone());
        let found = tokio::task::spawn_blocking(move || never_asked(&walls, &project, &ran)).await;
        found.unwrap_or_else(|err| std::panic::resume_unwind(err.into_panic()))
    }

    /// What git `said` as it `answered` behind its wall. Where it, or what it
    /// started, was refused to write outside the repository, the system's words
    /// say nobody what to do: that is said after git's own. Where git went on
    /// without a filter that was, nobody would see it but in the step's log.
    pub(super) fn kept_within(&self, answered: &Output, mut said: Said) -> Said {
        if !was_elsewhere(answered) {
            return said;
        }
        if said.ok() {
            self.note(&format!(
                "git ended well, and something it started was refused to write: what a filter was to change may have \
                 been kept as it is. {ELSEWHERE}"
            ));
        } else {
            self.note(ELSEWHERE);
            let words = said.words();
            said.err = format!("{}. {ELSEWHERE}", words.trim_end().trim_end_matches('.'));
        }
        said
    }

    /// Whether whoever runs the daemon has their commits signed, which may
    /// start a program that writes in their home. Where git does not say, a
    /// commit is held as any other.
    async fn signs(&self, dir: &Path) -> bool {
        let asked = || async {
            let mut git = tokio::process::Command::from(git::git(dir));
            git.args(["config", "--type=bool", "--get", "commit.gpgSign"]).kill_on_drop(true);
            git.output().await.is_ok_and(|said| said.stdout.starts_with(b"true"))
        };
        *self.writing.signs.get_or_init(asked).await
    }

    /// Says where links were taken away: in the step's log, and of the item,
    /// to whoever may hear what set the step off.
    async fn unlinked(&self, taken: &[String]) -> Result<(), ActionError> {
        let at = taken.iter().map(|at| format!("`{at}`")).collect::<Vec<_>>().join(", ");
        self.note(&format!("a link was where git keeps a file of its own, and is taken away: {at}"));
        let project = self.cx.project();
        let data = json!({ "card": self.item, "project": project, "at": at, "count": taken.len() });
        let source =
            Source { actor: Some("system".into()), takes: self.cx.about().takes, ..self.cx.source() };
        self.cx.engine().journal().said_of(project).emit("place.unlinked", source, data).await?;
        Ok(())
    }
}

/// What `git` answered. Where it is `held` behind a wall, what was started is
/// the wall's holder, and git with it is ended where this is dropped.
pub(super) async fn answered(mut git: tokio::process::Command, held: bool) -> std::io::Result<Output> {
    if held {
        // Over what the step was handed: behind the wall nowhere else is for what is not kept.
        git.env(SCRATCH.0, SCRATCH.1);
    }
    let child = git.spawn()?;
    let leader = child.id().filter(|_| held);
    let waited = child.wait_with_output();
    tokio::pin!(waited);
    // After what it waits for, so that it is dropped before: the leader is still there to be named.
    let ends = Ends::with(leader);
    let said = waited.await;
    ends.over();
    said
}
