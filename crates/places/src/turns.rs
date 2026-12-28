//! The turns an action takes among the daemon's own gits in one
//! repository, and the gits that are asked only with the repository's list
//! of worktrees held: why each is what it is, and what was tried to find
//! it, is in [`crate::asking`].

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;

use kernel::git;
use runner::ActionError;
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
            // A repository of the project's own is known without asking.
            if kernel::git::own(&self.project).is_some() {
                return Ok(Some(self.project.join(".git")));
            }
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
    /// repository's list of worktrees, or reads it to see where a branch is
    /// checked out, with that held for this one git. It is held for a few
    /// milliseconds at most and waited for without a word.
    pub(super) async fn listed(&self, asked: &[&str]) -> Result<Said, ActionError> {
        let _list = self.list().await?;
        self.ask(&self.project, asked).await
    }

    /// The repository's worktrees as git lists them (`worktree list
    /// --porcelain`), read with the list held. It only reads, but it reads
    /// every worktree's part of the list, and stops at one that another
    /// git is half way through adding or removing (`failed to read
    /// .git/worktrees/<id>/commondir`, or its `locked`, or `Invalid
    /// path`): read in no turn beside another item's place being made or
    /// cleared, an item's own place was said to be one whose worktrees
    /// could not be listed, and was kept for a person who had nothing to
    /// do there (card 1658). Git's answer, whatever it is, and all of it:
    /// a repository of many worktrees says more than is kept of what git
    /// says otherwise, and its lines are not each written in the step's log.
    pub(super) async fn worktrees(&self) -> Result<Said, ActionError> {
        let _list = self.list().await?;
        self.read(&self.project, &["worktree", "list", "--porcelain"]).await
    }

    /// The repository's list of worktrees, held for what is asked next and
    /// waited for without a word.
    pub(super) async fn list(&self) -> Result<OwnedMutexGuard<()>, ActionError> {
        let list = self.git.list(&self.shared().await?);
        tokio::select! {
            list = list.lock_owned() => Ok(list),
            () = self.cx.cancel().cancelled() => Err(ActionError::cancelled()),
        }
    }

    /// A worktree added at `place` on `onto`, as `git worktree add` would
    /// add it, but with only its adding in the list held: it is added with
    /// nothing checked out and locked as one being made, its files are
    /// checked out after that, and then it is unlocked. Cut off before
    /// that, it is one `half_made` finds. A branch made for it is made
    /// first, by itself, so that the adding may be asked again
    /// ([`Self::added`]); and it is taken away again where the worktree
    /// could not be added, as nothing was ever on it. What git said where
    /// it could not be added or its files checked out.
    pub(super) async fn add_worktree(&self, place: &str, onto: Onto<'_>) -> Result<Said, ActionError> {
        let branch = match onto {
            Onto::Branch(branch) => branch,
            Onto::New { branch, from } => {
                // Following nothing, a remote's branch neither: what a branch follows is written in the settings,
                // which nothing here writes (`branched`).
                let mut made = vec!["branch", "--quiet", "--no-track", branch];
                made.extend(from);
                let made = self.listed(&made).await?;
                if !made.ok() {
                    return Ok(made);
                }
                branch
            }
        };
        let added = self.added(place, branch).await?;
        if !added.ok() {
            if matches!(onto, Onto::New { .. })
                && let Some(tip) = self.tip_of(branch).await?
            {
                self.drop_branch(branch, &tip).await?;
            }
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

    /// The worktree at `place` added on `branch`, which is there. Somebody
    /// else's git keeping the repository up (git's own after their commit,
    /// or theirs by hand) takes away what it finds unfinished among the
    /// worktrees, and in the moment between git's making a worktree's
    /// folder there and its saying that it is making it, that is this one:
    /// git then stops, and takes away what it had made. So it is asked
    /// again, a few times; the daemon's own gits keep the repository up
    /// with the list held ([`Self::upkeep`]), so this is only ever another's.
    async fn added(&self, place: &str, branch: &str) -> Result<Said, ActionError> {
        let add =
            ["worktree", "add", "--quiet", "--no-checkout", "--lock", "--reason", MAKING, place, branch];
        let mut asked = 1;
        loop {
            let added = self.listed(&add).await?;
            if added.ok() || !git::unmade_under(&added.err) || asked == UNMADE_TRIES {
                return Ok(added);
            }
            self.note("what git keeps of the worktree was taken away as it was being made, by another git keeping the repository up: it is added again");
            asked += 1;
        }
    }

    /// Git's own upkeep of the repository (`git maintenance run --auto`),
    /// which git would have started by itself, detached, after a commit, a
    /// merge or a fetch the daemon asked for, had it not been told not to
    /// (`kernel::git`): asked here with the list held, since what it may do
    /// includes taking away worktrees it finds unfinished, which a
    /// worktree being added is for a moment. Mostly it finds nothing to do
    /// and is over at once. What it says is nobody's business but its log's.
    pub(super) fn upkeep(&self) -> Pin<Box<dyn Future<Output = Result<(), ActionError>> + Send + '_>> {
        Box::pin(async move {
            let _list = self.list().await?;
            self.ask_once(&self.project, &["maintenance", "run", "--auto", "--quiet"]).await?;
            Ok(())
        })
    }
}

/// What a worktree is added on.
pub(super) enum Onto<'a> {
    /// A branch the repository has.
    Branch(&'a str),
    /// A branch made for it, cut from `from` (what the project's folder has
    /// checked out, where that is not said).
    New { branch: &'a str, from: Option<&'a str> },
}

/// How many times a worktree whose bookkeeping was taken away from under
/// it is asked for: another's upkeep takes away what it finds unfinished
/// once, and is over in a moment.
const UNMADE_TRIES: usize = 5;

/// What git asked for these does to the repository's objects, after which
/// git would keep the repository up by itself ([`Place::upkeep`]).
pub(super) fn kept_up_after(asked: &[&str]) -> bool {
    let writes = ["commit", "merge", "rebase", "revert", "cherry-pick", "fetch", "pull", "am"];
    asked.first().is_some_and(|first| writes.contains(first)) && !asked.contains(&"--abort")
}
