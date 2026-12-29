//! Two gits in one repository, and what is kept of what the daemon asks of
//! git for places ([`crate`]) so that they do not meet.
//!
//! - **A daemon that is stopping lets git finish** ([`Places::settle`]):
//!   nothing more is asked, and what is being asked is waited for.
//! - **What the daemon itself writes in one repository takes turns, as
//!   narrowly as git allows.** Git guards what it writes with locks and
//!   does not wait at most of them: of two that write at once the second
//!   is refused. What was found, by running many items' places at once in
//!   one repository (card 508), is this:
//!   - An item's worktree, its index and its branch are its own: git locks
//!     a branch as it writes it, and a commit, a checkout or a merge in one
//!     place does not meet another place's. So making, keeping and clearing
//!     an item's place go side by side with every other item's, each item
//!     taking only its own turn ([`Asking::item`]), held for the whole
//!     action, so that one item's actions never interleave.
//!   - The project's own folder (its index, its files, the branch it has
//!     checked out) is everybody's: what writes there (a merge into the
//!     project's branch, a revert, a branch brought forward) takes the
//!     repository's turn ([`Asking::turn`]), and holds it only for that.
//!   - One thing is shared by every worktree and guarded badly enough
//!     that the daemon's own gits must not meet there, now that none
//!     writes the settings ([`crate::branched`]): the list of worktrees
//!     (`.git/worktrees`). A worktree being added or removed is a folder
//!     there that is not yet, or no longer, whole, and a git that reads
//!     the list meanwhile to see where a branch is checked out (`worktree
//!     add`, `worktree remove`, `branch -f`) stops with `failed to read
//!     .git/worktrees/<id>/commondir`. So each such git takes the
//!     repository's list ([`Asking::list`]) for itself alone, and nothing
//!     but what goes with it is done while it is held. A worktree is
//!     added that way with nothing checked out (`--no-checkout`, locked in
//!     git's own word for one being made), its files are checked out
//!     after the list is let go of, and only then is it unlocked: the slow
//!     part, a checkout, is no part of what is held, and a stop in between
//!     leaves what `place.make` already knows to take away and make again.
//!   - The one git that reads the list whole holds it too (`worktree list`,
//!     asked to see what a place has checked out before it is taken away,
//!     and where a branch brought forward is checked out:
//!     `Place::worktrees`). It writes nothing, but it stops the same way
//!     at a worktree another item's action is half way through adding or
//!     removing, with `failed to read` its `commondir` or its `locked`, or
//!     `Invalid path`: about one such read in three hundred beside a
//!     worktree added and removed over and over. A place cleared beside a
//!     train's being made was then kept for a person, as one whose
//!     worktrees could not be listed (card 1658).
//!   - Git's own upkeep of the repository writes the list too: it takes
//!     away every worktree it finds unfinished (`worktree prune`), and a
//!     worktree being added is, in the moment between git's making its
//!     folder in the list and its writing there that it is making it.
//!     Git starts that upkeep by itself, detached and in no turn of ours,
//!     after a commit, a merge or a fetch, and since git made its geometric
//!     upkeep everybody's (2.56 on the hosted machines; not 2.53) it looks
//!     for such worktrees each time: a place made beside a merge stopped
//!     with `could not open '.git/worktrees/<id>/locked'` (card 908). So
//!     the daemon's gits start no upkeep (`kernel::git`), and whatever
//!     asked for a commit, a merge or a fetch asks for the upkeep itself
//!     after it, with the list held (`Place::upkeep`): mostly it finds
//!     nothing to do and is over at once. Somebody else's git keeps the
//!     repository up in no turn of ours (an agent's commit in its place,
//!     a person's own), so a worktree whose part of the list was taken
//!     away as it was added is added again (`Place::added`): git takes
//!     away what it had made, and a branch made for it is made apart,
//!     before, so that asking again asks the same.
//!   - `packed-refs` and the index of the project's folder need nothing of
//!     ours: git waits for `packed-refs` itself for a moment, and only a
//!     merge writes that index, in the repository's turn.
//!
//!   Turns are taken in one order, an item's, the repository's, the list,
//!   so that none waits for one that waits for it; and the list is held
//!   only for one git, or the three that delete a branch, never while
//!   anything else is waited for. Reading
//!   takes no turn, but for the list of worktrees read whole, and neither
//!   does what speaks to a remote, which may be slow: nothing of one
//!   repository waits on a remote for another item.
//! - **A lock met all the same is somebody else's**: a person's own git
//!   at work in the project's folder, or an agent's program in its
//!   worktree. It is waited for, and what was refused is asked again
//!   (`Place::patiently`, by `kernel::git::LOCK_PATIENCE`). But a git that
//!   did what it was asked is answered, whatever it said of a lock besides:
//!   some say so of what they do on the side and go on without (a commit
//!   or a checkout clearing `MERGE_HEAD` waits a moment for `packed-refs`,
//!   then says it could not take it), and asked again what was done would
//!   be done twice (a second commit has nothing to commit, a branch made
//!   is there already).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use kernel::git;

