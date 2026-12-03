//! The turns an action takes among the daemon's own gits in one
//! repository, and the gits that are asked only with the repository's list
//! of worktrees and its settings held: why each is what it is, and what was
//! tried to find it, is in [`crate::asking`].

use std::path::PathBuf;

use conductor::ActionError;
use tokio::sync::OwnedMutexGuard;

use super::{Place, Said};

/// What git writes in a worktree it is still making, and leaves there if
/// it is cut off; and what a place is locked with while it is made here,
/// so that one cut off in the middle is known the same way (`half_made`).
pub(super) const MAKING: &str = "initializing";

impl Place {
    /// The folder the repository's worktrees share, which is what each turn
    /// is of; where there is no repository, the project's folder stands for
    /// it.
    async fn shared(&self) -> Result<PathBuf, ActionError> {
        let common = self.common().await?;
        let folder = common.unwrap_or_else(|| self.project.clone());
        Ok(kernel::whole::whole(&folder).unwrap_or(folder))
    }

    /// The folder the repository's worktrees share, as git says it; nothing
    /// where there is no repository. Asked once an action, whatever asks it.
    pub(super) async fn common(&self) -> Result<Option<PathBuf>, ActionError> {
        let asked = || async {
            let common = self.ask(&self.project, &["rev-parse", "--git-common-dir"]).await?;
            Ok::<_, ActionError>(common.ok().then(|| self.project.join(common.out.trim())))
        };
        self.common.get_or_try_init(asked).await.cloned()
    }

    /// The repository's turn, for an action that writes in the project's
    /// own folder: held until what it was taken for is over.
    pub(super) async fn turn(&self) -> Result<OwnedMutexGuard<()>, ActionError> {
        let turn = self.git.turn(&self.shared().await?);
        let waiting =
            "another of the daemon's own gits is at work in the project's folder: this waits its turn";
        self.waits_turn(turn, waiting).await
    }

    /// The item's own turn, for an action on its place: held until the
    /// action is over, so that nothing else is done with its place meanwhile.
    pub(super) async fn own_turn(&self) -> Result<OwnedMutexGuard<()>, ActionError> {
        self.turn_of(&self.item).await
    }

    /// The turn of `item`'s place, which may be another's than the step's.
    pub(super) async fn turn_of(&self, item: &str) -> Result<OwnedMutexGuard<()>, ActionError> {
        let turn = self.git.item(&self.shared().await?, item);
        let waiting = format!("something else is being done with {item}'s place: this waits its turn");
        self.waits_turn(turn, &waiting).await
    }

    async fn waits_turn(
        &self,
        turn: super::asking::Held,
        waiting: &str,
    ) -> Result<OwnedMutexGuard<()>, ActionError> {
        if let Ok(free) = turn.clone().try_lock_owned() {
            return Ok(free);
        }
        self.note(waiting);
        tokio::select! {
            turn = turn.lock_owned() => Ok(turn),
            () = self.cx.cancel().cancelled() => Err(ActionError::cancelled()),
        }
    }

    /// Asks git, in the project's folder, something that writes the
    /// repository's list of worktrees or its settings, with that held for
    /// this one git. It is held for a few milliseconds at most and waited
    /// for without a word.
    pub(super) async fn listed(&self, asked: &[&str]) -> Result<Said, ActionError> {
        let list = self.git.list(&self.shared().await?);
        let _list = tokio::select! {
            list = list.lock_owned() => list,
            () = self.cx.cancel().cancelled() => return Err(ActionError::cancelled()),
        };
        self.ask(&self.project, asked).await
    }

    /// A worktree added at `place`, as `git worktree add` with `asked`
    /// after its own options (where it goes, and the branch or commit),
    /// would add it, but with only its adding in the list held: it is
    /// added with nothing checked out and locked as one being made, its
    /// files are checked out after that, and then it is unlocked. Cut off
    /// before that, it is one `half_made` finds. What git said where it
    /// could not be added or its files checked out.
    pub(super) async fn add_worktree(&self, place: &str, asked: &[&str]) -> Result<Said, ActionError> {
        let mut add = vec!["worktree", "add", "--quiet", "--no-checkout", "--lock", "--reason", MAKING];
        add.extend_from_slice(asked);
        let added = self.listed(&add).await?;
        if !added.ok() {
            return Ok(added);
        }
        // What git itself does to check a new worktree's files out.
        let at = self.project.join(place);
        let filled = self.ask(&at, &["reset", "--hard", "--quiet", "--no-recurse-submodules"]).await?;
        if !filled.ok() {
            return Ok(filled);
        }
        self.listed(&["worktree", "unlock", place]).await
    }
}
