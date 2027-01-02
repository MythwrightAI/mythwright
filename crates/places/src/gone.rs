//! A place whose branch is gone: renamed or deleted by somebody who could not
//! tell the worktree, which only reads as much to most programs behind a wall.
//!
//! Git goes on there as in a repository with nothing in it: the next commit
//! has no parent, and the branch that it makes again holds none of what was
//! done before. So nothing is committed there (`place.keep`), and it is said
//! how the branch is put back, which leaves every file as it is. An item whose
//! branch went after its last commit is no item without work, and is not passed
//! over as one (`place.merge`, `place.gather`). Whoever works there may have
//! committed by then. Such a branch shares no commit with the
//! project's, and git merges none of that kind; but it replays one commit by
//! commit, so that is asked here first (`place.merge`).

use std::path::Path;

use hosting::repository::is_file;
use runner::ActionError;

use crate::{Place, UNDER};

/// How many of the last lines of a log are asked about, where what they name is not there.
const LINES: usize = 8;

impl Place {
    /// Why nothing may be committed in the worktree at `at`, which is said as
    /// `dir`: it is on a branch that is not there. Nothing where it is at a
    /// commit, or never was. An item's worktree is only ever made on a branch
    /// that has one, so there it is missed whatever its log says: logs can be
    /// turned off, and what they hold runs out. Anywhere else only the log
    /// tells it from a repository that waits for its first commit.
    pub(crate) async fn branch_gone(&self, at: &Path, dir: &str) -> Result<Option<String>, ActionError> {
        // 1 is that there is none. Where git cannot read the repository at all, what comes next says why.
        if !self.ask(at, &["rev-parse", "--verify", "--quiet", "HEAD"]).await?.is(1) {
            return Ok(None);
        }
        let own = self.does(at, &["rev-parse", "--absolute-git-dir"]).await?;
        let log = hosting::repository::log_of(Path::new(own.out.trim())).unwrap_or_default();
        // Each line says what it was at before, what it was at then, and who did it.
        let is_an_id = |id: &&str| id.bytes().all(|c| c.is_ascii_hexdigit()) && id.bytes().any(|c| c != b'0');
        let ids = log.lines().rev().filter_map(|line| line.split(' ').nth(1)).filter(is_an_id);
        let mut was = None;
        for id in ids.take(LINES) {
            if self.ask(at, &["cat-file", "-e", &format!("{id}^{{commit}}")]).await?.ok() {
                was = Some(id);
                break;
            }
        }
        let of_an_item = at.parent() == Some(self.project.join(UNDER).as_path()) && is_file(&at.join(".git"));
        if was.is_none() && !of_an_item {
            return Ok(None);
        }
        let on = self.ask(at, &["symbolic-ref", "--quiet", "HEAD"]).await?;
        let on = on.out.trim().strip_prefix("refs/heads/").map_or_else(|| self.branch(), str::to_string);
        let named = in_a_shell(&on);
        let back = match was {
            Some(was) => format!("Put the branch back in the project's folder (`git branch {named} {was}`)"),
            None => format!(
                "The log there does not say what it was at. In the project's folder, find the last commit of that \
                 work (`git log --all`; a branch that was renamed has it under its other name) and put the branch \
                 back at it (`git branch {named} <commit>`)"
            ),
        };
        Ok(Some(format!(
            "`{dir}` is on the branch `{on}`, which is not there: it was renamed or deleted, or begun with no commit. \
             One made there now would have none of the work before it. Nothing was done, and every file there is as \
             it was. {back}, and have this done again"
        )))
    }

    /// Why `item`, which has no branch called `branch`, is not passed over as one
    /// with no work of its own: its worktree is there, at a commit. Nothing where
    /// there is none: it was worked in the project itself, or is tidied away.
    pub(crate) async fn branch_lost(&self, item: &str, branch: &str) -> Result<Option<String>, ActionError> {
        let dir = format!("{UNDER}/{item}");
        let at = self.project.join(&dir);
        // One that git knows nothing of has no work it could name.
        if !is_file(&at.join(".git")) || !self.ask(&at, &["rev-parse", "--absolute-git-dir"]).await?.ok() {
            return Ok(None);
        }
        if let Some(why) = self.branch_gone(&at, &dir).await? {
            return Ok(Some(why));
        }
        if !self.ask(&at, &["rev-parse", "--verify", "--quiet", "HEAD"]).await?.ok() {
            return Ok(None);
        }
        Ok(Some(format!(
            "`{dir}` is not on its own branch `{branch}`, which is not there: it was renamed or deleted. Nothing was done, \
             and every file there is as it was. Put the branch back where that worktree is now, in the project's \
             folder (`git -C {} checkout -B {}`), and have this done again",
            in_a_shell(&dir),
            in_a_shell(branch)
        )))
    }

    /// Why `what`, the item's branch or a commit of it, is not replayed onto the
    /// project's branch: they share no commit.
    pub(crate) async fn shares_none(&self, what: &str) -> Result<Option<String>, ActionError> {
        // 1 is that there is none. Anything else is for what comes next to say.
        if !self.ask(&self.project, &["merge-base", "HEAD", what]).await?.is(1) {
            return Ok(None);
        }
        Ok(Some(format!(
            "`{}` shares no commit with the project's branch, as where it was gone when somebody committed in `{}`: \
             nothing is merged. What it was at before is in the log there (`git reflog`). In that folder, `git reset \
             --soft <that commit>` and a new commit put the same files on top of it",
            self.branch(),
            self.place()
        )))
    }
}

/// The name of a branch as a person can hand it to a shell: whoever works in a
/// worktree writes what it is on, and a name may have a command in it.
fn in_a_shell(name: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "/._-".contains(c);
    if name.chars().all(plain) { name.to_string() } else { format!("'{}'", name.replace('\'', r"'\''")) }
}