use crate::Places;

/// What is being asked of git for places just now, whether anything more
/// may be, and whose turn it is in each repository.
#[derive(Default)]
pub(crate) struct Asking {
    in_flight: AtomicUsize,
    stopping: AtomicBool,
    ended: tokio::sync::Notify,
    /// The turn of each repository, by the folder its worktrees share.
    turns: Mutex<HashMap<PathBuf, Held>>,
    /// Each item's turn, by that folder and the item.
    items: Mutex<HashMap<(PathBuf, String), Held>>,
    /// Each repository's list of worktrees, by that folder.
    lists: Mutex<HashMap<PathBuf, Held>>,
    /// Which git is here, once it has said; and what is asked in its place, where a test says so.
    version: tokio::sync::OnceCell<git::Version>,
    instead: OnceLock<Vec<String>>,
}

/// How long git is given to say which version it is.
const SAYING: Duration = Duration::from_secs(10);

/// A turn, which whoever takes it holds until what it was taken for is over.
pub(crate) type Held = Arc<tokio::sync::Mutex<()>>;

/// One thing being asked of git, for as long as it is.
pub(crate) struct InFlight(Arc<Asking>);

impl Drop for InFlight {
    fn drop(&mut self) {
        self.0.in_flight.fetch_sub(1, Ordering::SeqCst);
        self.0.ended.notify_waiters();
    }
}

impl Asking {
    /// Counts one more thing asked of git, for as long as what is handed
    /// back is kept; nothing, where the daemon is stopping and git is
    /// asked nothing more.
    pub(crate) fn begin(self: &Arc<Self>) -> Option<InFlight> {
        self.in_flight.fetch_add(1, Ordering::SeqCst);
        let asked = InFlight(self.clone());
        (!self.stopping.load(Ordering::SeqCst)).then_some(asked)
    }

    /// The turn of the repository whose worktrees share `common`, for what
    /// writes in the project's own folder.
    pub(crate) fn turn(&self, common: &Path) -> Held {
        self.turns.lock().expect("git lock").entry(common.to_path_buf()).or_default().clone()
    }

    /// The turn of one item's place in the repository whose worktrees share
    /// `common`. A turn nobody holds or waits for is forgotten as another
    /// is asked for: there is one for each item at work, not each there was.
    pub(crate) fn item(&self, common: &Path, item: &str) -> Held {
        let mut items = self.items.lock().expect("git lock");
        items.retain(|_, held| Arc::strong_count(held) > 1);
        items.entry((common.to_path_buf(), item.to_string())).or_default().clone()
    }

    /// Which git is here: asked once, and again only until it has said. Nothing where it could not be asked or did not
    /// say, which whoever goes by it takes for a git older than any it needs.
    pub(crate) async fn version(&self) -> Option<git::Version> {
        let asked = || async {
            let git = match self.instead.get().and_then(|words| words.split_first()) {
                Some((program, words)) => {
                    let mut instead = std::process::Command::new(program);
                    instead.args(words).stdin(std::process::Stdio::null());
                    instead
                }
                None => git::asking_version(),
            };
            let mut git = tokio::process::Command::from(git);
            git.kill_on_drop(true);
            let said = tokio::time::timeout(SAYING, git.output()).await.map_err(drop)?.map_err(drop)?;
            git::version(&String::from_utf8_lossy(&said.stdout)).filter(|_| said.status.success()).ok_or(())
        };
        self.version.get_or_try_init(asked).await.ok().cloned()
    }

    /// The list of worktrees of the repository whose worktrees share
    /// `common`, for what writes it or goes by it.
    pub(crate) fn list(&self, common: &Path) -> Held {
        self.lists.lock().expect("git lock").entry(common.to_path_buf()).or_default().clone()
    }
}

impl Places {
    /// Which git the daemon asks, where it says ([`git::version`]).
    pub async fn git_version(&self) -> Option<git::Version> {
        self.git.version().await
    }

    /// The program and its words that say which git is here, in place of git itself. Said before anything is asked,
    /// by a test that plays another version: every other question is still git's.
    pub fn version_said_by(&self, words: Vec<String>) {
        let _ = self.git.instead.set(words);
    }

    /// For a daemon that was asked to stop, before it stops what runs:
    /// nothing more is asked of git for a place from now, and what is
    /// being asked is waited for, `most` at the longest. Git stopped in
    /// the middle leaves a worktree half made, a lock on an index or a
    /// merge not committed, which is what this is for; git that takes
    /// longer than that (a remote that does not answer) is stopped with
    /// the daemon after all. Whatever would ask git something more waits
    /// instead, and is taken away with everything else.
    pub async fn settle(&self, most: Duration) {
        let asking = &self.git;
        asking.stopping.store(true, Ordering::SeqCst);
        let over = async {
            loop {
                // Listening before looking, so that an ending in between is heard.
                let ended = asking.ended.notified();
                if asking.in_flight.load(Ordering::SeqCst) == 0 {
                    return;
                }
                ended.await;
            }
        };
        let _ = tokio::time::timeout(most, over).await;
    }
}
